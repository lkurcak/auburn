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
//! along the normal by the skin, from there, makes it touch: [`contact_point`] finds where, for
//! the move's first hit alone ([`hit_point`]).
//!
//! Each obstacle's cast, and the start's test of whether the shape is in it, is inlined into the
//! move's loop, which finds the moving shape's form before it, so that LLVM knows which pair it
//! is: the basic pairs by their own formulas, by an `if` on [`Shape::BASIC`], as the queries
//! take them, and a capsule's pairs by the [`RoundedPair`] of the grown shapes. Only the casts
//! through support functions are out of line. See [`grown_hit`].

use super::cast::{
    Form, RoundedPair, Touch, basic_contact_point, basic_touch, contact_point, radii, reach_past,
    support_hit, way_out,
};
use super::generic::{
    basic_overlaps, basic_penetration, length_and_direction, overlaps, penetration,
};
use crate::Vec2;
use crate::algorithm::toi::{Radii, exit_distance_along, nearest_to_origin};
use crate::cast::{is_at_rest, unit};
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
/// leaves it, so that rounding can't take a shape at rest out of it. What it touches, it goes no
/// nearer, however long the step.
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
        let mut first: Option<(usize, GrownHit, Collider<'b, S2, T2>)> = None;
        for (obstacle, b) in obstacles.clone().enumerate() {
            let Some(hit) = grown_hit(a, &x, slide.moved, &b, skin, vel) else {
                continue;
            };
            // A step too short to reach the skin still hits what it touches already.
            let reaches = hit.time <= left || gap(hit.time, hit.normal, vel) <= touching;
            let sooner = first.is_none_or(|(_, first, _)| hit.time < first.time);
            if reaches && sooner && goes_into(vel, hit.normal) {
                first = Some((obstacle, hit, b));
            }
        }
        let Some((obstacle, hit, b)) = first else {
            slide.moved += vel * left;
            break;
        };
        let gap = gap(hit.time, hit.normal, vel);
        let point = if gap > touching {
            let point = hit_point::<S1, _, _>(&x, slide.moved, &b, &hit);
            slide.moved += vel * hit.time + hit.normal * step_back;
            left -= hit.time;
            point
        } else {
            // It touches already, so it goes no nearer, whether the step would reach the skin or
            // not, and out to where a hit leaves it if it is nearer than that. Up to the skin and
            // a step back from it, along this normal alone, a mover at rest between two obstacles
            // that are nearly opposed went into the other's skin, a little more on every step.
            let point = touching_point::<S1, _, _>(&x, slide.moved, &b, skin, &hit, vel);
            slide.moved += hit.normal * (step_back - gap).max(0.0);
            point
        };
        slide.vel = along(vel, hit.normal, slide.hits(), ahead);
        slide.push(SlideHit {
            obstacle,
            time: time - left,
            normal: hit.normal,
            point,
        });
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
    let Some((obstacle, hit, b)) = first_hit(a, &x, slide.moved, obstacles, skin, vel, time)
    else {
        slide.moved += vel * time;
        return slide;
    };
    let (time, point) = if gap(hit.time, hit.normal, vel) > skin * TOUCHING {
        let point = hit_point::<S1, _, _>(&x, slide.moved, &b, &hit);
        // Back along `vel` from the hit, to where a hit of `move_and_slide` leaves it along the
        // normal, so that a move straight down moves it only down: less than half the way it
        // came, as it set out from further off than it touches.
        let back = skin * STEP_BACK / -vel.dot(hit.normal);
        slide.moved += vel * (hit.time - back);
        (hit.time, point)
    } else {
        // It touches already, so it goes no nearer, as in `move_and_slide`. Moving it out along
        // the normal to where a hit leaves it, as that does, rounding would move it out a little
        // on some moves and never in: at the edge of a ledge, off it.
        let point = touching_point::<S1, _, _>(&x, slide.moved, &b, skin, &hit, vel);
        (0.0, point)
    };
    slide.vel = vel - hit.normal * vel.dot(hit.normal);
    slide.push(SlideHit {
        obstacle,
        time,
        normal: hit.normal,
        point,
    });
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
/// it, within `left` or touching it already: the obstacle's place among them, the hit, and the
/// obstacle.
fn first_hit<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    shift: Vec2,
    obstacles: I,
    skin: f32,
    vel: Vec2,
    left: f32,
) -> Option<(usize, GrownHit, Collider<'b, S2, T2>)>
where
    S1: Shape,
    T1: Transformation2d,
    S2: Shape + 'b,
    T2: Transformation2d + 'b,
    I: Iterator<Item = Collider<'b, S2, T2>>,
{
    let touching = skin * TOUCHING;
    let mut first: Option<(usize, GrownHit, Collider<'b, S2, T2>)> = None;
    for (obstacle, b) in obstacles.enumerate() {
        let Some(hit) = grown_hit(a, x, shift, &b, skin, vel) else {
            continue;
        };
        // A step too short to reach the skin still hits what it touches already.
        let reaches = hit.time <= left || gap(hit.time, hit.normal, vel) <= touching;
        let sooner = first.is_none_or(|(_, first, _)| hit.time < first.time);
        if reaches && sooner && goes_into(vel, hit.normal) {
            first = Some((obstacle, hit, b));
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
#[cfg_attr(not(debug_assertions), inline(always))]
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
#[cfg_attr(not(debug_assertions), inline(always))]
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
        _ => return basic_grown(a, b, skin),
    })
}

/// [`grown`] for points, balls and boxes: `None` for two boxes turned different ways, and for
/// any other pair.
#[cfg_attr(not(debug_assertions), inline(always))]
fn basic_grown(a: &Form<'_>, b: &Form<'_>, skin: f32) -> Option<(Form<'static>, Form<'static>)> {
    use Form::{Ball, Point, Rect};
    Some(match (a, b) {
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

/// When and how a hit of the shape grown by its skin touches an obstacle, and where, as
/// [`grown_hit`] finds it.
#[derive(Clone, Copy)]
struct GrownHit {
    time: f32,
    /// The contact's normal, a unit vector out of the obstacle.
    normal: Vec2,
    contact: Contact,
}

/// Where a hit touches an obstacle, but for the skin, or how to find it: only a move's first hit
/// needs it.
#[derive(Clone, Copy)]
enum Contact {
    /// The point, as the cast through support functions found it.
    At(Vec2),
    /// How far the shape moves, from where the cast set out, until it would touch the obstacle
    /// but for the skin, for a pair with a formula, which finds the point from it: see
    /// [`hit_point`].
    After(Vec2),
}

/// How `a`, at its form `x` moved by `shift` and grown by `skin`, first touches `b` from now
/// on, moving at `vel`, as [`Collider::cast`] has it, but for where: a cast through support
/// functions finds the point where they would touch but for the skin as it goes, and a pair with
/// a formula leaves it to [`hit_point`], for the move's first hit alone.
///
/// Points, balls and boxes take their own formulas, by an `if` on [`Shape::BASIC`], as the
/// queries do, so that their code has none of the other pairs'. A capsule's pairs, and a ball's
/// against a segment, take the [`RoundedPair`] of the grown shapes, which it builds from the
/// forms as they are, and the other pairs the basic pairs' formulas, for an enum's shapes. It is
/// inlined into the loop, which knows `x`'s form, and so which pair it is, as `move_and_slide`
/// finds it before the loop. On a floor of tiles (`slide2d`), a box takes 6.6 ns a tile, a ball
/// 9.3 and an upright capsule 10.7:
///
/// - Out of line, with every pair's arms in its match on the forms, a box took 80 ns a tile, and
///   a capsule 102, where a ball's cast against a box takes 19 as a query, on pairs at random.
/// - Inlined, a capsule took 68, as it grew its forms first, which copied each tile's box into a
///   form, and into the pair of grown forms, and read it back.
/// - By its [`RoundedPair`], a capsule took 24, as each tile it stood on gave a point. Its point
///   is a call that takes the forms by reference, which took a quarter of its time.
///
/// The casts through support functions are out of line, in [`grown_support_hit`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn grown_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S2, T2>,
    skin: f32,
    vel: Vec2,
) -> Option<GrownHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    // Where `a` would touch `b` but for the skin: back from where the grown shape touches it,
    // along the normal, by the skin. An overlap's is `depth * normal - skin * normal`, which was
    // `(depth - skin) * normal`, within a rounding: taken off so at each call, or in `hit_point`,
    // a 2D capsule took 1 to 5 ns a tile more on a floor of tiles, as LLVM laid out its loop
    // otherwise.
    let hit = |time, normal, moved: Vec2| GrownHit {
        time,
        normal,
        contact: Contact::After(moved - skin * normal),
    };
    let y = Form::of(b);
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        if let Some(x) = shifted(x, shift)
            && let Some((grown_a, grown_b)) = basic_grown(&x, &y, skin)
            && let Some(touch) = basic_touch(&grown_a, &grown_b, vel)
        {
            return Some(match touch? {
                Touch::At { time, normal } => hit(time, normal, time * vel),
                Touch::Overlapping => {
                    let (normal, depth) = basic_penetration(&grown_a, &grown_b, vel);
                    hit(0.0, normal, depth * normal)
                }
            });
        }
    } else if let Some(x) = shifted(x, shift) {
        if let Some(pair) = RoundedPair::grown(&x, &y, skin) {
            return Some(match pair.touch(vel)? {
                Touch::At { time, normal } => hit(time, normal, time * vel),
                Touch::Overlapping => {
                    let (normal, depth) = pair.penetration();
                    hit(0.0, normal, depth * normal)
                }
            });
        }
        // The other pairs that `grown` gives have no formula for a cast that moves, as a capsule
        // against a box turned another way, but points, balls and boxes, as a game's enum of
        // shapes hands them out.
        if let Some((grown_a, grown_b)) = basic_grown(&x, &y, skin)
            && let Some(touch) = basic_touch(&grown_a, &grown_b, vel)
        {
            return Some(match touch? {
                Touch::At { time, normal } => hit(time, normal, time * vel),
                Touch::Overlapping => {
                    let (normal, depth) = basic_penetration(&grown_a, &grown_b, vel);
                    hit(0.0, normal, depth * normal)
                }
            });
        }
    }
    grown_support_hit(a, x, shift, b, skin, vel)
}

/// [`grown_hit`] through the support functions of the shapes' cores, out of line.
#[inline(never)]
fn grown_support_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S2, T2>,
    skin: f32,
    vel: Vec2,
) -> Option<GrownHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let y = Form::of(b);
    let radii = grown_radii(a, x, b, &y, skin);
    let hit = support_hit((a, x), (b, &y), shift, radii, vel)?;
    Some(GrownHit {
        time: hit.time,
        normal: hit.normal,
        contact: Contact::At(hit.point),
    })
}

/// The point where the shape, at its form `x` moved by `shift`, would touch `b` but for the
/// skin, for `hit`, which [`grown_hit`] found from there.
fn hit_point<S1: Shape, S2: Shape, T: Transformation2d>(
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S2, T>,
    hit: &GrownHit,
) -> Vec2 {
    match hit.contact {
        Contact::At(point) => point,
        Contact::After(moved) => formula_point::<S1, _, _>(x, shift, b, moved, hit.normal),
    }
}

/// For a hit of the shape at its form `x` moved by `shift`, which it touches already but for
/// less than [`TOUCHING`] of the skin: the point where it would touch `b`, but for the skin,
/// moving straight into it along the normal, instead of on along `vel` as far as `hit` has it.
/// Within the skin, `hit` has it from where the shape is, and how deep.
fn touching_point<S1: Shape, S2: Shape, T: Transformation2d>(
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S2, T>,
    skin: f32,
    hit: &GrownHit,
    vel: Vec2,
) -> Vec2 {
    if hit.time <= 0.0 {
        return hit_point::<S1, _, _>(x, shift, b, hit);
    }
    let ahead = hit.time * vel;
    let straight_in = hit.normal * ahead.dot(hit.normal);
    match hit.contact {
        Contact::After(_) => {
            let moved = straight_in - skin * hit.normal;
            formula_point::<S1, _, _>(x, shift, b, moved, hit.normal)
        }
        // Through the support functions, back along the side where it touches, as in 3D. A
        // formula for the point takes the side of each that faces the other by the normal, and
        // this cast's is a rounding off a side's own: for a capsule whose side lay against a
        // box's corner, it took the capsule's end, and the point was halfway to it, 0.06 off.
        Contact::At(point) => point - (ahead - straight_in),
    }
}

/// The point where the shape, at its form `x` moved by `shift`, and then by `moved`, touches
/// `b`, with `normal` the contact's normal, for a pair that [`grown_hit`] takes by a formula.
fn formula_point<S1: Shape, S2: Shape, T: Transformation2d>(
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S2, T>,
    moved: Vec2,
    normal: Vec2,
) -> Vec2 {
    let y = Form::of(b);
    let Some(x) = shifted(x, shift) else {
        unreachable!("a pair with a formula is of a point, a ball, a box or a capsule");
    };
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        basic_contact_point(&x, &y, moved, normal)
    } else {
        contact_point(&x, &y, moved, normal)
    }
}

/// The shortest way out of `b` for `a`, at its form `x` moved by `shift` and grown by `skin`,
/// if they overlap: the unit normal out of `b`, and how far. Inlined, and points, balls and
/// boxes by their own formulas, as in [`grown_hit`].
#[cfg_attr(not(debug_assertions), inline(always))]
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
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        if let Some(x) = shifted(x, shift)
            && let Some((grown_a, grown_b)) = basic_grown(&x, &y, skin)
            && let Some(overlaps) = basic_overlaps(&grown_a, &grown_b)
        {
            return overlaps.then(|| basic_penetration(&grown_a, &grown_b, Vec2::ZERO));
        }
    } else if let Some(x) = shifted(x, shift) {
        if let Some(pair) = RoundedPair::grown(&x, &y, skin) {
            return pair.overlaps().then(|| pair.penetration());
        }
        if let Some((grown_a, grown_b)) = grown(&x, &y, skin)
            && let Some(overlaps) = overlaps(&grown_a, &grown_b)
        {
            return overlaps.then(|| penetration(&grown_a, &grown_b, Vec2::ZERO));
        }
    }
    grown_support_way_out(a, x, shift, b, skin)
}

/// [`grown_way_out`] through the support functions of the shapes' cores, out of line.
#[inline(never)]
fn grown_support_way_out<S1, S2, T1, T2>(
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
    // `shift` goes on outside the core: in its place, as `support_hit` has it, LLVM laid out
    // `move_and_slide`'s loop otherwise, which never takes this for a ball or a box, and they took
    // 1.03 to 1.09 times as long on a floor of tiles.
    let core = x.core(a, x.origin(a) - y.origin(b));
    let core_a = move |dir| core(dir) + shift;
    let core_b = y.core(b, Vec2::ZERO);
    let radii = grown_radii(a, x, b, &y, skin);
    // Cores apart overlap within their roundings, straight away from their nearest points, unless
    // they are only a rounding apart.
    if let Some((near, _)) = nearest_to_origin(core_a, core_b)
        && let Some((distance, normal)) = length_and_direction(-near)
    {
        let depth = radii.a + radii.b - distance;
        if depth < 0.0 {
            return None;
        }
        if reach_past(core_a, core_b, normal) <= 0.0 {
            return Some((normal, depth));
        }
    }
    let normal = way_out(core_a, core_b)?;
    Some((normal, exit_distance_along(core_a, core_b, radii, normal)?))
}

/// The radii that round the cores of `a` and `b`, at their forms `x` and `y`, in a cast through
/// support functions, with `a` grown by `skin`.
fn grown_radii<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    b: &Collider<'_, S2, T2>,
    y: &Form<'_>,
    skin: f32,
) -> Radii
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let radii = radii(a, x, b, y);
    Radii {
        a: radii.a + skin,
        ..radii
    }
}
