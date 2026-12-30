//! A collider's bounding box: [`Collider::bounding_box`].
//!
//! Each built-in shape has its own formula, as in 2D: a box's reach along each axis is its half
//! size, turned, and a ball's is its radius, scaled, or an ellipsoid's under an uneven scale. A
//! segment's, a polyhedron's and a capsule's core are their vertices, as the transformation puts
//! them, and a cylinder's its two ends, widened by the reach of a disk square on to the way between
//! them. Any other shape, a cylinder that is stretched, or any but a point under a transformation
//! without [`rotation_and_scale`](Transformation3d::rotation_and_scale), goes through the
//! collider's support function, along each way of each axis.
//!
//! For a shape and a transformation known by their types, rustc folds the match on the shape and
//! the tests of the scale away: a ball's box at a `Vec3` is its center less and plus its radius,
//! as a game would write it.

use crate::prelude::Collider;
use crate::shape::{Primitive, Shape};
use crate::transformation::{Transformation3d, turned};
use crate::{Mat3, Quat, Vec3};

/// The smallest box along the world's axes that holds `c`: its least corner, and its greatest.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn of<S: Shape, T: Transformation3d>(c: &Collider<'_, S, T>) -> (Vec3, Vec3) {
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
        Primitive::Box3d(b) => around(at, box_reach::<T>(b.half_size, rot, scale)),
        Primitive::Segment(segment) => between(place(segment.a), place(segment.b)),
        Primitive::Poly3d(poly) => {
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
        // The box around its two flat sides' middles, widened by how far each side reaches. A disk
        // stretched unevenly is an ellipse, which its support function has.
        Primitive::Cylinder3d(cylinder) if is_even(scale) => {
            debug_assert!(cylinder.a != cylinder.b, "a cylinder's ends are apart");
            let (a, b) = (place(cylinder.a), place(cylinder.b));
            let (min, max) = between(a, b);
            let axis = turned(rot, cylinder.b - cylinder.a).normalize_or_zero();
            let reach = disk_reach(cylinder.radius * scale.x.abs(), axis);
            (min - reach, max + reach)
        }
        _ => by_support(c),
    }
}

/// Where a transformation that puts the origin at `at`, scaled by `scale` and turned by `rot`,
/// puts the local point `p`, as its `apply` would: `Transform3d`'s is a call, which a segment's
/// and a capsule's box made twice.
///
/// Under a transformation that never turns, it only scales: turning by the identity multiplies
/// by 0, which rustc can't leave out, as it isn't 0 for ∞.
#[cfg_attr(not(debug_assertions), inline(always))]
fn place<T: Transformation3d>(at: Vec3, rot: Quat, scale: Vec3, p: Vec3) -> Vec3 {
    if const { T::TURNS.0 } {
        at + turned(rot, scale * p)
    } else {
        at + scale * p
    }
}

/// The box between two points.
#[cfg_attr(not(debug_assertions), inline(always))]
fn between(p: Vec3, q: Vec3) -> (Vec3, Vec3) {
    (p.min(q), p.max(q))
}

/// The box around `center` that reaches `reach` from it along each axis.
#[cfg_attr(not(debug_assertions), inline(always))]
fn around(center: Vec3, reach: Vec3) -> (Vec3, Vec3) {
    (center - reach, center + reach)
}

/// How far a ball of `radius` reaches from its center along x, y and z, scaled by `scale` along
/// its own axes and then turned by `rot`.
///
/// Scaled the same along every axis, as by every transformation but bevy's `Transform`, it stays
/// a ball. Otherwise, it is an ellipsoid, which reaches along an axis as far as the radius times
/// the length of the linear part's row for that axis. The scale is compared as bits, as the
/// queries' forms compare it, so that a scale that is one number is known to be uniform without
/// a test.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ball_reach<T: Transformation3d>(radius: f32, rot: Quat, scale: Vec3) -> Vec3 {
    let s = scale.abs();
    if is_even(scale) {
        return Vec3::splat(radius * s.x);
    }
    if !const { T::TURNS.0 } {
        return radius * s;
    }
    // Where the linear part takes x, y and z: its columns.
    let turn = Mat3::from_quat(rot);
    let (x, y, z) = (turn.x_axis * s.x, turn.y_axis * s.y, turn.z_axis * s.z);
    radius * (x * x + y * y + z * z).sqrt()
}

/// Whether `scale` is the same along every axis, but for its sign, as bits.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn is_even(scale: Vec3) -> bool {
    let s = scale.abs();
    s.x.to_bits() == s.y.to_bits() && s.y.to_bits() == s.z.to_bits()
}

/// How far a disk of `radius`, square on to the unit vector `axis`, reaches from its middle along x, y
/// and z: the radius times the sine of the angle between each and `axis`, by the axis's other two parts,
/// which keep it exact where the angle is small.
fn disk_reach(radius: f32, axis: Vec3) -> Vec3 {
    let sq = axis * axis;
    radius * Vec3::new(sq.y + sq.z, sq.x + sq.z, sq.x + sq.y).sqrt()
}

/// How far a box of half size `half` reaches from its center along x, y and z, scaled by `scale`
/// along its own axes and then turned by `rot`: along each of the world's axes, each of the
/// box's own half sides reaches as far as its turned length along it.
///
/// Under a transformation that never turns, the half size scaled: turning by the identity
/// multiplies by 0, which rustc can't leave out, as it isn't 0 for ∞.
#[cfg_attr(not(debug_assertions), inline(always))]
fn box_reach<T: Transformation3d>(half: Vec3, rot: Quat, scale: Vec3) -> Vec3 {
    let half = half * scale.abs();
    if !const { T::TURNS.0 } {
        return half;
    }
    let turn = Mat3::from_quat(rot);
    turn.x_axis.abs() * half.x + turn.y_axis.abs() * half.y + turn.z_axis.abs() * half.z
}

/// The box from the collider's support function: its furthest point along each way of each axis.
fn by_support<S: Shape, T: Transformation3d>(c: &Collider<'_, S, T>) -> (Vec3, Vec3) {
    let min = Vec3::new(
        c.support(Vec3::NEG_X).x,
        c.support(Vec3::NEG_Y).y,
        c.support(Vec3::NEG_Z).z,
    );
    let max = Vec3::new(
        c.support(Vec3::X).x,
        c.support(Vec3::Y).y,
        c.support(Vec3::Z).z,
    );
    (min, max)
}
