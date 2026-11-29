//! Whether two colliders overlap, and the shortest move that parts them: [`Collides`] and
//! [`Penetrates`] between any two colliders, whatever their shapes and transformations.
//!
//! Built-in shapes that their transformations keep as they are (see [`Shape::primitive`] and
//! [`Transformation3d::rotation_and_scale`]) have exact formulas: points, balls and boxes
//! against each other, except two boxes turned different ways. Every other pair goes through
//! GJK, and EPA for the way out, on the colliders' support functions.
//!
//! Touching counts as overlapping, as in the casts: shapes that only touch collide, and the
//! shortest move that parts them is zero. Where the pair has a formula, `penetrates` gives a
//! vector exactly when `collides` is true.
//!
//! The trait impls are `#[inline]`, so that a generic instance is in every codegen unit that
//! calls it, and the match on the pair's forms, with the formulas and ways out for the basic
//! pairs, is `#[inline(always)]`, as in 2D. A call left in the caller hides which pair it is, so
//! every other pair's code stays, and it hands its answer back through memory: a caller that
//! reads it with a load wider than the callee's stores stalls, for about 5 ns.

use crate::Vec3;
use crate::algorithm::{epa, gjk};
use crate::collider::Collider;
use crate::interactions::cast::{Cuboid, Form};
use crate::property::support::Support;
use crate::relation::cast::unit;
use crate::relation::collides::Collides;
use crate::relation::penetrates::Penetrates;
use crate::shape::Shape;
use crate::transformation::Transformation3d;

const GJK_MAX_ITERATIONS: usize = 30;

impl<S1, S2, T1, T2> Collides<Collider<'_, S2, T2>> for Collider<'_, S1, T1>
where
    S1: Shape + Support,
    S2: Shape + Support,
    T1: Transformation3d,
    T2: Transformation3d,
{
    #[inline]
    fn collides(&self, other: &Collider<'_, S2, T2>) -> bool {
        match overlaps(&Form::of(self), &Form::of(other)) {
            Some(overlaps) => overlaps,
            None => gjk(
                |dir| self.support(dir),
                |dir| other.support(dir),
                GJK_MAX_ITERATIONS,
            )
            .is_some(),
        }
    }
}

impl<S1, S2, T1, T2> Penetrates<Collider<'_, S2, T2>> for Collider<'_, S1, T1>
where
    S1: Shape + Support,
    S2: Shape + Support,
    T1: Transformation3d,
    T2: Transformation3d,
{
    #[inline]
    fn penetrates(&self, other: &Collider<'_, S2, T2>) -> Option<Vec3> {
        let (x, y) = (Form::of(self), Form::of(other));
        let Some(overlaps) = overlaps(&x, &y) else {
            let (support_a, support_b) = (|dir| self.support(dir), |dir| other.support(dir));
            let simplex = gjk(support_a, support_b, GJK_MAX_ITERATIONS)?;
            // EPA's vector pushes `other` away from `self`.
            return Some(-epa(simplex, support_a, support_b));
        };
        overlaps.then(|| penetration(&x, &y))
    }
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
fn outside_aabb(p: Vec3, half: Vec3) -> Vec3 {
    p - p.max(-half).min(half)
}

/// The shortest move that parts `a` from `b`, which it overlaps now. Where every direction
/// parts them as soon, as for a point at a ball's centre, it is along +x. Only for pairs with
/// an exact formula.
#[inline(always)]
fn penetration(a: &Form, b: &Form) -> Vec3 {
    use Form::{Ball, Cuboid, Point};
    match (a, b) {
        (Point(_), Point(_)) => Vec3::ZERO,
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => out_of_ball(*p - *q, *r),
        (Ball(p, r), Ball(q, s)) => out_of_ball(*p - *q, r + s),
        (Point(p), Cuboid(cuboid)) => point_cuboid_penetration(*p, cuboid),
        (Cuboid(cuboid), Point(p)) => -point_cuboid_penetration(*p, cuboid),
        (Ball(p, r), Cuboid(cuboid)) => ball_cuboid_penetration(*p, *r, cuboid),
        (Cuboid(cuboid), Ball(p, r)) => -ball_cuboid_penetration(*p, *r, cuboid),
        (Cuboid(a), Cuboid(b)) => {
            let (normal, depth) = out_of_aabb(b.local(a.centre), a.half + b.half);
            b.in_world(normal * depth)
        }
        _ => unreachable!("the pair has no formula"),
    }
}

/// The shortest move that parts a point at `p`, relative to the centre of a ball of `radius`
/// that holds it, from the ball: straight out from the centre, or along +x from the centre
/// itself.
#[inline(always)]
fn out_of_ball(p: Vec3, radius: f32) -> Vec3 {
    match length_and_direction(p) {
        Some((length, direction)) => direction * (radius - length),
        None => Vec3::new(radius, 0.0, 0.0),
    }
}

/// The shortest move that parts a point at `p` from `cuboid`, which holds it: through its
/// nearest face.
#[inline(always)]
fn point_cuboid_penetration(p: Vec3, cuboid: &Cuboid) -> Vec3 {
    let (normal, depth) = out_of_aabb(cuboid.local(p), cuboid.half);
    cuboid.in_world(normal * depth)
}

/// The shortest move that parts a ball at `centre` from `cuboid`, which it overlaps: out from
/// the nearest point of the box, or if the centre is in the box, through its nearest face.
#[inline(always)]
fn ball_cuboid_penetration(centre: Vec3, radius: f32, cuboid: &Cuboid) -> Vec3 {
    let p = cuboid.local(centre);
    let half = cuboid.half;
    let local = match length_and_direction(outside_aabb(p, half)) {
        Some((length, direction)) => direction * (radius - length),
        None => {
            let (normal, depth) = out_of_aabb(p, half);
            normal * (radius + depth)
        }
    };
    cuboid.in_world(local)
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
fn length_and_direction(v: Vec3) -> Option<(f32, Vec3)> {
    let squared = v.length_squared();
    // A square that neither underflows nor overflows has an accurate root.
    if squared.is_normal() {
        let length = squared.sqrt();
        return Some((length, v / length));
    }
    let direction = unit(v)?;
    Some((v.dot(direction), direction))
}
