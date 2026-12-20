//! A collider's bounding box: [`Collider::bounding_box`].
//!
//! Each built-in shape has its own formula: a box's reach along x and y is its half size,
//! turned, and a ball's is its radius, scaled, or an ellipse's under an uneven scale. A
//! segment's, a polygon's and a capsule's core are their vertices, as the transformation puts
//! them. Any other shape, or any but a point under a transformation without
//! [`rotation_and_scale`](Transformation2d::rotation_and_scale), goes through the collider's
//! support function, along each way of each axis.
//!
//! For a shape and a transformation known by their types, rustc folds the match on the shape and
//! the tests of the scale away: a ball's box at a `Vec2` is its center less and plus its radius,
//! as a game would write it.

use crate::prelude::Collider;
use crate::shape::{Primitive, Shape};
use crate::transformation::Transformation2d;
use crate::{Rotation2d, Vec2};

/// The smallest box along the world's axes that holds `c`: its least corner, and its greatest.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn of<S: Shape, T: Transformation2d>(c: &Collider<'_, S, T>) -> (Vec2, Vec2) {
    let t = c.transformation;
    let at = t.apply_to_origin();
    let shape = c.shape.primitive();
    if let Primitive::Point = shape {
        return (at, at);
    }
    let Some((rot, scale)) = t.rotation_and_scale() else {
        return by_support(c);
    };
    let place = |p| place::<T>(at, rot, scale, p);
    match shape {
        Primitive::Ball(ball) => around(at, ball_reach::<T>(ball.radius, rot, scale)),
        Primitive::Box2d(b) => around(at, box_reach::<T>(b.half_size, rot, scale)),
        Primitive::Segment(segment) => between(place(segment.a), place(segment.b)),
        Primitive::Poly2d(poly) => {
            let vertices = poly.vertices();
            let first = place(vertices[0]);
            vertices[1..].iter().fold((first, first), |(min, max), &p| {
                let p = place(p);
                (min.min(p), max.max(p))
            })
        }
        // The box around its segment, widened by its rounding: a capsule is its segment, every
        // point of it widened to a ball.
        Primitive::Capsule(capsule) => {
            let (min, max) = between(place(capsule.a), place(capsule.b));
            let reach = ball_reach::<T>(capsule.radius, rot, scale);
            (min - reach, max + reach)
        }
        _ => by_support(c),
    }
}

/// Where a transformation that puts the origin at `at`, scaled by `scale` and turned by `rot`,
/// puts the local point `p`, as its `apply` would, as 3D's places it.
///
/// Under a transformation that never turns, it only scales: turning by the identity multiplies
/// by 0, which rustc can't leave out, as it isn't 0 for ∞.
#[cfg_attr(not(debug_assertions), inline(always))]
fn place<T: Transformation2d>(at: Vec2, rot: Rotation2d, scale: Vec2, p: Vec2) -> Vec2 {
    if const { T::TURNS.0 } {
        at + rot * (scale * p)
    } else {
        at + scale * p
    }
}

/// The box between two points.
#[cfg_attr(not(debug_assertions), inline(always))]
fn between(p: Vec2, q: Vec2) -> (Vec2, Vec2) {
    (p.min(q), p.max(q))
}

/// The box around `center` that reaches `reach` from it along each axis.
#[cfg_attr(not(debug_assertions), inline(always))]
fn around(center: Vec2, reach: Vec2) -> (Vec2, Vec2) {
    (center - reach, center + reach)
}

/// How far a ball of `radius` reaches from its center along x and y, scaled by `scale` along its
/// own axes and then turned by `rot`.
///
/// Scaled the same along both axes, as by every transformation but bevy's `Transform`, it stays
/// a ball. Otherwise, it is an ellipse, which reaches along an axis as far as the radius times
/// the length of the linear part's row for that axis. The scale is compared as bits, as the
/// queries' forms compare it, so that a scale that is one number is known to be uniform without
/// a test.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ball_reach<T: Transformation2d>(radius: f32, rot: Rotation2d, scale: Vec2) -> Vec2 {
    let s = scale.abs();
    if s.x.to_bits() == s.y.to_bits() {
        return Vec2::splat(radius * s.x);
    }
    if !const { T::TURNS.0 } {
        return radius * s;
    }
    let (cos, sin) = rot.to_cos_sin();
    // Where the linear part takes x and y: its columns.
    let (x, y) = (Vec2::new(cos, sin) * s.x, Vec2::new(-sin, cos) * s.y);
    radius * (x * x + y * y).sqrt()
}

/// How far a box of half size `half` reaches from its center along x and y, scaled by `scale`
/// along its own axes and then turned by `rot`: along each of the world's axes, each of the
/// box's own half sides reaches as far as its turned length along it.
///
/// Under a transformation that never turns, the half size scaled: turning by the identity
/// multiplies by 0, which rustc can't leave out, as it isn't 0 for ∞.
#[cfg_attr(not(debug_assertions), inline(always))]
fn box_reach<T: Transformation2d>(half: Vec2, rot: Rotation2d, scale: Vec2) -> Vec2 {
    let half = half * scale.abs();
    if !const { T::TURNS.0 } {
        return half;
    }
    let (cos, sin) = rot.to_cos_sin();
    let (cos, sin) = (cos.abs(), sin.abs());
    Vec2::new(cos, sin) * half.x + Vec2::new(sin, cos) * half.y
}

/// The box from the collider's support function: its furthest point along each way of each axis.
fn by_support<S: Shape, T: Transformation2d>(c: &Collider<'_, S, T>) -> (Vec2, Vec2) {
    let min = Vec2::new(c.support(Vec2::NEG_X).x, c.support(Vec2::NEG_Y).y);
    let max = Vec2::new(c.support(Vec2::X).x, c.support(Vec2::Y).y);
    (min, max)
}
