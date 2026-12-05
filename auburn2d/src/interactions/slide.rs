//! [`Collider::move_and_slide`] and [`Collider::move_and_collide`]: casts of the moving collider
//! grown by its skin, in a loop.
//!
//! Growing a shape by the skin rounds it by that radius. For the basic pairs, the grown pair is
//! a pair the casts have exact formulas for: the one that is a point or a ball takes the skin,
//! and two boxes turned the same way are a ball the size of the skin, at the moving box's
//! center, against a box with both half sizes. A moving capsule takes the skin on its radius,
//! and a moving box grown by it is a box rounded by it, as a capsule is its segment rounded by
//! its radius: so a point, a ball, a box or a capsule against a capsule or a segment has the
//! casts of a capsule's pairs. Every other pair goes through the support functions, with the
//! skin added to the moving shape's rounding.
//!
//! A cast of the grown pair stops the shape a skin away from what it hits, and moving it back
//! along the normal by the skin, from there, makes it touch: [`contact_point`] finds where.

use super::cast::{Form, Touch, contact_point, radii, support_hit, touch, way_out};
use super::generic::{length_and_direction, overlaps, penetration};
use crate::Vec2;
use crate::algorithm::toi::{Radii, nearest_to_origin, sweep};
use crate::cast::{CastHit, is_at_rest, unit};
use crate::collider::Collider;
use crate::shape::Shape;
use crate::slide::{Slide, SlideHit};
use crate::transformation::Transformation2d;

/// How thick the skin is, as a fraction of the shape's size.
const SKIN: f32 = 1.0 / 256.0;

/// How far a hit leaves the shape beyond the skin, as a fraction of it.
const STEP_BACK: f32 = 1.0 / 16.0;

/// How far beyond the skin of an obstacle the shape touches it already, as a fraction of the
/// skin, along the normal of where `vel` would take it into the skin: twice as far as a hit
/// leaves it, so that rounding can't take a shape at rest out of it.
const TOUCHING: f32 = 2.0 * STEP_BACK;

/// How far into an obstacle a velocity can go and still count as along it, as the sine of the
/// angle: about 1e-6, more than rounding leaves in a velocity slid along it, and too little to
/// take the shape further into the skin than a millionth of the way it went.
const ALONG: f32 = 1.0 / 1_048_576.0;

/// See [`Collider::move_and_slide`] and [the module](crate::slide).
pub(crate) fn move_and_slide<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    obstacles: I,
    vel: Vec2,
    time: f32,
) -> Slide
where
    S1: Shape,
    T1: Transformation2d,
    S2: Shape + 'b,
    T2: Transformation2d + 'b,
    I: IntoIterator<Item = Collider<'b, S2, T2>>,
    I::IntoIter: Clone,
{
    debug_assert!(time >= 0.0, "a move takes no less than no time, not {time}");
    let obstacles = obstacles.into_iter();
    let x = Form::of(a);
    let skin = skin(a, &x);
    let step_back = skin * STEP_BACK;
    // The start, and the search for the first hit, are `out_of`'s and `first_hit`'s, which
    // `move_and_collide` calls, written out: called here too, they left LLVM to lay out this
    // function otherwise, and 3D's random scenes took 7% longer.
    let touching = skin * TOUCHING;
    let mut slide = Slide::new(vel);
    // Where the move set out: no slide turns it back against that.
    let ahead = unit(vel).unwrap_or(Vec2::ZERO);
    for b in obstacles.clone() {
        if let Some((normal, depth)) = grown_way_out(a, &x, slide.moved, &b, skin) {
            slide.moved += normal * (depth + step_back);
        }
    }
    let mut left = time;
    while !is_at_rest(slide.vel) && !slide.is_full() {
        let vel = slide.vel;
        let mut first: Option<(SlideHit, Collider<'b, S2, T2>)> = None;
        for (obstacle, b) in obstacles.clone().enumerate() {
            let Some(hit) = grown_hit(a, &x, slide.moved, &b, skin, vel) else {
                continue;
            };
            // A step too short to reach the skin still hits what it touches already.
            let reaches = hit.time <= left || gap(hit.time, hit.normal, vel) <= touching;
            let sooner = first.is_none_or(|(first, _)| hit.time < first.time);
            if reaches && sooner && goes_into(vel, hit.normal) {
                let CastHit {
                    time,
                    normal,
                    point,
                } = hit;
                let hit = SlideHit {
                    obstacle,
                    time,
                    normal,
                    point,
                };
                first = Some((hit, b));
            }
        }
        let Some((mut hit, b)) = first else {
            slide.moved += vel * left;
            break;
        };
        if hit.time <= left {
            slide.moved += vel * hit.time + hit.normal * step_back;
            left -= hit.time;
        } else {
            // It touches already, so it goes no nearer, and out to where a hit leaves it if it is
            // nearer than that.
            hit.point = touching_point(&x, slide.moved, &b, skin, &hit, vel);
            let gap = gap(hit.time, hit.normal, vel);
            slide.moved += hit.normal * (step_back - gap).max(0.0);
        }
        hit.time = time - left;
        slide.vel = along(vel, hit.normal, slide.hits(), ahead);
        slide.push(hit);
    }
    slide
}

/// See [`Collider::move_and_collide`] and [the module](crate::slide#stopping-at-the-first-hit).
pub(crate) fn move_and_collide<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    obstacles: I,
    vel: Vec2,
    time: f32,
) -> Slide
where
    S1: Shape,
    T1: Transformation2d,
    S2: Shape + 'b,
    T2: Transformation2d + 'b,
    I: IntoIterator<Item = Collider<'b, S2, T2>>,
    I::IntoIter: Clone,
{
    debug_assert!(time >= 0.0, "a move takes no less than no time, not {time}");
    let obstacles = obstacles.into_iter();
    let x = Form::of(a);
    let skin = skin(a, &x);
    let mut slide = Slide::new(vel);
    slide.moved = out_of(a, &x, obstacles.clone(), skin);
    if is_at_rest(vel) {
        return slide;
    }
    let Some((mut hit, b)) = first_hit(a, &x, slide.moved, obstacles, skin, vel, time) else {
        slide.moved += vel * time;
        return slide;
    };
    if hit.time <= time {
        // Back along `vel` from the hit, to where a hit of `move_and_slide` leaves it along the
        // normal, so that a move straight down moves it only down, but not back past where it
        // set out.
        let back = skin * STEP_BACK / -vel.dot(hit.normal);
        slide.moved += vel * (hit.time - back).max(0.0);
    } else {
        // It touches already, so it goes no nearer. Moving it out along the normal to where a
        // hit leaves it, as `move_and_slide` does, rounding would move it out a little on some
        // moves and never in: at the edge of a ledge, off it.
        hit.point = touching_point(&x, slide.moved, &b, skin, &hit, vel);
        hit.time = 0.0;
    }
    slide.vel = vel - hit.normal * vel.dot(hit.normal);
    slide.push(hit);
    slide
}

/// How far `a`, at its form `x`, moves out of the `obstacles` that it is within the skin of, to
/// as far beyond the skin as a hit leaves it, by the shortest way out of each in turn.
fn out_of<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    obstacles: I,
    skin: f32,
) -> Vec2
where
    S1: Shape,
    T1: Transformation2d,
    S2: Shape + 'b,
    T2: Transformation2d + 'b,
    I: Iterator<Item = Collider<'b, S2, T2>>,
{
    let mut moved = Vec2::ZERO;
    for b in obstacles {
        if let Some((normal, depth)) = grown_way_out(a, x, moved, &b, skin) {
            moved += normal * (depth + skin * STEP_BACK);
        }
    }
    moved
}

/// What `a`, at its form `x` moved by `shift`, first hits of `obstacles`, moving at `vel` into
/// it, within `left` or touching it already: the hit, by the obstacle's place among them, and the
/// obstacle.
fn first_hit<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    shift: Vec2,
    obstacles: I,
    skin: f32,
    vel: Vec2,
    left: f32,
) -> Option<(SlideHit, Collider<'b, S2, T2>)>
where
    S1: Shape,
    T1: Transformation2d,
    S2: Shape + 'b,
    T2: Transformation2d + 'b,
    I: Iterator<Item = Collider<'b, S2, T2>>,
{
    let touching = skin * TOUCHING;
    let mut first: Option<(SlideHit, Collider<'b, S2, T2>)> = None;
    for (obstacle, b) in obstacles.enumerate() {
        let Some(hit) = grown_hit(a, x, shift, &b, skin, vel) else {
            continue;
        };
        // A step too short to reach the skin still hits what it touches already.
        let reaches = hit.time <= left || gap(hit.time, hit.normal, vel) <= touching;
        let sooner = first.is_none_or(|(first, _)| hit.time < first.time);
        if reaches && sooner && goes_into(vel, hit.normal) {
            let CastHit {
                time,
                normal,
                point,
            } = hit;
            let hit = SlideHit {
                obstacle,
                time,
                normal,
                point,
            };
            first = Some((hit, b));
        }
    }
    first
}

/// What of `vel` goes on along what it hit last, with `normal`, after what it hit before,
/// `hits`: along the last, unless that goes into one of those, or back against `ahead`, the way
/// the move set out. Then nothing: in 2D, two obstacles meet at a point, so this is 3D's `along`
/// on the scene drawn out along z, where every crease runs along z, square on to the move.
///
/// `ahead` is Quake's guard. `vel` has slid along what the move hit before, so sliding it along
/// the last can turn it back: falling between two slopes wider apart than a right angle, it would
/// slide up the second, and at the bottom of such a valley, a ball under gravity went side to side
/// for ever, by up to 1.6 mm a step.
fn along(vel: Vec2, normal: Vec2, hits: &[SlideHit], ahead: Vec2) -> Vec2 {
    let along = vel - normal * vel.dot(normal);
    let blocked = hits.iter().any(|h| goes_into(along, h.normal)) || goes_into(along, ahead);
    if blocked { Vec2::ZERO } else { along }
}

/// The skin of collider `a`, whose form is `x`.
fn skin<S: Shape, T: Transformation2d>(a: &Collider<'_, S, T>, x: &Form<'_>) -> f32 {
    let size = match x {
        // No width, so no skin.
        Form::Point(_) | Form::Segment(_) => 0.0,
        Form::Ball(_, radius) => *radius,
        Form::Rect(rect) => rect.half.min_element(),
        // How far it reaches across its segment.
        Form::Rounded(rect, radius) => rect.half.min_element() + radius,
        // The shortest half side of the box around it.
        Form::Polygon(_) | Form::Other => {
            let (min, max) = a.bounding_box();
            0.5 * (max - min).min_element()
        }
    };
    size * SKIN
}

/// How far beyond the skin the shape is from what it hits at `time`, moving at `vel`, along the
/// contact's `normal`: how far into it `vel` takes it until then.
fn gap(time: f32, normal: Vec2, vel: Vec2) -> f32 {
    -time * vel.dot(normal)
}

/// Whether `vel` goes into what it touches with `normal`, by more than [`ALONG`].
fn goes_into(vel: Vec2, normal: Vec2) -> bool {
    vel.dot(normal) < -ALONG * vel.length()
}

/// The form of a point, ball, box or capsule moved by `shift`, or `None` for any other.
fn shifted(x: &Form<'_>, shift: Vec2) -> Option<Form<'static>> {
    Some(match x {
        Form::Point(p) => Form::Point(*p + shift),
        Form::Ball(p, r) => Form::Ball(*p + shift, *r),
        Form::Rect(rect) => Form::Rect(rect.shifted(shift)),
        Form::Rounded(rect, r) => Form::Rounded(rect.shifted(shift), *r),
        Form::Polygon(_) | Form::Segment(_) | Form::Other => return None,
    })
}

/// The pair `a` and `b`, with `a` grown by `skin`, as two forms with exact casts, or `None` if
/// it has none. A box grown by the skin is a box rounded by it, as a capsule is its box rounded
/// by its radius: against a capsule or a segment, it has exact casts where a capsule would.
fn grown(a: &Form<'_>, b: &Form<'_>, skin: f32) -> Option<(Form<'static>, Form<'static>)> {
    use Form::{Ball, Point, Rect, Rounded, Segment};
    let copied = match b {
        Point(q) => Point(*q),
        Ball(q, s) => Ball(*q, *s),
        Rect(s) => Rect(*s),
        Rounded(s, r) => Rounded(*s, *r),
        Segment(s) => Segment(*s),
        Form::Polygon(_) | Form::Other => return None,
    };
    Some(match (a, b) {
        (Point(p), Rounded(..) | Segment(_)) => (Ball(*p, skin), copied),
        (Ball(p, r), Rounded(..) | Segment(_)) => (Ball(*p, r + skin), copied),
        (Rounded(c, r), _) => (Rounded(*c, r + skin), copied),
        (Rect(c), Rounded(..) | Segment(_)) => (Rounded(*c, skin), copied),
        (Point(p), Point(q)) => (Ball(*p, skin), Point(*q)),
        (Point(p), Ball(q, s)) => (Ball(*p, skin), Ball(*q, *s)),
        (Point(p), Rect(s)) => (Ball(*p, skin), Rect(*s)),
        (Ball(p, r), Point(q)) => (Ball(*p, r + skin), Point(*q)),
        (Ball(p, r), Ball(q, s)) => (Ball(*p, r + skin), Ball(*q, *s)),
        (Ball(p, r), Rect(s)) => (Ball(*p, r + skin), Rect(*s)),
        (Rect(r), Point(q)) => (Rect(*r), Ball(*q, skin)),
        (Rect(r), Ball(q, s)) => (Rect(*r), Ball(*q, s + skin)),
        (Rect(r), Rect(s)) if r.rot == s.rot => (Ball(r.center, skin), Rect(s.widened(r.half))),
        _ => return None,
    })
}

/// How `a`, at its form `x` moved by `shift` and grown by `skin`, first touches `b` from now
/// on, moving at `vel`, as [`Collider::cast`] has it, but with the point where they would touch
/// but for the skin.
fn grown_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S2, T2>,
    skin: f32,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let y = Form::of(b);
    if let Some(x) = shifted(x, shift)
        && let Some((grown_a, grown_b)) = grown(&x, &y, skin)
        && let Some(touch) = touch(&grown_a, &grown_b, vel)
    {
        return Some(match touch? {
            Touch::At { time, normal } => CastHit {
                time,
                normal,
                point: contact_point(&x, &y, time * vel - skin * normal, normal),
            },
            Touch::Overlapping => {
                let (normal, depth) = penetration(&grown_a, &grown_b, vel);
                CastHit {
                    time: 0.0,
                    normal,
                    point: contact_point(&x, &y, (depth - skin) * normal, normal),
                }
            }
        });
    }
    let origin = y.origin(b);
    let core = x.core(a, origin);
    let core_a = move |dir| core(dir) + shift;
    let core_b = y.core(b, origin);
    let hit = support_hit(core_a, core_b, grown_radii(x, &y, skin), vel)?;
    Some(CastHit {
        point: hit.point + origin,
        ..hit
    })
}

/// For a hit of the shape at its form `x` moved by `shift`, which it touches already but for
/// less than [`TOUCHING`] of the skin: the point where it would touch `b`, but for the skin,
/// moving straight into it along the normal, instead of on along `vel` as far as `hit` has it.
fn touching_point<S: Shape, T: Transformation2d>(
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S, T>,
    skin: f32,
    hit: &SlideHit,
    vel: Vec2,
) -> Vec2 {
    let ahead = hit.time * vel;
    let straight_in = hit.normal * ahead.dot(hit.normal);
    let y = Form::of(b);
    if let Some(x) = shifted(x, shift)
        && grown(&x, &y, skin).is_some()
    {
        return contact_point(&x, &y, straight_in - skin * hit.normal, hit.normal);
    }
    // Through the support functions, back along the side where it touches.
    hit.point - (ahead - straight_in)
}

/// The shortest way out of `b` for `a`, at its form `x` moved by `shift` and grown by `skin`,
/// if they overlap: the unit normal out of `b`, and how far.
fn grown_way_out<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S2, T2>,
    skin: f32,
) -> Option<(Vec2, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let y = Form::of(b);
    if let Some(x) = shifted(x, shift)
        && let Some((grown_a, grown_b)) = grown(&x, &y, skin)
        && let Some(overlaps) = overlaps(&grown_a, &grown_b)
    {
        return overlaps.then(|| penetration(&grown_a, &grown_b, Vec2::ZERO));
    }
    let origin = y.origin(b);
    let core = x.core(a, origin);
    let core_a = move |dir| core(dir) + shift;
    let core_b = y.core(b, origin);
    let radii = grown_radii(x, &y, skin);
    // Cores apart overlap within their roundings, straight away from their nearest points.
    if let Some((near, _)) = nearest_to_origin(core_a, core_b) {
        let (distance, normal) = length_and_direction(-near)?;
        let depth = radii.a + radii.b - distance;
        return (depth >= 0.0).then_some((normal, depth));
    }
    let normal = way_out(core_a, core_b, radii)?;
    let (_, exit) = sweep(core_a, core_b, radii, normal)?;
    Some((normal, exit.t))
}

/// The radii that round the cores of `a` and `b` in a cast through support functions, with `a`
/// grown by `skin`.
fn grown_radii(a: &Form<'_>, b: &Form<'_>, skin: f32) -> Radii {
    let radii = radii(a, b);
    Radii {
        a: radii.a + skin,
        ..radii
    }
}
