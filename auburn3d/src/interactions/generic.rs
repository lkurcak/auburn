//! Whether two colliders overlap, and the shortest move that parts them:
//! [`Collider::collides`] and [`Collider::penetrates`] between any two colliders, whatever their
//! shapes and transformations.
//!
//! Built-in shapes that their transformations keep as they are (see [`Shape::primitive`] and
//! [`Transformation3d::rotation_and_scale`]) have exact formulas: points, balls and boxes
//! against each other, and two boxes turned different ways by the separating axis test, in
//! [`separating_axes`]. Every other pair goes through GJK, and EPA for the way out, on the
//! colliders' support functions.
//!
//! `collides` is `#[inline]`, as the methods that call it are, so that a generic instance is in
//! every codegen unit that calls it, and the match on the pair's forms, with the formulas and
//! ways out for the basic pairs, is `#[inline(always)]`, as in 2D. So is `penetrates`: as
//! `#[inline]`, LLVM left it a call in the benchmarks' loops of ball–ball under `Transform3d`
//! and of ball–box, and which pairs it left so changed with code that they never run. A call
//! left in the caller hides which pair it is, so every other pair's code stays, and it hands its
//! answer back through memory: a caller that reads it with a load wider than the callee's stores
//! stalls, for about 5 ns.
//!
//! Two boxes turned different ways take the separating axis test, in [`separating_axes`], out
//! of line: `collides` from its match on the pair's forms, and `penetrates` before its own.
//! Either way, the other pairs' code is as it was without them, which [`turned_boxes`] says is
//! not a given.

use crate::Vec3;
use crate::algorithm::{epa, gjk};
use crate::cast::{against, unit};
use crate::collider::Collider;
use crate::interactions::cast::{Cuboid, Form, turned_boxes};
use crate::interactions::separating_axes;
use crate::shape::Shape;
use crate::transformation::Transformation3d;

const GJK_MAX_ITERATIONS: usize = 30;

/// [`Collider::collides`].
#[inline]
pub(crate) fn collides<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match overlaps(&Form::of(a), &Form::of(b)) {
        Some(overlaps) => overlaps,
        None => gjk(
            |dir| a.support(dir),
            |dir| b.support(dir),
            GJK_MAX_ITERATIONS,
        )
        .is_some(),
    }
}

/// [`Collider::penetrates`].
#[inline(always)]
pub(crate) fn penetrates<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if let Some((a, b)) = turned_boxes(&x, &y) {
        return separating_axes::penetrates(a, b);
    }
    let Some(overlaps) = overlaps(&x, &y) else {
        let (support_a, support_b) = (|dir| a.support(dir), |dir| b.support(dir));
        let simplex = gjk(support_a, support_b, GJK_MAX_ITERATIONS)?;
        // EPA's vector pushes `b` away from `a`.
        return Some(-epa(simplex, support_a, support_b));
    };
    overlaps.then(|| {
        let (normal, depth) = penetration(&x, &y, Vec3::ZERO);
        normal * depth
    })
}

/// Whether `a` overlaps `b` (touching counts), by the pair's exact formula: `None` if it has
/// none.
#[inline(always)]
fn overlaps(a: &Form, b: &Form) -> Option<bool> {
    use Form::{Ball, Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Point(q)) => p == q,
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => in_ball(*p - *q, *r),
        (Ball(p, r), Ball(q, s)) => in_ball(*p - *q, r + s),
        (Point(p), Cuboid(cuboid)) | (Cuboid(cuboid), Point(p)) => in_cuboid(*p, cuboid),
        (Ball(p, r), Cuboid(cuboid)) | (Cuboid(cuboid), Ball(p, r)) => {
            ball_in_cuboid(*p, *r, cuboid)
        }
        // Turned the same way, `a` overlaps `b` while its centre is in a box with both half
        // sizes.
        (Cuboid(a), Cuboid(b)) if a.turned_as(b) => in_aabb(b.local(a.centre), a.half + b.half),
        (Cuboid(a), Cuboid(b)) => separating_axes::overlap(a, b),
        _ => return None,
    })
}

/// Whether a point at `p`, relative to the centre of a ball of `radius`, is in it.
#[inline]
pub(super) fn in_ball(p: Vec3, radius: f32) -> bool {
    p.length_squared() <= radius * radius
}

/// Whether a point at `p` is in `cuboid`.
#[inline]
pub(super) fn in_cuboid(p: Vec3, cuboid: &Cuboid) -> bool {
    in_aabb(cuboid.local(p), cuboid.half)
}

/// Whether a point at `p`, relative to the centre of a box of half size `half` that doesn't
/// turn, is in it.
#[inline]
fn in_aabb(p: Vec3, half: Vec3) -> bool {
    p.abs().cmple(half).all()
}

/// Whether a ball at `centre` overlaps `cuboid`: whether its centre is within `radius` of the
/// box.
#[inline]
fn ball_in_cuboid(centre: Vec3, radius: f32, cuboid: &Cuboid) -> bool {
    in_rounded_aabb(cuboid.local(centre), cuboid.half, radius)
}

/// Whether a point at `p`, relative to the center of a box of half size `half` that doesn't
/// turn, is within `radius` of it.
#[inline]
pub(super) fn in_rounded_aabb(p: Vec3, half: Vec3, radius: f32) -> bool {
    // As `ball_cuboid_penetration` measures it, so that `penetrates` measures it once.
    outside_aabb(p, half).length_squared() <= radius * radius
}

/// How far a point at `p`, relative to the center of a box of half size `half` that doesn't
/// turn, is outside it along each axis: from the nearest point of the box, or zero inside it.
#[inline(always)]
pub(super) fn outside_aabb(p: Vec3, half: Vec3) -> Vec3 {
    p - p.max(-half).min(half)
}

/// How to part `a` from `b`, which it overlaps now, by the shortest move: the unit normal out
/// of `b`, and how far. Where every direction parts them as soon, as for a point at a ball's
/// centre or on another point, the normal is against `vel`, or +x at rest. Only for pairs with
/// an exact formula, and boxes turned the same way.
#[inline(always)]
pub(super) fn penetration(a: &Form, b: &Form, vel: Vec3) -> (Vec3, f32) {
    use Form::{Ball, Cuboid, Point};
    match (a, b) {
        (Point(_), Point(_)) => (against(vel), 0.0),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => out_of_ball(*p - *q, *r, vel),
        (Ball(p, r), Ball(q, s)) => out_of_ball(*p - *q, r + s, vel),
        (Point(p), Cuboid(cuboid)) => aligned_penetration(*p, cuboid.half, cuboid),
        (Cuboid(cuboid), Point(p)) => {
            let (normal, depth) = aligned_penetration(*p, cuboid.half, cuboid);
            (-normal, depth)
        }
        (Ball(p, r), Cuboid(cuboid)) => ball_cuboid_penetration(*p, *r, cuboid),
        (Cuboid(cuboid), Ball(p, r)) => {
            let (normal, depth) = ball_cuboid_penetration(*p, *r, cuboid);
            (-normal, depth)
        }
        // Turned the same way, out of the box with both half sizes.
        (Cuboid(a), Cuboid(b)) => aligned_penetration(a.centre, a.half + b.half, b),
        _ => unreachable!("the pair has no formula"),
    }
}

/// How to part a point at `p`, relative to the centre of a ball of `radius` that holds it, by
/// the shortest move: straight out from the centre, or against `vel` from the centre itself.
#[inline(always)]
fn out_of_ball(p: Vec3, radius: f32, vel: Vec3) -> (Vec3, f32) {
    match length_and_direction(p) {
        Some((length, normal)) => (normal, radius - length),
        None => (against(vel), radius),
    }
}

/// How to part a point at `p` from a box turned as `cuboid` is, at its centre, with half size
/// `half`, which holds it, by the shortest move: through its nearest face.
#[inline(always)]
fn aligned_penetration(p: Vec3, half: Vec3, cuboid: &Cuboid) -> (Vec3, f32) {
    let (normal, depth) = out_of_aabb(cuboid.local(p), half);
    (cuboid.in_world(normal), depth)
}

/// How to part a ball at `centre` from `cuboid`, which it overlaps, by the shortest move: out
/// from the nearest point of the box, or if the centre is in the box, through its nearest face.
#[inline(always)]
fn ball_cuboid_penetration(centre: Vec3, radius: f32, cuboid: &Cuboid) -> (Vec3, f32) {
    let p = cuboid.local(centre);
    let half = cuboid.half;
    let (normal, depth) = match length_and_direction(outside_aabb(p, half)) {
        Some((length, normal)) => (normal, radius - length),
        None => {
            let (normal, depth) = out_of_aabb(p, half);
            (normal, radius + depth)
        }
    };
    (cuboid.in_world(normal), depth)
}

/// The way out of a box of half size `half` that doesn't turn for a point at `p` in it,
/// relative to its centre: through its nearest face, and how far. That is the face on `p`'s
/// side of the centre along the axis where `p` is the least deep, the first of +x, -x, +y, -y,
/// +z, -z where it is as deep along several.
#[inline(always)]
fn out_of_aabb(p: Vec3, half: Vec3) -> (Vec3, f32) {
    // `half.x - |p.x|` is the depth through the nearer of the two faces along x, exactly.
    let depth = half - p.abs();
    let side = Vec3::select(p.cmplt(Vec3::ZERO), Vec3::NEG_ONE, Vec3::ONE);
    if depth.x <= depth.y && depth.x <= depth.z {
        (Vec3::new(side.x, 0.0, 0.0), depth.x)
    } else if depth.y <= depth.z {
        (Vec3::new(0.0, side.y, 0.0), depth.y)
    } else {
        (Vec3::new(0.0, 0.0, side.z), depth.z)
    }
}

/// The length of `v` and its direction, a unit vector, or `None` if it is too short to have a
/// direction.
#[inline(always)]
pub(super) fn length_and_direction(v: Vec3) -> Option<(f32, Vec3)> {
    let squared = v.length_squared();
    // A square that neither underflows nor overflows has an accurate root.
    if squared.is_normal() {
        let length = squared.sqrt();
        return Some((length, v / length));
    }
    let direction = unit(v)?;
    Some((v.dot(direction), direction))
}
