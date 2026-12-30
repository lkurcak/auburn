//! Whether two colliders overlap, and the shortest move that parts them:
//! [`Collider::collides`] and [`Collider::penetrates`] between any two colliders, whatever their
//! shapes and transformations.
//!
//! Built-in shapes that their transformations keep as they are (see [`Shape::primitive`] and
//! [`Transformation3d::rotation_and_scale`]) have exact formulas: points, balls and boxes
//! against each other, and two boxes turned different ways by the separating axis test, in
//! [`separating_axes`]. So does a segment against a point, a box or another segment, out of
//! line, in [`segments`], and a capsule against any of them, or a ball against a segment, in
//! [`capsules`]. Every other pair goes through GJK, and EPA for the way out, on the colliders'
//! support functions, measured from `b`'s origin.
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
//! Two boxes turned different ways take the separating axis test, in [`separating_axes`],
//! inlined: `collides` and `penetrates` take them first, by [`turned_boxes`], after an `if` on
//! [`can_be_turned_boxes`], which rustc settles for each pair of types, so that no other pair's
//! code has the test. For two turned boxes, LLVM leaves `collides` a call in the benchmarks'
//! loop, which takes the colliders by reference. Forced inline, `collides` made 3D ball–box at
//! `Vec3`, which never runs the test, store its forms and read them back with wider loads.
//!
//! A box that doesn't turn and a segment along x, y or z are two boxes turned the same way, by
//! [`upright_boxes`]: `collides` and `penetrates` take them next, after an `if` on
//! [`can_be_box_and_segment`], and any other box and segment out of line, by
//! [`are_box_and_segment`].
//!
//! Points, balls and boxes against each other go by a path of their own, [`basic_overlaps`]
//! and [`basic_penetrates`], which `collides` and `penetrates` pick by an `if` on
//! [`Shape::BASIC`], so that those pairs' code has none of the other pairs'. For the other
//! pairs, they take a capsule's and a segment's first, and hand the rest to the same functions.
//! Two points, balls or boxes that a [`Shape3d`] or a game's enum of shapes hands out, by
//! [`Shape::primitive`], `collides` and `penetrates` hand to themselves first, with colliders of
//! their own types, by [`by_types!`], and the other pairs of those shapes out of line, to
//! [`collides_others`] and [`penetrates_others`], which hand each built-in shape on as its own
//! type too.
//!
//! [`Shape3d`]: crate::shape::Shape3d

use crate::Vec3;
use crate::algorithm::{epa, gjk};
use crate::cast::{against, unit};
use crate::collider::Collider;
use crate::interactions::by_type::{self, by_own_types, by_types};
use crate::interactions::cast::{
    Cuboid, Form, are_box_and_segment, can_be_box_and_segment, can_be_turned_boxes,
    own_support, support_from, turned_boxes, upright_boxes,
};
use crate::interactions::cylinders::{self, FacePair};
use crate::interactions::polyhedra::{self, can_be_polyhedron};
use crate::interactions::{capsules, segments, separating_axes};
use crate::shape::Shape;
use crate::transformation::Transformation3d;
use std::hint::select_unpredictable;

/// [`Collider::collides`].
///
/// Two points, balls or boxes that a [`Shape3d`](crate::shape::Shape3d) or a game's enum of
/// shapes hands out it hands to itself, with colliders of their own types, and any other pair of
/// which either shape can be any to [`collides_others`], out of line, as 2D's does. LLVM leaves it
/// a call still: forced inline, as [`penetrates`] is, it made ball–box `collides` at `Vec3` store
/// its forms and read them back with wider loads.
#[inline]
pub(crate) fn collides<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    by_types!(S1, S2, |a, b| collides(a, b));
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return collides_others(*a, *b);
    }
    collides_of_types(a, b)
}

/// [`collides`] of shapes whose types say what they are, or of a pair with a shape of the game's
/// own: all but the built-in shapes that a shape's `primitive` gives.
#[cfg_attr(not(debug_assertions), inline(always))]
fn collides_of_types<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { can_be_turned_boxes::<S1, S2, T1, T2>() }
        && let Some((r, s)) = turned_boxes(a, b)
    {
        return separating_axes::overlap(&r, &s);
    }
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = upright_boxes(a, b)
    {
        // Turned the same way, two boxes have a formula.
        return basic_overlaps(&r, &s) == Some(true);
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return collides_out_of_line(*a, *b);
    }
    if const { can_be_polyhedron::<S1, S2>() }
        && let Some(overlaps) = polyhedra::collides(*a, *b)
    {
        return overlaps;
    }
    collides_by_forms(a, b)
}

/// [`collides`] by the pair's forms, as [`Form::of`] finds them: all but two boxes turned different
/// ways, and a box that doesn't turn and a segment along an axis, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn collides_by_forms<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        return match basic_overlaps(&Form::of(a), &Form::of(b)) {
            Some(overlaps) => overlaps,
            None => support_collides(a, b),
        };
    }
    match overlaps(&Form::of(a), &Form::of(b)) {
        Some(overlaps) => overlaps,
        None if capsules::is_pair(&Form::of(a), &Form::of(b)) => capsules::collides(a, b),
        None => support_collides(a, b),
    }
}

/// [`collides`] of a pair of which either shape can be any shape, out of line, but two points,
/// balls or boxes: each built-in shape by its own types' path, and any other shape by
/// [`collides_of_types`]. See [`by_type`].
#[inline(never)]
fn collides_others<S1, S2, T1, T2>(a: Collider<'_, S1, T1>, b: Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| collides_by_own_types(*a, *b));
    collides_of_types(a, b)
}

/// [`collides`] with colliders of the shapes' own types that [`collides_others`] finds, out of
/// line: see [`by_type`].
#[inline(never)]
fn collides_by_own_types<S1, S2, T1, T2>(a: Collider<'_, S1, T1>, b: Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    collides(&a, &b)
}

/// [`collides_by_forms`], out of line, for a box and a segment that aren't two upright boxes:
/// see [`are_box_and_segment`].
#[inline(never)]
fn collides_out_of_line<S1, S2, T1, T2>(a: Collider<'_, S1, T1>, b: Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    collides_by_forms(&a, &b)
}

/// [`collides`] through the colliders' support functions, by GJK, measured from `b`'s origin, as
/// the casts measure them. By the forms' [`core`](Form::core), which a cast rounds by the radii,
/// two of a game's own balls took up to 3 times as long.
pub(super) fn support_collides<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { cylinders::can_be_pair::<S1, S2>() }
        && FacePair::of(a, b, Vec3::ZERO, 0.0).is_some_and(|pair| pair.is_apart())
    {
        return false;
    }
    let origin = b.transformation.apply_to_origin();
    gjk(support_from(a, origin), own_support(b)).is_some()
}

/// [`Collider::penetrates`].
///
/// Two points, balls or boxes that a [`Shape3d`](crate::shape::Shape3d) or a game's enum of
/// shapes hands out it hands to itself, with colliders of their own types, and any other pair of
/// which either shape can be any to [`penetrates_others`], out of line, as [`collides`] does.
#[cfg_attr(not(debug_assertions), inline(always))]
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
    by_types!(S1, S2, |a, b| penetrates(a, b));
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return penetrates_others(*a, *b);
    }
    penetrates_of_types(a, b)
}

/// [`penetrates`] of shapes whose types say what they are, or of a pair with a shape of the game's
/// own: all but the built-in shapes that a shape's `primitive` gives.
#[cfg_attr(not(debug_assertions), inline(always))]
fn penetrates_of_types<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { can_be_turned_boxes::<S1, S2, T1, T2>() }
        && let Some((r, s)) = turned_boxes(a, b)
    {
        return separating_axes::penetrates(&r, &s);
    }
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = upright_boxes(a, b)
    {
        return basic_penetrates(a, b, &r, &s);
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return penetrates_out_of_line(*a, *b);
    }
    if const { can_be_polyhedron::<S1, S2>() }
        && let Some(way_out) = polyhedra::penetrates(*a, *b)
    {
        return way_out;
    }
    penetrates_by_forms(a, b)
}

/// [`penetrates`] of a pair of which either shape can be any shape, out of line, but two points,
/// balls or boxes: each built-in shape by its own types' path, and any other shape by
/// [`penetrates_of_types`]. See [`by_type`].
#[inline(never)]
fn penetrates_others<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| penetrates_by_own_types(*a, *b));
    penetrates_of_types(a, b)
}

/// [`penetrates`] with colliders of the shapes' own types that [`penetrates_others`] finds, out
/// of line: see [`by_type`].
#[inline(never)]
fn penetrates_by_own_types<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    penetrates(&a, &b)
}

/// [`penetrates`] by the pair's forms, as [`Form::of`] finds them: all but two boxes turned different
/// ways, and a box that doesn't turn and a segment along an axis, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn penetrates_by_forms<S1, S2, T1, T2>(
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
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        return basic_penetrates(a, b, &x, &y);
    }
    if capsules::is_pair(&x, &y) {
        return capsules::penetrates(a, b);
    }
    if segments::is_pair(&x, &y) {
        return segments::penetrates(&x, &y);
    }
    basic_penetrates(a, b, &x, &y)
}

/// [`penetrates_by_forms`], out of line, for a box and a segment that aren't two upright boxes:
/// see [`are_box_and_segment`].
#[inline(never)]
fn penetrates_out_of_line<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    penetrates_by_forms(&a, &b)
}

/// [`penetrates`] through the colliders' support functions, by GJK, as [`support_collides`] has
/// it, and EPA. Inlined where it is called: as a call, a point's `penetrates` against a
/// polyhedron, which never comes here, took 5 ns more.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn support_penetrates<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let faces = if const { cylinders::can_be_pair::<S1, S2>() } {
        FacePair::of(a, b, Vec3::ZERO, 0.0)
    } else {
        None
    };
    if faces.is_some_and(|pair| pair.is_apart()) {
        return None;
    }
    let origin = b.transformation.apply_to_origin();
    let simplex = gjk(support_from(a, origin), own_support(b))?;
    // EPA's vector pushes `b` away from `a`. Handed the closures that GJK took, it had them kept in
    // memory for GJK too, and shapes that miss took up to 10 ns more.
    let way = -epa(simplex, support_from(a, origin), own_support(b));
    let by_a_face = faces.and_then(|pair| pair.out(way.length()));
    Some(by_a_face.map_or(way, |out| out.normal * out.far))
}

/// [`penetrates`] for a pair of points, balls and boxes, of forms `x` and `y`, and for any pair
/// without a formula, by [`support_penetrates`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn basic_penetrates<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    x: &Form,
    y: &Form,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let Some(way_out) = way_out(x, y) else {
        return support_penetrates(a, b);
    };
    way_out.map(|(normal, depth)| normal * depth)
}

/// How to part `a` from `b` by the shortest move, if it overlaps it (touching counts), by the
/// pair's exact formula: the unit normal out of `b`, and how far. `None` if the pair has none.
///
/// A point is in a box if it is no less than 0 deep through the face it is the least deep
/// through, which is the way out: so [`aligned_way_out`] tests the least depth, once, where
/// [`overlaps`] tests every axis. With that test, LLVM branched on each axis, which a point at
/// random passes as often as not, and 3D point–box `penetrates` took 7.6 ns instead of 2.2.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn way_out(a: &Form, b: &Form) -> Option<Option<(Vec3, f32)>> {
    use Form::{Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Cuboid(cuboid)) => aligned_way_out(*p, cuboid.half, cuboid),
        (Cuboid(cuboid), Point(p)) => {
            aligned_way_out(*p, cuboid.half, cuboid).map(|(normal, depth)| (-normal, depth))
        }
        // Turned the same way, out of the box with both half sizes.
        (Cuboid(a), Cuboid(b)) if a.turned_as(b) => aligned_way_out(a.center, a.half + b.half, b),
        _ => basic_overlaps(a, b)?.then(|| penetration(a, b, Vec3::ZERO)),
    })
}

/// Whether `a` overlaps `b` (touching counts), by the pair's exact formula: `None` if it has
/// none.
#[cfg_attr(not(debug_assertions), inline(always))]
fn overlaps(a: &Form, b: &Form) -> Option<bool> {
    use Form::{Cuboid, Point, Segment};
    match (a, b) {
        (Segment(_), Point(_) | Cuboid(_) | Segment(_)) | (Point(_) | Cuboid(_), Segment(_)) => {
            Some(segments::overlap(a, b))
        }
        _ => basic_overlaps(a, b),
    }
}

/// [`overlaps`] for points, balls and boxes: `None` for any other pair.
#[cfg_attr(not(debug_assertions), inline(always))]
fn basic_overlaps(a: &Form, b: &Form) -> Option<bool> {
    use Form::{Ball, Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Point(q)) => p == q,
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => in_ball(*p - *q, *r),
        (Ball(p, r), Ball(q, s)) => in_ball(*p - *q, r + s),
        (Point(p), Cuboid(cuboid)) | (Cuboid(cuboid), Point(p)) => in_cuboid(*p, cuboid),
        (Ball(p, r), Cuboid(cuboid)) | (Cuboid(cuboid), Ball(p, r)) => {
            ball_in_cuboid(*p, *r, cuboid)
        }
        // Turned the same way, `a` overlaps `b` while its center is in a box with both half
        // sizes.
        (Cuboid(a), Cuboid(b)) if a.turned_as(b) => in_aabb(b.local(a.center), a.half + b.half),
        // Turned different ways, `collides` takes them first, by `turned_boxes`.
        _ => return None,
    })
}

/// Whether a point at `p`, relative to the center of a ball of `radius`, is in it.
#[inline]
pub(super) fn in_ball(p: Vec3, radius: f32) -> bool {
    p.length_squared() <= radius * radius
}

/// Whether a point at `p` is in `cuboid`.
#[inline]
pub(super) fn in_cuboid(p: Vec3, cuboid: &Cuboid) -> bool {
    in_aabb(cuboid.local(p), cuboid.half)
}

/// Whether a point at `p`, relative to the center of a box of half size `half` that doesn't
/// turn, is in it.
#[inline]
fn in_aabb(p: Vec3, half: Vec3) -> bool {
    p.abs().cmple(half).all()
}

/// Whether a ball at `center` overlaps `cuboid`: whether its center is within `radius` of the
/// box.
#[inline]
fn ball_in_cuboid(center: Vec3, radius: f32, cuboid: &Cuboid) -> bool {
    in_rounded_aabb(cuboid.local(center), cuboid.half, radius)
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
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn outside_aabb(p: Vec3, half: Vec3) -> Vec3 {
    p - p.max(-half).min(half)
}

/// How to part `a` from `b`, which it overlaps now, by the shortest move: the unit normal out
/// of `b`, and how far. Where every direction parts them as soon, as for a point at a ball's
/// center or on another point, the normal is against `vel`, or +x at rest. Only for pairs with
/// an exact formula, and boxes turned the same way.
#[cfg_attr(not(debug_assertions), inline(always))]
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
        (Cuboid(a), Cuboid(b)) => aligned_penetration(a.center, a.half + b.half, b),
        _ => unreachable!("the pair has no formula"),
    }
}

/// How to part a point at `p`, relative to the center of a ball of `radius` that holds it, by
/// the shortest move: straight out from the center, or against `vel` from the center itself.
#[cfg_attr(not(debug_assertions), inline(always))]
fn out_of_ball(p: Vec3, radius: f32, vel: Vec3) -> (Vec3, f32) {
    match length_and_direction(p) {
        Some((length, normal)) => (normal, radius - length),
        None => (against(vel), radius),
    }
}

/// How to part a point at `p` from a box turned as `cuboid` is, at its center, with half size
/// `half`, which holds it, by the shortest move: through its nearest face.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_penetration(p: Vec3, half: Vec3, cuboid: &Cuboid) -> (Vec3, f32) {
    let (normal, depth) = out_of_aabb(cuboid.local(p), half);
    (cuboid.in_world(normal), depth)
}

/// [`aligned_penetration`], if the box holds the point (touching counts): `None` if it doesn't.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_way_out(p: Vec3, half: Vec3, cuboid: &Cuboid) -> Option<(Vec3, f32)> {
    let p = cuboid.local(p);
    let depth = half - p.abs();
    let least = depth.min_element();
    if least < 0.0 {
        return None;
    }
    Some((cuboid.in_world(nearest_face(p, depth)), least))
}

/// How to part a ball at `center` from `cuboid`, which it overlaps, by the shortest move: out
/// from the nearest point of the box, or if the center is in the box, through its nearest face.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn ball_cuboid_penetration(center: Vec3, radius: f32, cuboid: &Cuboid) -> (Vec3, f32) {
    let p = cuboid.local(center);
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
/// relative to its center: through its nearest face, and how far. That is the face on `p`'s
/// side of the center along the axis where `p` is the least deep, the first of +x, -x, +y, -y,
/// +z, -z where it is as deep along several.
#[cfg_attr(not(debug_assertions), inline(always))]
fn out_of_aabb(p: Vec3, half: Vec3) -> (Vec3, f32) {
    // `half.x - |p.x|` is the depth through the nearer of the two faces along x, exactly.
    let depth = half - p.abs();
    (nearest_face(p, depth), depth.min_element())
}

/// The normal out of the face of [`out_of_aabb`]'s box nearest to a point at `p`, which is
/// `depth` deep along each axis, through the nearer face.
///
/// Which face that is is a toss-up for a point at random, so it is picked without a branch, as
/// in 2D: by selects between 1 and 0, on comparisons that differ, `<=` and `<`. LLVM put two
/// alike into one vector comparison and branched on each lane of its answer.
#[cfg_attr(not(debug_assertions), inline(always))]
fn nearest_face(p: Vec3, depth: Vec3) -> Vec3 {
    // `+ 0.0` makes -0 +0, which is on the side of +x, +y and +z.
    let side = Vec3::ONE.copysign(p + 0.0);
    let x = select_unpredictable(depth.x <= depth.y.min(depth.z), 1.0, 0.0);
    let z = (1.0 - x) * select_unpredictable(depth.z < depth.y, 1.0, 0.0);
    // `+ 0.0` again, so that the other axes are +0, not -0 from a negative side.
    side * Vec3::new(x, 1.0 - x - z, z) + 0.0
}

/// The length of `v` and its direction, a unit vector, or `None` if it is too short to have a
/// direction.
#[cfg_attr(not(debug_assertions), inline(always))]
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
