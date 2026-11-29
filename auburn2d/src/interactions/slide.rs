//! [`Collider::move_and_slide`]: casts of the moving collider grown by its skin, in a loop.
//!
//! Growing a shape by the skin rounds it by that radius. For the basic pairs, the grown pair is
//! a pair the casts have exact formulas for: the one that is a point or a ball takes the skin,
//! and two boxes turned the same way are a ball the size of the skin, at the moving box's
//! center, against a box with both half sizes. Every other pair goes through the support
//! functions, with the skin added to the moving shape's rounding.
//!
//! A cast of the grown pair stops the shape a skin away from what it hits, and moving it back
//! along the normal by the skin, from there, makes it touch: [`contact_point`] finds where.

use super::cast::{Form, Touch, contact_point, radii, support_hit, touch, way_out};
use super::generic::{length_and_direction, overlaps, penetration};
use crate::Vec2;
use crate::algorithm::toi::{Radii, nearest_to_origin, sweep};
use crate::collider::Collider;
use crate::property::support::Support;
use crate::relation::cast::{CastHit, is_at_rest};
use crate::shape::Shape;
use crate::slide::{Slide, SlideHit};
use crate::transformation::Transformation2d;

/// How thick the skin is, as a fraction of the shape's size.
const SKIN: f32 = 1.0 / 256.0;

/// How far a hit leaves the shape beyond the skin, as a fraction of it.
const STEP_BACK: f32 = 1.0 / 16.0;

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
    S1: Shape + Support,
    T1: Transformation2d,
    S2: Shape + Support + 'b,
    T2: Transformation2d + 'b,
    I: IntoIterator<Item = Collider<'b, S2, T2>>,
    I::IntoIter: Clone,
{
    debug_assert!(time >= 0.0, "a move takes no less than no time, not {time}");
    let obstacles = obstacles.into_iter();
    let x = Form::of(a);
    let skin = skin(a, &x);
    let step_back = skin * STEP_BACK;
    let mut slide = Slide::new(vel);
    for b in obstacles.clone() {
        if let Some((normal, depth)) = grown_way_out(a, &x, slide.moved, &b, skin) {
            slide.moved += normal * (depth + step_back);
        }
    }
    let mut left = time;
    while !is_at_rest(slide.vel) && !slide.is_full() {
        let vel = slide.vel;
        let mut first: Option<SlideHit> = None;
        for (obstacle, b) in obstacles.clone().enumerate() {
            let Some(hit) = grown_hit(a, &x, slide.moved, &b, skin, vel) else {
                continue;
            };
            let sooner = first.is_none_or(|first| hit.time < first.time);
            if hit.time <= left && sooner && goes_into(vel, hit.normal) {
                let CastHit {
                    time,
                    normal,
                    point,
                } = hit;
                first = Some(SlideHit {
                    obstacle,
                    time,
                    normal,
                    point,
                });
            }
        }
        let Some(mut hit) = first else {
            slide.moved += vel * left;
            break;
        };
        slide.moved += vel * hit.time + hit.normal * step_back;
        left -= hit.time;
        hit.time = time - left;
        let along = vel - hit.normal * vel.dot(hit.normal);
        // In 2D, a velocity that slides along one obstacle into another that it hit before has
        // no way on along both.
        let wedged = slide.hits().iter().any(|h| goes_into(along, h.normal));
        slide.vel = if wedged { Vec2::ZERO } else { along };
        slide.push(hit);
    }
    slide
}

/// The skin of collider `a`, whose form is `x`.
fn skin<S: Shape + Support, T: Transformation2d>(a: &Collider<'_, S, T>, x: &Form<'_>) -> f32 {
    let size = match x {
        Form::Point(_) => 0.0,
        Form::Ball(_, radius) => *radius,
        Form::Rect(rect) => rect.half.min_element(),
        Form::Polygon(_) | Form::Other => {
            let width = a.support(Vec2::X).x - a.support(Vec2::NEG_X).x;
            let height = a.support(Vec2::Y).y - a.support(Vec2::NEG_Y).y;
            0.5 * width.min(height)
        }
    };
    size * SKIN
}

/// Whether `vel` goes into what it touches with `normal`, by more than [`ALONG`].
fn goes_into(vel: Vec2, normal: Vec2) -> bool {
    vel.dot(normal) < -ALONG * vel.length()
}

/// The form of a point, ball or box moved by `shift`, or `None` for any other.
fn shifted(x: &Form<'_>, shift: Vec2) -> Option<Form<'static>> {
    Some(match x {
        Form::Point(p) => Form::Point(*p + shift),
        Form::Ball(p, r) => Form::Ball(*p + shift, *r),
        Form::Rect(rect) => Form::Rect(rect.shifted(shift)),
        Form::Polygon(_) | Form::Other => return None,
    })
}

/// The pair `a` and `b`, with `a` grown by `skin`, as two forms with exact casts, or `None` if
/// it has none.
fn grown(a: &Form<'_>, b: &Form<'_>, skin: f32) -> Option<(Form<'static>, Form<'static>)> {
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
        (Rect(r), Rect(s)) if r.rot == s.rot => (Ball(r.centre, skin), Rect(s.widened(r.half))),
        _ => return None,
    })
}

/// How `a`, at its form `x` moved by `shift` and grown by `skin`, first touches `b` from now
/// on, moving at `vel`, as [`Cast::cast`](crate::relation::cast::Cast::cast) has it, but with
/// the point where they would touch but for the skin.
fn grown_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    shift: Vec2,
    b: &Collider<'_, S2, T2>,
    skin: f32,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape + Support,
    S2: Shape + Support,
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
    S1: Shape + Support,
    S2: Shape + Support,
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
