//! The casts between any two colliders, whatever their shapes and transformations.
//!
//! Built-in shapes that their transformations keep as they are (see [`Shape::primitive`] and
//! [`Transformation3d::rotation_and_scale`]) have exact formulas: points, balls and boxes against
//! each other, and two boxes turned different ways by the separating axis test, in
//! [`separating_axes`], which each cast takes first, by [`turned_boxes`]. A box that doesn't turn
//! and a segment along x, y or z are two boxes turned the same way, which each cast takes next,
//! by [`upright_boxes`], and any other box and segment out of line, by [`are_box_and_segment`].
//! A segment has formulas against a point, a box or another segment, out of line, in
//! [`segments`], and a capsule, and a ball against a segment, have them against the shapes turned
//! the same way, in [`capsules`]. A cylinder has one on a flat face of a box or a polyhedron, in
//! [`cylinders`]. Every other pair goes through [`rounded_shape_cast`], on the
//! support functions of the colliders' cores, a ball's its center and a capsule's its segment,
//! rounded by its radius.
//!
//! [`Collider::toi`] and [`Collider::cast`] look only forward, from now on, and only for the
//! first touch, as a game's own formula would: [`touch`] gives it, with the contact's normal,
//! which `toi` doesn't use and the compiler leaves out. [`Collider::toi_and_exit`] looks
//! forward too, by [`entry_and_exit`]: it finds the entry as `touch` does, so that it is
//! `toi`'s, and the exit with it.
//!
//! If the shapes overlap already, [`Collider::cast`] parts them by the shortest move instead, as
//! [`Collider::penetrates`] does, in [`generic`](super::generic). Either way, [`contact_point`]
//! finds where they touch. Shapes that touch far along the path take their contact again from
//! nearby, as in 2D, by each test's own `from_nearby` or `hit_from_nearby`, and through the support
//! functions by [`touch_from_nearby`], but for a point, a ball or a capsule by the formula of a
//! ball against a box: at a corner, its normal is off by a rounding of the path over the radius.
//!
//! The formulas are `#[inline]`: without it they aren't inlined into the crate that casts.
//! `toi` and `toi_and_exit` themselves, the formulas of the casts for the basic pairs, the
//! matches on the pair's forms and the forms themselves are `#[inline(always)]`, as in 2D: LLVM
//! keeps some of them as calls otherwise, `toi` among them when it was only `#[inline]`. A call
//! hides which pair it is, so every other pair's code stays too. As in 2D, inlining is forced
//! only where `debug_assertions` is off.
//!
//! The matches on the pair's forms have only points, balls and boxes, and the other pairs go out
//! of line, to [`out_of_line_span`] and [`out_of_line_hit`], but for a capsule's, and a ball's
//! against a segment, which go to [`capsules`]' casts, inlined: a capsule turned as the other
//! shape is, as an upright character against a level's boxes, by the formula of a ball against a
//! box, as in 2D, and any other out of line. Points, balls and boxes against each other go by an
//! `if` on [`Shape::BASIC`] to [`basic_out_of_line_span`] and [`basic_out_of_line_hit`] instead,
//! which have none of the other pairs' code, and `toi` takes them by a path without its test for
//! a capsule's pairs. Two of them that a [`Shape3d`](crate::shape::Shape3d) or a game's enum of
//! shapes hands out, by [`Shape::primitive`], each cast hands to itself first, with colliders of
//! their own types, by [`by_types!`], and the other pairs of those shapes out of line, to a copy
//! that hands each built-in shape on as its own type too, as [`toi_others`].

use crate::algorithm::toi::{
    Cores, Radii, RayHit, Sweep, nearest_to_origin, out_along, overlaps_now, rounded_shape_cast,
    rounded_shape_toi,
};
use crate::algorithm::{epa, gjk};
use crate::cast::{CastHit, against, direction_and_speed, from_span, is_at_rest, unit};
use crate::collider::Collider;
use crate::interactions::by_type::{self, by_own_types, by_types};
use crate::interactions::cylinders::{self, FacePair, Faced};
use crate::interactions::generic::{
    in_rounded_aabb, length_and_direction, outside_aabb, penetration,
};
use crate::interactions::polyhedra::{self, can_be_polyhedron};
use crate::interactions::{capsules, segments, separating_axes};
use crate::shape::{Primitive, Shape};
use crate::transformation::{Transformation3d, turned};
use crate::{Quat, Vec3};
use std::hint::select_unpredictable;

/// [`Collider::toi_and_exit`].
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn toi_and_exit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    by_types!(S1, S2, |a, b| toi_and_exit_of_types(
        *a, *b, vel.x, vel.y, vel.z
    ));
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return toi_and_exit_others(*a, *b, vel.x, vel.y, vel.z);
    }
    toi_and_exit_of_shapes(a, b, vel)
}

/// [`toi_and_exit`] of shapes whose types say what they are, or of a pair with a shape of the
/// game's own: all but the built-in shapes that a shape's `primitive` gives, which
/// [`toi_and_exit_of_types`] takes.
#[cfg_attr(not(debug_assertions), inline(always))]
fn toi_and_exit_of_shapes<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { can_be_turned_boxes::<S1, S2, T1, T2>() }
        && let Some((r, s)) = turned_boxes(a, b)
    {
        return from_span::toi_and_exit(separating_axes::span(&r, &s, vel));
    }
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = upright_boxes(a, b)
    {
        return entry_and_exit(&r, &s, vel).flatten();
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return toi_and_exit_out_of_line(*a, *b, vel.x, vel.y, vel.z);
    }
    if const { can_be_polyhedron::<S1, S2>() }
        && let Some(span) = polyhedra::toi_and_exit(*a, *b, vel.x, vel.y, vel.z)
    {
        return span;
    }
    toi_and_exit_by_forms(a, b, vel)
}

/// [`toi_and_exit`] by the pair's forms, as [`Form::of`] finds them: all but two boxes turned different
/// ways, and a box that doesn't turn and a segment along an axis, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn toi_and_exit_by_forms<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    match entry_and_exit(&x, &y, vel) {
        Some(entry_and_exit) => entry_and_exit,
        None => {
            if const { S1::BASIC.0 && S2::BASIC.0 } {
                from_span::toi_and_exit(basic_out_of_line_span(a, b, vel))
            } else if capsules::is_pair(&x, &y) {
                capsules::toi_and_exit(a, b, &x, &y, vel)
            } else {
                from_span::toi_and_exit(out_of_line_span(a, b, vel))
            }
        }
    }
}

/// [`toi_and_exit_by_forms`], out of line, for a box and a segment that aren't two upright boxes:
/// see [`are_box_and_segment`].
#[inline(never)]
fn toi_and_exit_out_of_line<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    toi_and_exit_by_forms(&a, &b, Vec3::new(x, y, z))
}

/// [`Collider::toi`].
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn toi<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    by_types!(S1, S2, |a, b| toi_of_types(
        *a, *b, vel.x, vel.y, vel.z
    ));
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return toi_others(*a, *b, vel.x, vel.y, vel.z);
    }
    toi_of_shapes(a, b, vel)
}

/// [`toi`] of shapes whose types say what they are, or of a pair with a shape of the game's own:
/// all but the built-in shapes that a shape's `primitive` gives, which [`toi_of_types`] takes.
#[cfg_attr(not(debug_assertions), inline(always))]
fn toi_of_shapes<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { can_be_turned_boxes::<S1, S2, T1, T2>() }
        && let Some((r, s)) = turned_boxes(a, b)
    {
        return from_span::toi(separating_axes::span(&r, &s, vel));
    }
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = upright_boxes(a, b)
    {
        return entry(&r, &s, vel).flatten();
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return toi_out_of_line(*a, *b, vel.x, vel.y, vel.z);
    }
    if const { can_be_polyhedron::<S1, S2>() }
        && let Some(toi) = polyhedra::toi(*a, *b, vel.x, vel.y, vel.z)
    {
        return toi;
    }
    toi_by_forms(a, b, vel)
}

/// [`toi`] by the pair's forms, as [`Form::of`] finds them: all but two boxes turned different
/// ways, and a box that doesn't turn and a segment along an axis, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn toi_by_forms<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        return match entry(&x, &y, vel) {
            Some(entry) => entry,
            None => basic_out_of_line_toi(a, b, vel),
        };
    }
    match entry(&x, &y, vel) {
        Some(entry) => entry,
        None if capsules::is_pair(&x, &y) => capsules::toi(a, b, &x, &y, vel),
        None => out_of_line_toi(a, b, vel),
    }
}

/// [`toi_by_forms`], out of line, for a box and a segment that aren't two upright boxes:
/// see [`are_box_and_segment`].
#[inline(never)]
fn toi_out_of_line<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    toi_by_forms(&a, &b, Vec3::new(x, y, z))
}

/// Whether shapes `S1` and `S2`, under `T1` and `T2`, can be two boxes turned different ways:
/// whether both can be boxes and one of the transformations can turn its shape.
///
/// Each query takes such boxes first, by [`turned_boxes`], after an `if` on this, in an inline
/// `const`, so that rustc leaves the separating axis test out of every other pair's code
/// before LLVM sees it. In `turned_boxes` itself, the `if` left the call of it, and the loops
/// at `Vec3` positions moved: two balls' `toi_and_exit` branched otherwise.
pub(super) const fn can_be_turned_boxes<S1, S2, T1, T2>() -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    S1::BOX.0 && S2::BOX.0 && (T1::TURNS.0 || T2::TURNS.0)
}

/// Two boxes turned different ways, if `a` and `b` are: they take the separating axis test, in
/// [`separating_axes`], which each query tries before its match on the pair's forms, if
/// [`can_be_turned_boxes`]. Those matches leave them out, as they did when they went through
/// GJK.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn turned_boxes<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<(Cuboid, Cuboid)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match (Form::of(a), Form::of(b)) {
        (Form::Cuboid(a), Form::Cuboid(b)) if !a.turned_as(&b) => Some((a, b)),
        _ => None,
    }
}

/// Whether shapes `S1` and `S2` can be a box and a segment, either way round, by [`Shape::BOX`]
/// and [`Shape::SEGMENT`].
///
/// Each query takes a box that doesn't turn and a segment along an axis first, by
/// [`upright_boxes`], after an `if` on this, in an inline `const`, as it takes two turned boxes,
/// so that rustc leaves the test out of every other pair's code.
pub(super) const fn can_be_box_and_segment<S1: Shape, S2: Shape>() -> bool {
    (S1::BOX.0 && S2::SEGMENT.0) || (S1::SEGMENT.0 && S2::BOX.0)
}

/// Whether shapes `S1` and `S2` can only be a box and a segment, either way round, as a [`Box3d`]
/// and a [`Segment`](crate::shape::Segment) are: one can't be a segment, and the other can't be a
/// box.
///
/// Each query takes such a pair, but for two upright boxes, out of line, by a copy of itself that
/// takes the colliders, as 2D's do: inlined, the forms it built for the polygons' test were
/// stored on every pass of a loop that took the formula.
///
/// The casts' copies take `vel` as three `f32`s, which go in vector registers. A `Vec3` goes in
/// integer ones, as a struct of 12 bytes: the loop stored it to the stack for the call, as 8 bytes
/// and 4, and the formula read its y and z back with one load across both stores, which stalls.
/// Passed by reference, it moved three of the loops of two turned boxes, which never take it.
///
/// [`Box3d`]: crate::shape::Box3d
pub(super) const fn are_box_and_segment<S1: Shape, S2: Shape>() -> bool {
    (S1::BOX.0 && !S1::SEGMENT.0 && S2::SEGMENT.0 && !S2::BOX.0)
        || (S1::SEGMENT.0 && !S1::BOX.0 && S2::BOX.0 && !S2::SEGMENT.0)
}

/// A box that doesn't turn and a segment along x, y or z, if `a` and `b` are, as a game's crates
/// against a level's beams and posts: as two boxes turned the same way, in the order of `a` and
/// `b`, the segment's the box of no width along it, by [`Segment::upright_box`]. `None` for any
/// other pair.
///
/// Each query takes them after two turned boxes, if [`can_be_box_and_segment`], by the basic
/// pairs' formulas. By the separating axis test, out of line, a box's `collides` against a
/// segment took 18.1 ns at `Vec3`, to the formula's 1.4, and its `toi` 56.3, to 3.4.
///
/// It finds the box's form first, and the segment's only if the box doesn't turn: finding both
/// first, it made a turned box's `collides` against a segment take 41.6 ns instead of 34.6, as a
/// turned segment's ends turn by a quaternion each.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn upright_boxes<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<(Form, Form)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { S1::BOX.0 }
        && let Form::Cuboid(c) = Form::of(a)
        && c.upright()
    {
        return match Form::of(b) {
            Form::Segment(s) => Some((Form::Cuboid(c), Form::Cuboid(s.upright_box()?))),
            _ => None,
        };
    }
    if const { S2::BOX.0 }
        && let Form::Cuboid(c) = Form::of(b)
        && c.upright()
    {
        return match Form::of(a) {
            Form::Segment(s) => Some((Form::Cuboid(s.upright_box()?), Form::Cuboid(c))),
            _ => None,
        };
    }
    None
}

/// [`toi`] of two built-in shapes that a game's enum of shapes hands out, with colliders of their
/// own types, out of line, and with `vel` as three `f32`s, as [`toi_out_of_line`] takes it: see
/// [`by_types!`] and [`by_own_types!`].
///
/// Inlined, as in 2D, the nine pairs' casts of points, balls and boxes were one loop, which copied
/// `vel` to the stack in two stores and read it back with loads across both: ball–ball `toi` at
/// `Vec3` took 19.5 ns, where it took 14.8 through the forms, and takes 12.4, to its own types'
/// 11.9. Inlined into [`toi_others`], the other pairs' did as badly.
#[inline(never)]
fn toi_of_types<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    toi(&a, &b, Vec3::new(x, y, z))
}

/// [`toi`] of a pair of which either shape can be any shape, out of line, with `vel` as three
/// `f32`s, but two points, balls or boxes: each built-in shape by its own types' path, and any
/// other shape by [`toi_of_shapes`]. See [`by_type`].
#[inline(never)]
fn toi_others<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| toi_of_types(*a, *b, x, y, z));
    toi_of_shapes(a, b, Vec3::new(x, y, z))
}

/// [`toi_and_exit`] as [`toi_of_types`] takes [`toi`].
#[inline(never)]
fn toi_and_exit_of_types<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    toi_and_exit(&a, &b, Vec3::new(x, y, z))
}

/// [`toi_and_exit`] of a pair of which either shape can be any shape, as [`toi_others`] takes
/// [`toi`].
#[inline(never)]
fn toi_and_exit_others<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| toi_and_exit_of_types(*a, *b, x, y, z));
    toi_and_exit_of_shapes(a, b, Vec3::new(x, y, z))
}

/// [`hit`] as [`toi_of_types`] takes [`toi`].
#[inline(never)]
fn hit_of_types<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    hit(&a, &b, Vec3::new(x, y, z))
}

/// [`hit`] of a pair of which either shape can be any shape, as [`toi_others`] takes [`toi`].
#[inline(never)]
fn hit_others<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| hit_of_types(*a, *b, x, y, z));
    hit_of_shapes(a, b, Vec3::new(x, y, z))
}

/// When `a`, moving at `vel`, overlaps `b` (touching counts), for a pair that the matches on the
/// forms leave out, but for two boxes turned different ways, which the casts take first, and a
/// capsule's pairs, which they take to [`capsules`]: a segment's pairs by their formulas, over all
/// of time, and any other pair through the support functions of the colliders' cores, a ball's
/// being its center, rounded by its radius, from now on, which [`from_span`] leaves as it is.
/// From when to when, or `None` if never.
///
/// It finds the forms again, rather than taking the caller's: out of line, it wouldn't know
/// them, and every pair would have the code of all three casts, which made GJK slower.
fn out_of_line_span<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if segments::is_pair(&x, &y)
        && let Some(span) = segments::span(&x, &y, vel)
    {
        return span;
    }
    basic_out_of_line_span(a, b, vel)
}

/// [`out_of_line_span`]'s entry, from now on, as [`Collider::toi`] takes it: through the support
/// functions, with no exit.
fn out_of_line_toi<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if segments::is_pair(&x, &y)
        && let Some(span) = segments::span(&x, &y, vel)
    {
        return from_span::toi(span);
    }
    basic_out_of_line_toi(a, b, vel)
}

/// [`out_of_line_span`] for a pair of points, balls and boxes, and for any pair without a
/// formula: through support functions.
fn basic_out_of_line_span<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    let place = x.origin(a) - y.origin(b);
    let (core_a, core_b) = (x.core(a, place), y.core(b, Vec3::ZERO));
    let span = || rounded_shape_cast(core_a, core_b, radii(a, &x, b, &y), vel);
    if const { cylinders::can_be_pair::<S1, S2>() }
        && let Some(pair) = FacePair::of(a, b, Vec3::ZERO, 0.0)
    {
        match pair.cast(vel) {
            Faced::Never => return None,
            Faced::On(hit) => {
                let exit = span().map_or(hit.time, |(_, exit)| exit.max(hit.time));
                return Some((hit.time, exit));
            }
            Faced::Unsure => {}
        }
    }
    span()
}

/// [`basic_out_of_line_span`]'s entry, as [`out_of_line_toi`] has it.
fn basic_out_of_line_toi<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { cylinders::can_be_pair::<S1, S2>() }
        && let Some(pair) = FacePair::of(a, b, Vec3::ZERO, 0.0)
    {
        match pair.cast(vel) {
            Faced::Never => return None,
            Faced::On(hit) => return Some(hit.time),
            Faced::Unsure => {}
        }
    }
    let (x, y) = (Form::of(a), Form::of(b));
    let place = x.origin(a) - y.origin(b);
    let (core_a, core_b) = (x.core(a, place), y.core(b, Vec3::ZERO));
    rounded_shape_toi(core_a, core_b, radii(a, &x, b, &y), vel)
}

/// [`Collider::cast`]: when and how `a`, moving at `vel`, first touches `b` from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    by_types!(S1, S2, |a, b| hit_of_types(
        *a, *b, vel.x, vel.y, vel.z
    ));
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return hit_others(*a, *b, vel.x, vel.y, vel.z);
    }
    hit_of_shapes(a, b, vel)
}

/// [`hit`] of shapes whose types say what they are, or of a pair with a shape of the game's own:
/// all but the built-in shapes that a shape's `primitive` gives, which [`hit_of_types`] takes.
#[cfg_attr(not(debug_assertions), inline(always))]
fn hit_of_shapes<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { can_be_turned_boxes::<S1, S2, T1, T2>() }
        && let Some((r, s)) = turned_boxes(a, b)
    {
        return separating_axes::hit(&r, &s, vel);
    }
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = upright_boxes(a, b)
    {
        return formula_hit(&r, &s, vel).flatten();
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return hit_out_of_line(*a, *b, vel.x, vel.y, vel.z);
    }
    if const { can_be_polyhedron::<S1, S2>() }
        && let Some(hit) = polyhedra::hit(*a, *b, vel.x, vel.y, vel.z)
    {
        return hit;
    }
    hit_by_forms(a, b, vel)
}

/// [`hit`] by the pair's forms, as [`Form::of`] finds them: all but two boxes turned different
/// ways, and a box that doesn't turn and a segment along an axis, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn hit_by_forms<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    let Some(touch) = touch(&x, &y, vel) else {
        if const { S1::BASIC.0 && S2::BASIC.0 } {
            return basic_out_of_line_hit(a, b, vel);
        }
        if capsules::is_pair(&x, &y) {
            return capsules::hit(a, b, &x, &y, vel);
        }
        return out_of_line_hit(a, b, vel);
    };
    let Touch { time, normal } = touch?;
    Some(if time > 0.0 {
        CastHit {
            time,
            normal,
            point: contact_point(&x, &y, time * vel, normal),
        }
    } else {
        // They overlap now, touching counts: out by the shortest move.
        let (normal, depth) = penetration(&x, &y, vel);
        CastHit {
            time: 0.0,
            normal,
            point: contact_point(&x, &y, depth * normal, normal),
        }
    })
}

/// [`hit_by_forms`], out of line, for a box and a segment that aren't two upright boxes:
/// see [`are_box_and_segment`].
#[inline(never)]
fn hit_out_of_line<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    x: f32,
    y: f32,
    z: f32,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    hit_by_forms(&a, &b, Vec3::new(x, y, z))
}

/// When and how `a`, moving at `vel`, first touches `b` from now on, by the pair's exact
/// formula, as [`hit`] has it: `None` if it has none, and `Some(None)` if they never touch from
/// now on. For a box and a segment along an axis, which `hit` takes first: with `hit` taking its
/// own pairs by this, the basic pairs' loops of `cast` moved.
#[cfg_attr(not(debug_assertions), inline(always))]
fn formula_hit(a: &Form, b: &Form, vel: Vec3) -> Option<Option<CastHit>> {
    let Some(Touch { time, normal }) = touch(a, b, vel)? else {
        return Some(None);
    };
    Some(Some(if time > 0.0 {
        CastHit {
            time,
            normal,
            point: contact_point(a, b, time * vel, normal),
        }
    } else {
        // They overlap now, touching counts: out by the shortest move.
        let (normal, depth) = penetration(a, b, vel);
        CastHit {
            time: 0.0,
            normal,
            point: contact_point(a, b, depth * normal, normal),
        }
    }))
}

/// [`hit`] for a pair that the matches on the forms leave out, as [`out_of_line_span`] has it, so
/// that the time is `toi`'s. It finds the forms again, as that does.
fn out_of_line_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if segments::is_pair(&x, &y)
        && let Some(hit) = segments::hit(&x, &y, vel)
    {
        return hit;
    }
    basic_out_of_line_hit(a, b, vel)
}

/// [`out_of_line_hit`] for a pair of points, balls and boxes, and for any pair without a
/// formula, as [`basic_out_of_line_span`] has it.
fn basic_out_of_line_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    cores_hit((a, &x), (b, &y), Vec3::ZERO, radii(a, &x, b, &y), vel)
}

/// How `a`, moving at `vel`, first touches `b` from now on, by the pair's exact formula:
/// `None` if it has none, and `Some(None)` if they never touch from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn touch(a: &Form, b: &Form, vel: Vec3) -> Option<Option<Touch>> {
    use Form::{Ball, Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Point(q)) => point_point_touch(*p, *q, vel),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => point_ball_touch(*p - *q, *r, vel),
        (Ball(p, r), Ball(q, s)) => point_ball_touch(*p - *q, r + s, vel),
        (Point(p), Cuboid(cuboid)) => aligned_touch(*p, cuboid.half, cuboid, vel),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Cuboid(cuboid), Point(p)) => {
            aligned_touch(*p, cuboid.half, cuboid, -vel).map(Touch::swapped)
        }
        (Ball(p, r), Cuboid(cuboid)) => ball_cuboid_touch(*p, *r, cuboid, vel),
        (Cuboid(cuboid), Ball(p, r)) => ball_cuboid_touch(*p, *r, cuboid, -vel).map(Touch::swapped),
        // Turned the same way, `a` overlaps `b` while its center is in a box with both half
        // sizes.
        (Cuboid(a), Cuboid(b)) if a.turned_as(b) => {
            aligned_touch(a.center, a.half + b.half, b, vel)
        }
        _ => return None,
    })
}

/// A point where `a`, moved by `shift`, touches `b`, with `normal` the contact's normal. Only
/// for pairs with an exact formula.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn contact_point(a: &Form, b: &Form, shift: Vec3, normal: Vec3) -> Vec3 {
    use Form::{Ball, Cuboid, Point};
    match (a, b) {
        (_, Point(q)) => *q,
        (Point(p), _) => *p + shift,
        (_, Ball(q, r)) => *q + normal * *r,
        (Ball(p, r), _) => *p + shift - normal * *r,
        // Turned the same way.
        (Cuboid(a), Cuboid(b)) => b.touching(a, shift),
        _ => unreachable!("the pair has no formula"),
    }
}

/// Whether the core of a shape `S` under a transformation `T` can be curved, with no radius to
/// round it by, for all their types say, as [`Form::can_curve`] says whether a collider's is: a
/// shape that can be one of the game's own, or a ball or a capsule under a transformation that
/// can stretch it.
pub(super) const fn can_curve<S: Shape, T: Transformation3d>() -> bool {
    S::CURVED.0 && (S::OWN.0 || T::STRETCHES.0)
}

/// A pair's types, shapes `S1` and `S2` under transformations `T1` and `T2`, say whether either
/// core can be curved: a cast through the support functions takes them so, as
/// `cores_hit::<(S1, S2, T1, T2), _, _>`, and leaves its steps at a curve out of the code of
/// every pair that can't be.
impl<S1, S2, T1, T2> Cores for (S1, S2, T1, T2)
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    const CAN_CURVE: bool = can_curve::<S1, T1>() || can_curve::<S2, T2>();
}

/// `collider`'s support function, measured from its own origin, turned and scaled as its
/// transformation says, so that it is as precise far from the world's origin as near it.
///
/// Only under a transformation of the game's own that doesn't say how, whose
/// [`rotation_and_scale`](Transformation3d::rotation_and_scale) is `None`, does it go through the
/// world, where a rounding of its position moves each support point: by 1e-3 at 1e4 from the
/// origin, which turned the way out of a game's own shape by up to 0.2 rad.
pub(super) fn own_support<'s, S: Shape, T: Transformation3d>(
    collider: &'s Collider<'_, S, T>,
) -> impl Fn(Vec3) -> Vec3 + Copy + 's {
    // It asks how the shape is turned and scaled on each call, which only reads it off: what
    // the closure keeps goes through memory, and each thing more took time.
    move |dir| match collider.transformation.rotation_and_scale() {
        Some((rotation, scale)) => {
            let p = scale * collider.shape.support(collider.transformation.support_direction(dir));
            if const { T::TURNS.0 } { turned(rotation, p) } else { p }
        }
        None => collider.support(dir) - collider.transformation.apply_to_origin(),
    }
}

/// [`own_support`], measured from `origin`.
pub(super) fn support_from<'s, S: Shape, T: Transformation3d>(
    collider: &'s Collider<'_, S, T>,
    origin: Vec3,
) -> impl Fn(Vec3) -> Vec3 + Copy + 's {
    let (at, support) = (collider.transformation.apply_to_origin() - origin, own_support(collider));
    move |dir| at + support(dir)
}

/// The radii that round the cores of `a` and `b`, at their forms `x` and `y`, in a cast
/// through support functions: a ball's and a capsule's, and none for any other shape, and
/// whether either core can be curved.
pub(super) fn radii<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    b: &Collider<'_, S2, T2>,
    y: &Form,
) -> Radii
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let radius = |form: &Form| match form {
        Form::Ball(_, r) | Form::Rounded(_, r) => *r,
        _ => 0.0,
    };
    Radii {
        a: radius(x),
        b: radius(y),
        curved: x.can_curve(a) || y.can_curve(b),
    }
}

/// [`hit`], through the support functions of shapes' cores, rounded by `radii`, for `a` once it has
/// moved by `shift`, each shape with its form. A hit far along the path takes its contact again from
/// nearby, by [`touch_from_nearby`].
pub(super) fn cores_hit<S1, S2, T1, T2>(
    (a, x): (&Collider<'_, S1, T1>, &Form),
    (b, y): (&Collider<'_, S2, T2>, &Form),
    shift: Vec3,
    radii: Radii,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { cylinders::can_be_pair::<S1, S2>() }
        && let Some(pair) = FacePair::of(a, b, shift, radii.a + radii.b)
    {
        match pair.cast(vel) {
            Faced::Never => return None,
            Faced::On(hit) => return Some(hit),
            Faced::Unsure => {}
        }
    }
    let origin = y.origin(b);
    let place = x.origin(a) - origin + shift;
    let (core_a, core_b) = (x.core(a, place), y.core(b, Vec3::ZERO));
    if is_at_rest(vel) {
        // At rest, only shapes that overlap touch.
        if !overlaps_now(core_a, core_b, radii) {
            return None;
        }
    } else {
        // As `rounded_shape_toi` has it, so that the time is `toi`'s: from now on, by one ray
        // cast, which hits at once where they overlap now.
        let (dir, speed) = direction_and_speed(vel);
        let sweep = Sweep::new(core_a, core_b, radii, dir);
        let entry = sweep.enter()?;
        let time = entry.distance / speed;
        if time > 0.0 {
            let nearby = (sweep.far_ahead(&entry)).and_then(|ahead| {
                touch_from_nearby((a, x), (b, y), place + ahead * dir, radii, dir)
            });
            let hit = nearby.unwrap_or_else(|| sweep.touch::<(S1, S2, T1, T2)>(entry));
            return Some(CastHit {
                time,
                normal: hit.normal,
                point: hit.point + origin,
            });
        }
    }
    // They overlap now, touching counts: out by the shortest move.
    let normal = way_out::<(S1, S2, T1, T2), _, _>(core_a, core_b, radii).unwrap_or_else(|| against(vel));
    let hit = out_along::<(S1, S2, T1, T2), _, _>(core_a, core_b, radii, normal);
    Some(CastHit {
        time: 0.0,
        normal: hit.normal,
        point: hit.point + origin,
    })
}

/// How `a`, moving along the unit vector `dir`, touches `b`, from far away: by the same cast from
/// where its [`origin`](Form::origin) is at `place` from `b`'s, the set's length short of where they
/// touch. `None` if it doesn't first touch `b` from there, by rounding: the contact is then the far
/// cast's.
#[cold]
#[inline(never)]
fn touch_from_nearby<S1, S2, T1, T2>(
    (a, x): (&Collider<'_, S1, T1>, &Form),
    (b, y): (&Collider<'_, S2, T2>, &Form),
    place: Vec3,
    radii: Radii,
    dir: Vec3,
) -> Option<RayHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let sweep = Sweep::new(x.core(a, place), y.core(b, Vec3::ZERO), radii, dir);
    let entry = sweep.enter().filter(|entry| entry.distance > 0.0)?;
    Some(sweep.touch::<(S1, S2, T1, T2)>(entry))
}

/// The shortest way out for `a`, which overlaps `b` now: the unit normal out of `b`. `None` if
/// it can't be found, which happens only for shapes of no size.
pub(super) fn way_out<C, F1, F2>(core_a: F1, core_b: F2, radii: Radii) -> Option<Vec3>
where
    C: Cores,
    F1: Fn(Vec3) -> Vec3 + Copy,
    F2: Fn(Vec3) -> Vec3 + Copy,
{
    // If the cores don't overlap, out of the rounding, straight away from their nearest points.
    let near = nearest_to_origin(core_a, core_b).and_then(|(near, _)| unit(-near));
    let near = near.map(|normal| (normal, reach_past(core_a, core_b, normal)));
    if let Some((normal, past)) = near
        && past <= 0.0
    {
        return Some(normal);
    }
    // Otherwise EPA has the way out of the cores, after more steps where a core is curved, as its
    // limit says. Where they only touch, GJK finds no simplex with a direction for it to start from.
    let steps = if C::CAN_CURVE && radii.curved {
        epa::EPA_CURVED_ITERATIONS
    } else {
        epa::EPA_MAX_ITERATIONS
    };
    let out = gjk(core_a, core_b)
        .and_then(|simplex| epa::penetration(simplex, core_a, core_b, steps))
        .or_else(|| epa::touching(core_a, core_b, steps));
    match (near, out) {
        (Some((normal, past)), Some((_, reach))) if past <= reach => Some(normal),
        // EPA's normal pushes `b` away from `a`.
        (_, Some((normal, _))) => Some(-normal),
        (near, None) => near.map(|(normal, _)| normal),
    }
}

/// How far cores that are apart reach past each other along `normal`, the way between their nearest
/// points, a unit normal out of `b`, beyond a few roundings: not at all where it is the way out.
///
/// Where they are only a rounding apart, the way between the points is that rounding, and points
/// anywhere, so that they reach past each other along it by up to their size. With 1 rounding to 64 for
/// the few, the randomized suites' `touching` tests gave the same answers.
pub(super) fn reach_past<F1, F2>(core_a: F1, core_b: F2, normal: Vec3) -> f32
where
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
{
    let (a, b) = (core_a(-normal), core_b(normal));
    let size = a.abs().max(b.abs()).max_element();
    (b - a).dot(normal) - 4.0 * f32::EPSILON * size
}

/// How `a`, moving at `vel`, first touches `b` from now on: when, and the contact's normal
/// then, a unit vector out of `b`.
///
/// A time of 0 is now: they overlap already, touching counts, and the normal is the
/// formula's to fill or not, as [`hit`] parts them by the shortest move instead. So `toi` reads
/// the formula's time as it is, with no test for whether it is now.
#[derive(Clone, Copy)]
pub(super) struct Touch {
    pub(super) time: f32,
    pub(super) normal: Vec3,
}

impl Touch {
    /// Now: they overlap already.
    pub(super) const NOW: Self = Self {
        time: 0.0,
        normal: Vec3::ZERO,
    };

    /// How `b`, moving at `-vel`, first touches `a`, from how `a`, moving at `vel`, first
    /// touches `b`: at the same time, with the normal out of the other shape.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn swapped(self) -> Self {
        Self {
            normal: -self.normal,
            ..self
        }
    }
}

/// When `a`, moving at `vel`, first touches `b` from now on, as [`touch`] finds it, by the
/// pair's exact formula: `None` if it has none, and `Some(None)` if they never touch from now on.
///
/// Against a ball, it is [`entry_and_exit`]'s entry, which the compiler finds without the exit,
/// and which is 0 for a point in the ball by a select. [`touch`] branches first on whether the
/// point is in the ball, as its normal needs: two balls in the benchmarks overlap in two pairs
/// in five, and 2D ball–ball `toi` took 14.4 ns that way, where it takes 7.8 this way.
#[cfg_attr(not(debug_assertions), inline(always))]
fn entry(a: &Form, b: &Form, vel: Vec3) -> Option<Option<f32>> {
    use Form::{Ball, Point};
    match (a, b) {
        (Point(_) | Ball(..), Ball(..)) | (Ball(..), Point(_)) => {
            Some(entry_and_exit(a, b, vel)?.map(|(entry, _)| entry))
        }
        _ => Some(touch(a, b, vel)?.map(|touch| touch.time)),
    }
}

/// When `a`, moving at `vel`, first touches `b` from now on, as [`touch`] finds it, and when
/// it last does, by the pair's exact formula: `None` if it has none, and `Some(None)` if they
/// never touch from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
fn entry_and_exit(a: &Form, b: &Form, vel: Vec3) -> Option<Option<(f32, f32)>> {
    use Form::{Ball, Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Point(q)) => from_span::toi_and_exit(point_point(*p, *q, vel)),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => {
            point_ball_entry_and_exit(*p - *q, *r, vel)
        }
        (Ball(p, r), Ball(q, s)) => point_ball_entry_and_exit(*p - *q, r + s, vel),
        (Point(p), Cuboid(cuboid)) => aligned_entry_and_exit(*p, cuboid.half, cuboid, vel),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Cuboid(cuboid), Point(p)) => aligned_entry_and_exit(*p, cuboid.half, cuboid, -vel),
        (Ball(p, r), Cuboid(cuboid)) => ball_cuboid_entry_and_exit(*p, *r, cuboid, vel),
        (Cuboid(cuboid), Ball(p, r)) => ball_cuboid_entry_and_exit(*p, *r, cuboid, -vel),
        // Turned the same way, `a` overlaps `b` while its center is in a box with both half
        // sizes.
        (Cuboid(a), Cuboid(b)) if a.turned_as(b) => {
            aligned_entry_and_exit(a.center, a.half + b.half, b, vel)
        }
        _ => return None,
    })
}

/// A collider in world space, in a form with exact casts if it has one.
pub(super) enum Form {
    Point(Vec3),
    /// A ball's center and radius.
    Ball(Vec3, f32),
    Cuboid(Cuboid),
    Segment(Segment),
    /// A box rounded by a radius: a capsule is the box of no width along its segment, rounded by
    /// its radius, as a ball is its center rounded by its own. See [`capsules`].
    Rounded(Cuboid, f32),
    /// Anything else, cast through its support function: see [`core`](Self::core).
    Other,
}

/// A box in world space.
#[derive(Clone, Copy)]
pub(super) struct Cuboid {
    pub(super) center: Vec3,
    pub(super) rot: Quat,
    pub(super) half: Vec3,
}

/// A segment in world space: its ends, relative to `origin`, where its transformation puts its
/// frame's origin, so that it is as precise far from the world's origin as near it.
///
/// Its pairs have formulas of their own, in [`segments`], out of line, as only
/// a segment needs them.
#[derive(Clone, Copy)]
pub(super) struct Segment {
    pub(super) origin: Vec3,
    pub(super) ends: [Vec3; 2],
}

impl Segment {
    /// The segment as a box of no width along it, which a ball rounds by its radius, as it
    /// rounds a capsule's: see [`capsules`].
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn as_box(&self) -> Cuboid {
        let [p, q] = self.ends;
        Cuboid::along(self.origin + 0.5 * (p + q), q - p, Quat::IDENTITY)
    }

    /// The segment as a box of no width that doesn't turn, if it lies along x, y or z, as a
    /// level's beams and posts do: `None` if it lies along none of them. Against a box that
    /// doesn't turn, it makes two boxes turned the same way: see [`upright_boxes`].
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn upright_box(&self) -> Option<Cuboid> {
        let [p, q] = self.ends;
        let e = q - p;
        // One test of all three axes, as `Cuboid::along` has it.
        let along_an_axis = e.cmpeq(Vec3::ZERO).bitmask().count_ones() >= 2;
        along_an_axis.then(|| Cuboid {
            center: self.origin + 0.5 * (p + q),
            rot: Quat::IDENTITY,
            half: 0.5 * e.abs(),
        })
    }
}

impl Form {
    /// The collider's form: a point, ball or box's by [`basic`](Self::basic), which is all a
    /// [basic](Shape::BASIC) shape's code has.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn of<S: Shape, T: Transformation3d>(c: &Collider<'_, S, T>) -> Self {
        let shape = c.shape.primitive();
        // The queries leave out the test of two boxes turned different ways by these.
        debug_assert!(
            S::BOX.0 || !matches!(shape, Primitive::Box3d(_)),
            "a shape that can't be a box is one"
        );
        debug_assert!(
            S::SEGMENT.0 || !matches!(shape, Primitive::Segment(_)),
            "a shape that can't be a segment is one"
        );
        debug_assert!(
            S::POLYHEDRON.0 || !matches!(shape, Primitive::Poly3d(_)),
            "a shape that can't be a polyhedron is one"
        );
        debug_assert!(
            S::CAPSULE.0 || !matches!(shape, Primitive::Capsule(_)),
            "a shape that can't be a capsule is one"
        );
        debug_assert!(
            T::TURNS.0
                || (c.transformation.rotation_and_scale())
                    .is_none_or(|(rot, _)| same_rotation(rot, Quat::IDENTITY)),
            "a transformation that can't turn a shape turns it"
        );
        if const { S::BASIC.0 } {
            return Self::basic(shape, c.transformation);
        }
        if let Primitive::Point | Primitive::Ball(_) | Primitive::Box3d(_) = shape {
            return Self::basic(shape, c.transformation);
        }
        let Some((rot, scale)) = c.transformation.rotation_and_scale() else {
            return Form::Other;
        };
        let at = c.transformation.apply_to_origin();
        let s = scale.abs();
        match shape {
            // Mirrored, as a segment isn't symmetric about its origin.
            Primitive::Segment(segment) => {
                let ends = [segment.a, segment.b];
                // As 2D's polygons: turning by the identity multiplies by 0, which the compiler
                // can't leave out, as it isn't 0 for ∞.
                let ends = if same_rotation(rot, Quat::IDENTITY) && scale == Vec3::ONE {
                    ends
                } else {
                    ends.map(|p| turned(rot, scale * p))
                };
                Form::Segment(Segment { origin: at, ends })
            }
            // As a ball, a capsule stays one only if it is scaled the same along every axis.
            // Mirrored, as a segment is.
            Primitive::Capsule(capsule)
                if s.x.to_bits() == s.y.to_bits() && s.y.to_bits() == s.z.to_bits() =>
            {
                let (middle, e) = (0.5 * (capsule.a + capsule.b), capsule.b - capsule.a);
                let (center, e) = if same_rotation(rot, Quat::IDENTITY) && scale == Vec3::ONE {
                    (at + middle, e)
                } else {
                    (at + turned(rot, scale * middle), scale * e)
                };
                let radius = capsule.radius * s.x;
                // A capsule of one point is a ball, with the ball's formulas against every shape.
                // By the bitmask that `Cuboid::along` takes too, so that the two are one test:
                // `e == Vec3::ZERO` was a branch on each component.
                if e.cmpeq(Vec3::ZERO).bitmask() == 0b111 {
                    return Form::Ball(center, radius);
                }
                Form::Rounded(Cuboid::along(center, e, rot), radius)
            }
            _ => Form::Other,
        }
    }

    /// The form of a point, a ball or a box, `shape`, placed by `transformation`: any other
    /// shape's is [`Other`](Form::Other).
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn basic<T: Transformation3d>(shape: Primitive<'_>, transformation: &T) -> Self {
        let at = transformation.apply_to_origin();
        if let Primitive::Point = shape {
            return Form::Point(at);
        }
        let Some((rot, scale)) = transformation.rotation_and_scale() else {
            return Form::Other;
        };
        let s = scale.abs();
        match shape {
            // A ball stays a ball only if it is scaled the same along every axis. Compared as
            // bits, which is the same but for NaN, so that a scale that is one number, as
            // `Transform3d`'s, is known to be uniform without a check: a float compared with
            // itself isn't, as it could be NaN.
            Primitive::Ball(ball)
                if s.x.to_bits() == s.y.to_bits() && s.y.to_bits() == s.z.to_bits() =>
            {
                Form::Ball(at, ball.radius * s.x)
            }
            // Mirroring a box leaves it as it was.
            Primitive::Box3d(b) => Form::Cuboid(Cuboid {
                center: at,
                rot,
                half: b.half_size * s,
            }),
            _ => Form::Other,
        }
    }
}

impl Form {
    /// Whether its core, `collider`'s, can be curved: a game's own shape, or a ball or a capsule
    /// under a scale that isn't the same along every axis, which have no form and no radius.
    /// The other shapes' cores are polytopes, whose contacts the ray cast finds exactly.
    pub(super) fn can_curve<S: Shape, T: Transformation3d>(
        &self,
        collider: &Collider<'_, S, T>,
    ) -> bool {
        use Primitive::{Box3d, Point, Poly3d, Segment};
        let polytope = matches!(collider.shape.primitive(), Point | Box3d(_) | Segment(_) | Poly3d(_));
        let curved = matches!(self, Form::Other) && !polytope;
        // A cast leaves its steps at a curve out of a pair's code by this.
        debug_assert!(
            !curved || can_curve::<S, T>(),
            "a core is curved, which its shape's and its transformation's types say can't be"
        );
        curved
    }

    /// Where its core is measured from in a cast through support functions, as `b`: a point's
    /// or a ball's center, a box's or a capsule's, or where `collider` puts its origin, as for a
    /// segment.
    pub(super) fn origin<S: Shape, T: Transformation3d>(
        &self,
        collider: &Collider<'_, S, T>,
    ) -> Vec3 {
        match self {
            Form::Point(p) | Form::Ball(p, _) => *p,
            Form::Cuboid(cuboid) | Form::Rounded(cuboid, _) => cuboid.center,
            Form::Segment(segment) => segment.origin,
            Form::Other => collider.transformation.apply_to_origin(),
        }
    }

    /// The support function of its core, with its [`origin`](Self::origin) at `place`: a ball is
    /// its center, and a capsule its segment, rounded by its radius, and any other shape is its own
    /// core.
    ///
    /// Each shape is measured from its own center first, so that it is as precise far from the
    /// world's origin as near it, and one without a form as [`own_support`] has it. `place` is a
    /// number, and not a closure of each caller's own around this one, so that a build has one copy
    /// for each pair of what takes it, whether `a` is where it is, or moved.
    pub(super) fn core<'s, S: Shape, T: Transformation3d>(
        &'s self,
        collider: &'s Collider<'_, S, T>,
        place: Vec3,
    ) -> impl Fn(Vec3) -> Vec3 + Copy + 's {
        // Along the box's edges, worked out once rather than on every call.
        let axes = match self {
            Form::Cuboid(cuboid) | Form::Rounded(cuboid, _) => {
                [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| turned(cuboid.rot, axis))
            }
            _ => [Vec3::ZERO; 3],
        };
        // Of a shape without a form, and used only for such a shape.
        let other = own_support(collider);
        move |dir: Vec3| match self {
            Form::Point(_) | Form::Ball(..) => place,
            Form::Cuboid(cuboid) | Form::Rounded(cuboid, _) => {
                let [x, y, z] = axes;
                let half = cuboid.half;
                place
                    + x * half.x.copysign(dir.dot(x))
                    + y * half.y.copysign(dir.dot(y))
                    + z * half.z.copysign(dir.dot(z))
            }
            Form::Segment(segment) => {
                let [a, b] = segment.ends;
                place + if (b - a).dot(dir) > 0.0 { b } else { a }
            }
            Form::Other => place + other(dir),
        }
    }
}

impl Cuboid {
    /// The box of no width at `center`, along `e`, in `rot`'s frame: a segment of that length,
    /// as a capsule rounds it. Along an axis of `rot`'s frame, as an upright capsule's segment
    /// is, it is turned as `rot` is, so that it is turned as the boxes in that frame are, and
    /// otherwise as `e` points.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn along(center: Vec3, e: Vec3, rot: Quat) -> Self {
        if e.cmpeq(Vec3::ZERO).bitmask().count_ones() >= 2 {
            return Self {
                center,
                rot,
                half: 0.5 * e.abs(),
            };
        }
        let e = turned(rot, e);
        let length = e.length();
        // Either way along the segment gives the same box, so the way with `d.x` at least 0, and
        // X turned onto it by `(X × d, 1 + X · d)`, normalized: twice the half turn's cosine, at
        // least 1, which keeps it accurate however small the turn. glam's `from_rotation_arc`
        // takes a turn within 7e-4 rad of none as none. Normalized as a `Vec3`, whose length is summed
        // in the same order on every processor, where a `Quat`'s isn't.
        let d = e / length;
        let d = if d.x < 0.0 { -d } else { d };
        let turn = Vec3::new(-d.z, d.y, 1.0 + d.x).normalize();
        let rot = Quat::from_xyzw(0.0, turn.x, turn.y, turn.z);
        Self {
            center,
            rot,
            half: Vec3::new(0.5 * length, 0.0, 0.0),
        }
    }

    /// The box moved by `shift`.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn shifted(&self, shift: Vec3) -> Self {
        Self {
            center: self.center + shift,
            ..*self
        }
    }

    /// The box widened by `by` along each of its own axes, at each end: a box with both half
    /// sizes.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn widened(&self, by: Vec3) -> Self {
        Self {
            half: self.half + by,
            ..*self
        }
    }

    /// Where box `a`, turned as this one is and moved by `shift`, touches it: in its frame, the
    /// middle of where they overlap, on its face, as they touch.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn touching(&self, a: &Cuboid, shift: Vec3) -> Vec3 {
        let center = self.local(a.center + shift);
        let lo = (center - a.half).max(-self.half);
        let hi = (center + a.half).min(self.half);
        self.center + self.in_world(0.5 * (lo + hi))
    }

    /// Whether it is turned the same way as `other`.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn turned_as(&self, other: &Cuboid) -> bool {
        same_rotation(self.rot, other.rot)
    }

    /// Whether it doesn't turn.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn upright(&self) -> bool {
        same_rotation(self.rot, Quat::IDENTITY)
    }

    /// The point `p` in the box's frame: from its center, turned with it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn local(&self, p: Vec3) -> Vec3 {
        let p = p - self.center;
        if self.upright() {
            p
        } else {
            turned(self.rot.inverse(), p)
        }
    }

    /// A vector `v` in the box's frame, turned back into the world.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn in_world(&self, v: Vec3) -> Vec3 {
        if self.upright() { v } else { turned(self.rot, v) }
    }

    /// A vector `v` in the world, turned into the box's frame.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn turned_in(&self, v: Vec3) -> Vec3 {
        if self.upright() {
            v
        } else {
            turned(self.rot.inverse(), v)
        }
    }

    /// A touch whose normal is in the box's frame, with the normal turned back into the world.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn touch_in_world(&self, touch: Touch) -> Touch {
        Touch {
            normal: self.in_world(touch.normal),
            ..touch
        }
    }

    /// The point `p` and the velocity `vel` in the box's frame: from its center, turned with
    /// it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn in_frame(&self, p: Vec3, vel: Vec3) -> (Vec3, Vec3) {
        let p = p - self.center;
        if self.upright() {
            return (p, vel);
        }
        // Turning a velocity at rest could make one of its components count as moving.
        let vel = if is_at_rest(vel) { Vec3::ZERO } else { vel };
        let inverse = self.rot.inverse();
        (turned(inverse, p), turned(inverse, vel))
    }
}

/// Whether `a` and `b` are the same rotation, component by component. `Quat`'s own `==` is a
/// SIMD comparison that LLVM doesn't fold even where it knows both, as for boxes at `Vec3`
/// positions, so the code for boxes turned different ways would stay.
#[cfg_attr(not(debug_assertions), inline(always))]
fn same_rotation(a: Quat, b: Quat) -> bool {
    a.to_array() == b.to_array()
}

/// When a point at `a` coincides with one at `b` while it moves at `vel`, over all of time: the
/// moment it passes through, `None` if it misses by more than rounding, or forever if it is at
/// rest on the other point.
#[inline]
pub(super) fn point_point(a: Vec3, b: Vec3, vel: Vec3) -> Option<(f32, f32)> {
    let p = a - b;
    if is_at_rest(vel) {
        return (p == Vec3::ZERO).then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    let (dir, speed) = direction_and_speed(vel);
    let along = p.dot(dir);
    let miss = p - dir * along;
    // Positions are only good to a unit in their last place, so a path straight through can
    // seem to miss by a few of them.
    (miss.length() <= 4.0 * f32::EPSILON * (a.length() + b.length())).then(|| {
        let t = -along / speed;
        (t, t)
    })
}

/// How a point at `a`, moving at `vel`, first touches one at `b` from now on: as it passes
/// through it, head on, or now if it is at rest on it.
#[inline]
fn point_point_touch(a: Vec3, b: Vec3, vel: Vec3) -> Option<Touch> {
    let (entry, exit) = point_point(a, b, vel)?;
    if exit < 0.0 {
        return None;
    }
    Some(if entry > 0.0 {
        Touch {
            time: entry,
            normal: against(vel),
        }
    } else {
        Touch::NOW
    })
}

/// How a point at `p`, relative to the center of a ball of `radius`, first touches it from now
/// on, while it moves at `vel`.
///
/// It is in the ball while `|p + vel t|² <= radius²`, and the smaller root of that quadratic
/// is when it enters.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_touch(p: Vec3, radius: f32, vel: Vec3) -> Option<Touch> {
    let c = p.length_squared() - radius * radius;
    if c <= 0.0 {
        return Some(Touch::NOW);
    }
    let (time, _) = point_ball_times(p, c, radius, vel)?;
    // Where it enters, out from the center.
    let normal = match length_and_direction(p + vel * time) {
        Some((_, normal)) => normal,
        None => against(vel),
    };
    Some(Touch { time, normal })
}

/// When a point at `p`, relative to the center of a ball of `radius`, first touches it from now
/// on, while it moves at `vel`, as [`point_ball_touch`] finds it, and when it last does.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_entry_and_exit(p: Vec3, radius: f32, vel: Vec3) -> Option<(f32, f32)> {
    point_ball_times(p, p.length_squared() - radius * radius, radius, vel)
}

/// When a point at `p`, relative to the center of a ball of `radius`, is in it from now on,
/// while it moves at `vel` (touching counts): from when it first touches it, 0 if it is in it
/// already, to when it last does, or `None` if never. At rest, a point in the ball is in it
/// forever. `c` is the square of its distance from the center less the radius's.
///
/// The times are the roots of the quadratic of [`point_ball_touch`]. Where only the entry is
/// wanted, the compiler leaves the exit out.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_times(p: Vec3, c: f32, radius: f32, vel: Vec3) -> Option<(f32, f32)> {
    let speed_squared = vel.length_squared();
    if !speed_squared.is_normal() {
        return point_ball_times_scaled(p, c, radius, vel);
    }
    chord_times(p, c, radius, vel, speed_squared)
}

/// [`point_ball_times`] at a speed whose square isn't a normal number: too slow or too fast,
/// so in units of its largest component, or at rest.
///
/// It is inlined, as in 2D, though it is hardly ever taken. A `Vec3` goes to a function out
/// of line through memory, so the caller keeps a copy of `vel` there, which LLVM reads back
/// for the hot path too, with loads that span two of the stores that wrote it: each waits for
/// the stores, and point–ball `toi` took 17.5 ns instead of 5.3.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_times_scaled(p: Vec3, c: f32, radius: f32, vel: Vec3) -> Option<(f32, f32)> {
    if is_at_rest(vel) {
        return (c <= 0.0).then_some((0.0, f32::INFINITY));
    }
    let largest = vel.abs().max_element();
    let vel = vel / largest;
    let (entry, exit) = chord_times(p, c, radius, vel, vel.length_squared())?;
    Some((entry / largest, exit / largest))
}

/// [`point_ball_times`], with `speed_squared` the square of the speed, a normal number.
///
/// It branches once, on whether a path from outside misses the ball, as most do, and answers
/// then, as a game's own formula does: the square root and the divisions are only for a path
/// that goes through it. Whether that path is ahead is a toss-up, and whether the point is in
/// the ball already can be, as for two balls, so the rest is picked by selects. With a branch
/// on each, which LLVM tested before whether the path misses, point–ball `toi_and_exit` took
/// 12.0 ns instead of 5.5, and 2D ball–ball's, where the balls overlap in two pairs in five,
/// 15.2 instead of 7.9.
#[cfg_attr(not(debug_assertions), inline(always))]
fn chord_times(p: Vec3, c: f32, radius: f32, vel: Vec3, speed_squared: f32) -> Option<(f32, f32)> {
    // The square of the half chord, times `speed_squared`. The distance by which the path
    // misses the center is from the cross product, which stays precise however far away the
    // point starts.
    let miss = p.cross(vel);
    let half_chord_squared = speed_squared * (radius * radius) - miss.length_squared();
    // From outside (`0 < c`), a path that misses the ball (`half_chord_squared < 0`, or NaN)
    // never touches it: when the lesser of `c` and `-half_chord_squared` is positive, a test
    // with no fixup for NaN, which `f32::min` has.
    let lesser = if -half_chord_squared < c {
        -half_chord_squared
    } else {
        c
    };
    if lesser > 0.0 {
        return None;
    }
    let along = p.dot(vel);
    // The larger root is `far / speed_squared`, and as the roots multiply to
    // `c / speed_squared`, the smaller one is `c / far`, a form that doesn't cancel. From
    // inside, the half chord is negative only by rounding, as the point leaves at once, and its
    // NaN gives that.
    let far = half_chord_squared.sqrt() - along;
    let exit = later(0.0, far / speed_squared);
    // `c / far` from outside, and 0 from inside, where `far` can be 0 or less by rounding. It is no
    // later than the exit: on a path that grazes the ball from a rounding away, `c` is that rounding
    // and `far` next to nothing, and one over the other came long after the two had parted. As the
    // two times multiply to `c / speed_squared`, the sooner is at most how long a tangent from `p`
    // takes, and the two are then at most twice as far apart as now.
    let entry = sooner(exit, c.max(0.0) / far);
    // From outside, moving away from the center, or across, it never gets nearer. `c <= 0.0` is
    // the caller's own test, if it has one, so that the compiler knows its answer.
    let ahead = (c <= 0.0) | (along < 0.0);
    select_unpredictable(
        ahead,
        Some((entry, exit)),
        None,
    )
}

/// When a point at `p`, moving at `vel`, first touches the box at the origin with half size
/// `half`, from now on (touching counts): the time, 0 if it is in the box already, and the
/// normal out of the face it enters through then. `None` if never.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn point_aabb_entry(p: Vec3, half: Vec3, vel: Vec3) -> Option<(f32, Vec3)> {
    let (near, far) = slab_times(p, half, vel);
    let entry = later(later(later(0.0, near.x), near.y), near.z);
    let exit = sooner(sooner(sooner(f32::MAX, far.x), far.y), far.z);
    if entry > exit {
        return None;
    }
    // Out of the face it enters through, against its velocity: the one whose time the entry
    // is, if it isn't 0.
    let out = -Vec3::ONE.copysign(vel);
    let normal = if entry == near.x {
        Vec3::new(out.x, 0.0, 0.0)
    } else if entry == near.y {
        Vec3::new(0.0, out.y, 0.0)
    } else {
        Vec3::new(0.0, 0.0, out.z)
    };
    Some((entry, normal))
}

/// When a point at `p`, moving at `vel`, first touches the box at the origin with half size
/// `half`, from now on, as [`point_aabb_entry`] finds it, and when it last does: `f32::MAX` if
/// it never leaves, as at rest, which [`unbounded`] makes ∞. `None` if never.
///
/// The exit is the soonest time to a farther face, as `point_aabb_entry` has it, but found as
/// minus the latest of their negations: LLVM puts the two chains side by side in vectors, and
/// with `sooner` beside `later`, it picked lane by lane, and point–box `toi_and_exit` took
/// 6.6 ns instead of 3.4. The negations are worked out as such: negated after, LLVM made the
/// first `later` a compare and a pick, and it took 3.9. With `toi`'s own exit found so, `toi`
/// took 0.4 ns more.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_aabb_entry_and_exit(p: Vec3, half: Vec3, vel: Vec3) -> Option<(f32, f32)> {
    let (near, _) = slab_times(p, half, vel);
    // Minus the times to the farther faces: `p - side` is exactly `-(side - p)`.
    let back = (p - half.copysign(vel)) * vel.recip();
    let entry = later(later(later(0.0, near.x), near.y), near.z);
    let exit = -later(later(later(-f32::MAX, back.x), back.y), back.z);
    if entry > exit {
        return None;
    }
    Some((entry, exit))
}

/// An exit of `f32::MAX`, where no face bounds it, as ∞: it never leaves.
///
/// Only for the answer. Worked out before a test of where the exit is, the test waited for it,
/// and 2D ball–box `toi_and_exit` took 0.5 ns more.
#[cfg_attr(not(debug_assertions), inline(always))]
fn unbounded(exit: f32) -> f32 {
    if exit < f32::MAX { exit } else { f32::INFINITY }
}

/// When a point at `p`, moving at `vel`, reaches the two faces of each axis of the box at the
/// origin with half size `half`: the nearer face, and the farther. It is between them all from
/// the latest of the first, and of 0, to the soonest of the second, and of `f32::MAX`, where no
/// face bounds it.
///
/// It is the slab test, read from now on: the point is in the box while it is between the
/// two faces of each axis, and it reaches first the face it moves towards. Along an axis it
/// doesn't move along, the reciprocal of its velocity is infinite, and so is the time to each
/// face, but where it starts on a face, 0 × ∞ is NaN, which is skipped: it touches that face
/// all along. Which face is which goes by the velocity's sign, zeros too, with no branch:
/// random signs would mispredict one. It is the sign of the velocity itself, which is its
/// reciprocal's, so that the faces don't wait for the division.
///
/// [`later`] and [`sooner`] skip the NaN in one instruction each. `f32::max` and `f32::min`
/// skip it too, but where either side can be NaN, each takes five on x86. Taken per axis
/// first, as 2D's are, LLVM turned them into branches.
///
/// Each caller takes those from now on, and skips the NaN. At rest outside the box, every time
/// is infinite: `f32::MAX` keeps the entry from fitting before the exit.
#[cfg_attr(not(debug_assertions), inline(always))]
fn slab_times(p: Vec3, half: Vec3, vel: Vec3) -> (Vec3, Vec3) {
    let inv = vel.recip();
    let side = half.copysign(vel);
    ((-side - p) * inv, (side - p) * inv)
}

/// The later of the times `t` and `then`, which isn't NaN: `then` if `t` is.
#[cfg_attr(not(debug_assertions), inline(always))]
fn later(then: f32, t: f32) -> f32 {
    if t > then { t } else { then }
}

/// The sooner of the times `t` and `then`, which isn't NaN: `then` if `t` is.
#[cfg_attr(not(debug_assertions), inline(always))]
fn sooner(then: f32, t: f32) -> f32 {
    if t < then { t } else { then }
}

/// How a point at `p`, moving at `vel`, first touches a box turned as `cuboid` is, at its
/// center, with half size `half`, from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_touch(p: Vec3, half: Vec3, cuboid: &Cuboid, vel: Vec3) -> Option<Touch> {
    let (p, vel) = cuboid.in_frame(p, vel);
    let (time, normal) = point_aabb_entry(p, half, vel)?;
    Some(Touch {
        time,
        normal: cuboid.in_world(normal),
    })
}

/// When a point at `p`, moving at `vel`, first touches a box turned as `cuboid` is, at its
/// center, with half size `half`, from now on, as [`aligned_touch`] finds it, and when it last
/// does.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_entry_and_exit(p: Vec3, half: Vec3, cuboid: &Cuboid, vel: Vec3) -> Option<(f32, f32)> {
    let (p, vel) = cuboid.in_frame(p, vel);
    let (entry, exit) = point_aabb_entry_and_exit(p, half, vel)?;
    Some((entry, unbounded(exit)))
}

/// How a ball at `center`, moving at `vel`, first touches `cuboid` from now on.
///
/// Its center then enters the box rounded by `radius`: the box widened by `radius` along every
/// axis, but for the edges and corners, which are rounded. It enters the widened box first. If
/// that is in front of a face, outside the box along one axis at most, it is in the rounded box
/// there. Otherwise it is outside the box along two axes or all three, by an edge or a corner,
/// and [`rounded_edges_touch`] has it.
///
/// In front of a face, the normal is that of the face it enters by, and else out from the box's
/// nearest point to where the center is then, on the edge or corner that it touches. A point, as a
/// ball of no radius, is on the face then, and a rounding of where that is puts it in front of the
/// face or behind it: out from there, the normal was the wrong way round for a seventh of the points
/// that moved onto a pane, which went through it.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn ball_cuboid_touch(
    center: Vec3,
    radius: f32,
    cuboid: &Cuboid,
    vel: Vec3,
) -> Option<Touch> {
    let half = cuboid.half;
    let (p, vel) = cuboid.in_frame(center, vel);
    // As `collides` has it, so that casts at rest agree with it.
    if in_rounded_aabb(p, half, radius) {
        return Some(Touch::NOW);
    }
    let (time, face) = point_aabb_entry(p, half + radius, vel)?;
    let q = p + vel * time;
    let time = if beside_edge(q, half) {
        rounded_edges_touch(p, half, radius, vel, q)?
    } else if time > 0.0 {
        return Some(cuboid.touch_in_world(Touch { time, normal: face }));
    } else if is_at_rest(vel) {
        // In front of a face, it is in the widened box at time 0 only by rounding: at rest,
        // apart, as `collides` finds it.
        return None;
    } else {
        // Moving, it has entered along every axis at 0, which says nothing of the face.
        time
    };
    let normal = unit(outside_aabb(p + vel * time, half)).unwrap_or(face);
    Some(cuboid.touch_in_world(Touch { time, normal }))
}

/// How a ball at `center`, moving at `vel`, first touches `cuboid` from now on, as
/// [`ball_cuboid_touch`] finds it, but where its center enters the box widened by `radius` beside
/// an edge or a corner: then [`Found::BesideEdge`], of when it enters it, as it touches the
/// rounded box no sooner, and [`rounded_edges_touch`] would find when it does.
///
/// Only `move_and_slide` and `move_and_collide` take it, to find what of that only where nothing
/// else they hit comes sooner. A ball on a floor of tiles comes beside the edges of each tile its
/// path down onto the floor meets ahead, as a cast looks ahead as far as it takes, but it hits the
/// tile under it first.
///
/// The normal is the face's, as `ball_cuboid_touch` has it. `OF_CAPSULE`, for the ball that a
/// capsule's pair is, it is the shortest way out to the ball's center, which is the same, but where
/// the radius is 0: by the face's, LLVM made ten of the branches of the move's loop selects, and a
/// capsule's move on 16 tiles took 1.4 times as long. By the face's, a box's takes 0.83 of the time
/// it did, and a ball's 0.93.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn ball_cuboid_touch_by_faces<const OF_CAPSULE: bool>(
    center: Vec3,
    radius: f32,
    cuboid: &Cuboid,
    vel: Vec3,
) -> Option<Found> {
    let half = cuboid.half;
    let (p, vel) = cuboid.in_frame(center, vel);
    if in_rounded_aabb(p, half, radius) {
        return Some(Found::Touch(Touch::NOW));
    }
    let (time, face) = point_aabb_entry(p, half + radius, vel)?;
    if beside_edge(p + vel * time, half) {
        return Some(Found::BesideEdge(time));
    }
    if time == 0.0 && is_at_rest(vel) {
        return None;
    }
    let by_way_out = if const { OF_CAPSULE } {
        radius > 0.0
    } else {
        time == 0.0
    };
    let normal = if by_way_out {
        unit(outside_aabb(p + vel * time, half)).unwrap_or(face)
    } else {
        face
    };
    Some(Found::Touch(cuboid.touch_in_world(Touch { time, normal })))
}

/// How a formula of [`touch_by_faces`] finds how `a` first touches `b` from now on: the touch,
/// or for a ball's path that enters a box widened by its radius beside an edge or a corner, when
/// it does, before which it can't touch the box.
#[derive(Clone, Copy)]
pub(super) enum Found {
    Touch(Touch),
    BesideEdge(f32),
}

impl Found {
    /// How `b`, moving at `-vel`, first touches `a`, as [`Touch::swapped`] has it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn swapped(self) -> Self {
        match self {
            Self::Touch(touch) => Self::Touch(touch.swapped()),
            beside => beside,
        }
    }
}

/// How `a`, moving at `vel`, first touches `b` from now on, by the pair's exact formula, as
/// [`touch`] has it, but for a ball's path beside a box's edge or corner, as
/// [`ball_cuboid_touch_by_faces`] has it: `None` if the pair has no formula, and `Some(None)` if
/// they never touch from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn touch_by_faces(a: &Form, b: &Form, vel: Vec3) -> Option<Option<Found>> {
    use Form::{Ball, Cuboid};
    match (a, b) {
        (Ball(p, r), Cuboid(cuboid)) => {
            Some(ball_cuboid_touch_by_faces::<false>(*p, *r, cuboid, vel))
        }
        (Cuboid(cuboid), Ball(p, r)) => {
            Some(ball_cuboid_touch_by_faces::<false>(*p, *r, cuboid, -vel).map(Found::swapped))
        }
        _ => touch(a, b, vel).map(|touch| touch.map(Found::Touch)),
    }
}

/// When a ball at `center`, moving at `vel`, first touches `cuboid` from now on, as
/// [`ball_cuboid_touch`] finds it, and when it last does.
///
/// Its center leaves the rounded box as it enters it, the other way round: where it leaves the
/// box widened by `radius`, unless it is then beside an edge or a corner, where
/// [`rounded_edges_exit`] has it.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn ball_cuboid_entry_and_exit(
    center: Vec3,
    radius: f32,
    cuboid: &Cuboid,
    vel: Vec3,
) -> Option<(f32, f32)> {
    let half = cuboid.half;
    let (p, vel) = cuboid.in_frame(center, vel);
    // As `collides` has it, so that casts at rest agree with it.
    let inside = in_rounded_aabb(p, half, radius);
    let Some((entry, exit)) = point_aabb_entry_and_exit(p, half + radius, vel) else {
        // In the rounded box only by rounding, on its face: leaving at once, unless at rest.
        let exit = if is_at_rest(vel) { f32::INFINITY } else { 0.0 };
        return inside.then_some((0.0, exit));
    };
    let entry = if inside {
        0.0
    } else {
        let q = p + vel * entry;
        if beside_edge(q, half) {
            rounded_edges_touch(p, half, radius, vel, q)?
        } else if entry == 0.0 && is_at_rest(vel) {
            // In front of a face, it is in the widened box at time 0 only by rounding: at
            // rest, apart, as `collides` finds it.
            return None;
        } else {
            entry
        }
    };
    let q = p + vel * exit;
    // Unless it never leaves, as at rest.
    let exit = if exit < f32::MAX && beside_edge(q, half) {
        // Its path goes through the rounded box there, as it enters it. Rounding can make it
        // miss a graze, which enters and exits at once.
        rounded_edges_exit(p, half, radius, vel, q).unwrap_or(entry)
    } else {
        unbounded(exit)
    };
    Some((entry, later(entry, exit)))
}

/// Whether `q` is outside the box at the origin with half size `half` along two axes or all
/// three: beside an edge, or a corner.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn beside_edge(q: Vec3, half: Vec3) -> bool {
    let outside = q.abs().cmpgt(half).bitmask();
    outside & outside.wrapping_sub(1) != 0
}

/// When a point at `p`, moving at `vel`, first touches the box at the origin with half size
/// `half` rounded by `radius`, from now on, if it enters the widened box at `q`, outside the
/// box along two axes or all three: `None` if never.
///
/// It then touches the rounded box first on the capsule of radius `radius` around an edge
/// along which `q` is beside the box: the one edge whose ends `q` is between, or by a corner,
/// one of the three edges that meet there. As the rounded box is convex, the plane that touches
/// it where the point first does has the path up to then, `q` too, on its outer side. For a
/// point as near an edge or a corner as `q` is, that plane touches the rounded box on one of
/// those capsules, or it is the plane of a face that the path runs along, and the path meets
/// that face where it meets those capsules.
///
/// Inlined, as the formula has it, as is [`rounded_edges_exit`]. A path against an upright
/// capsule, a box of no width but along its axis, came beside its edges on every hit: with a
/// capsule's casts inlined and these calls, two upright capsules' `toi` took 46.5 ns at `Vec3`,
/// where it took 36.5 out of line, and 33.7 inlined. A capsule's box takes
/// [`ball_capsule_touch`] since, which has no need of them. A ball's casts against a box, whose
/// path comes beside an edge in one pair in five, take 0.94 to 0.99 times as long inlined, and
/// through a `Shape3d` 0.97 to 1.03.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn rounded_edges_touch(p: Vec3, half: Vec3, radius: f32, vel: Vec3, q: Vec3) -> Option<f32> {
    let outside = q.abs().cmpgt(half);
    let corner = half.copysign(q);
    let mut first: Option<f32> = None;
    for along in 0..3 {
        if outside.test((along + 1) % 3) && outside.test((along + 2) % 3) {
            let mut middle = corner;
            middle[along] = 0.0;
            if let Some(time) = capsule_touch(p - middle, along, half[along], radius, vel) {
                first = Some(first.map_or(time, |first| first.min(time)));
            }
        }
    }
    first
}

/// When a point at `p`, moving at `vel`, last touches the box at the origin with half size
/// `half` rounded by `radius`, if it leaves the widened box at `q`, outside the box along two
/// axes or all three: [`rounded_edges_touch`], the other way round. `None` if it touches none
/// of those capsules from now on, which happens only by rounding.
///
/// Both are loops: with an iterator of the edges for both, LLVM made ball–box `toi` take
/// 12.8 ns instead of 9.8.
#[cfg_attr(not(debug_assertions), inline(always))]
fn rounded_edges_exit(p: Vec3, half: Vec3, radius: f32, vel: Vec3, q: Vec3) -> Option<f32> {
    let outside = q.abs().cmpgt(half);
    let corner = half.copysign(q);
    let mut last: Option<f32> = None;
    for along in 0..3 {
        if outside.test((along + 1) % 3) && outside.test((along + 2) % 3) {
            let mut middle = corner;
            middle[along] = 0.0;
            if let Some(time) = capsule_exit(p - middle, along, half[along], radius, vel) {
                last = Some(last.map_or(time, |last| last.max(time)));
            }
        }
    }
    last
}

/// When a point at `p`, moving at `vel`, first touches a capsule of `radius` at the origin from
/// now on, whose segment runs `half_length` either way along the axis `along`.
///
/// The capsule is in the infinite cylinder around its axis, so the point enters it only once
/// it is in that cylinder. If it is then past an end of the segment, it can only enter the
/// capsule through the ball at that end.
#[cfg_attr(not(debug_assertions), inline(always))]
fn capsule_touch(p: Vec3, along: usize, half_length: f32, radius: f32, vel: Vec3) -> Option<f32> {
    let (mut across, mut vel_across) = (p, vel);
    across[along] = 0.0;
    vel_across[along] = 0.0;
    let c = across.length_squared() - radius * radius;
    let time = if c <= 0.0 {
        0.0
    } else {
        point_ball_times(across, c, radius, vel_across)?.0
    };
    let at = p[along] + vel[along] * time;
    if at.abs() <= half_length {
        return Some(time);
    }
    let mut end = Vec3::ZERO;
    end[along] = half_length.copysign(at);
    point_ball_touch(p - end, radius, vel).map(|touch| touch.time)
}

/// When a point at `p`, moving at `vel`, last touches a capsule of `radius` at the origin, whose
/// segment runs `half_length` either way along the axis `along`, if it touches it from now on:
/// [`capsule_touch`], the other way round. Not at rest.
///
/// It leaves the capsule no later than the infinite cylinder around its axis. If it is then
/// past an end of the segment, it leaves the capsule through the ball at that end.
#[cfg_attr(not(debug_assertions), inline(always))]
fn capsule_exit(p: Vec3, along: usize, half_length: f32, radius: f32, vel: Vec3) -> Option<f32> {
    let (mut across, mut vel_across) = (p, vel);
    across[along] = 0.0;
    vel_across[along] = 0.0;
    // ∞ if it moves along the axis, and so past an end then.
    let (_, time) = point_ball_entry_and_exit(across, radius, vel_across)?;
    let at = p[along] + vel[along] * time;
    if at.abs() <= half_length {
        return Some(time);
    }
    let mut end = Vec3::ZERO;
    end[along] = half_length.copysign(at);
    point_ball_entry_and_exit(p - end, radius, vel).map(|(_, exit)| exit)
}

/// How a ball at `center`, moving at `vel`, first touches `cuboid` from now on, as
/// [`ball_cuboid_touch`] finds it, where the box has no width but along one of its axes at most,
/// as a capsule's, two upright capsules' or a segment's: rounded by `radius`, it is a capsule, and
/// [`point_capsule_touch`] finds when the center enters it.
///
/// A path into such a box widened by `radius` is beside its edges, as it is outside the box
/// across the axis, and [`ball_cuboid_touch`] took the capsules around them, three of them where
/// the path enters past an end: a ball's `toi` against an upright capsule took 36.6 ns at `Vec3`,
/// to the formula's 24.5, and takes 26.5.
///
/// It takes the slab test of the widened box first, as `ball_cuboid_touch` does, only to leave
/// out the paths that miss it, as most of a ball's against a segment do: such a path can still
/// meet the infinite cylinder around the segment, past an end, and then goes on to the ball
/// there, with a square root each. Without the test, a ball's `toi` against a segment along an
/// axis took 24.2 ns at `Vec3`, where it took 20.0 by `ball_cuboid_touch`, and it takes 15.8, to
/// the formula's 18.0. A ball's against a capsule takes as long either way.
///
/// The normal is out from the segment's nearest point to where the center is then, or against
/// `vel` where they are one point, as for a point against a ball.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn ball_capsule_touch(
    center: Vec3,
    radius: f32,
    cuboid: &Cuboid,
    vel: Vec3,
) -> Option<Touch> {
    let half = cuboid.half;
    let (p, vel) = cuboid.in_frame(center, vel);
    // As `collides` has it, so that casts at rest agree with it.
    if in_rounded_aabb(p, half, radius) {
        return Some(Touch::NOW);
    }
    point_aabb_entry(p, half + radius, vel)?;
    let time = point_capsule_touch(p, half, radius, vel)?;
    let normal = unit(outside_aabb(p + vel * time, half)).unwrap_or_else(|| against(vel));
    Some(cuboid.touch_in_world(Touch { time, normal }))
}

/// When a ball at `center`, moving at `vel`, first touches `cuboid` from now on, as
/// [`ball_capsule_touch`] finds it, where the box has no width but along one of its axes at most,
/// and when it last does: when its center leaves the capsule, by [`point_capsule_exit`], as
/// [`ball_cuboid_entry_and_exit`] would find it. Its entry takes the slab test first, as
/// `ball_capsule_touch` does: without it, a ball's `toi_and_exit` against a segment along an
/// axis took 28.0 ns at `Vec3`, to `ball_cuboid_entry_and_exit`'s 27.2, and it takes 20.0.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn ball_capsule_entry_and_exit(
    center: Vec3,
    radius: f32,
    cuboid: &Cuboid,
    vel: Vec3,
) -> Option<(f32, f32)> {
    let half = cuboid.half;
    let (p, vel) = cuboid.in_frame(center, vel);
    // As `collides` has it, so that casts at rest agree with it.
    let inside = in_rounded_aabb(p, half, radius);
    if is_at_rest(vel) {
        return inside.then_some((0.0, f32::INFINITY));
    }
    let entry = if inside {
        0.0
    } else {
        point_aabb_entry(p, half + radius, vel)?;
        point_capsule_touch(p, half, radius, vel)?
    };
    // Rounding can make it miss a graze, which enters and exits at once.
    let exit = point_capsule_exit(p, half, radius, vel).unwrap_or(entry);
    Some((entry, later(entry, exit)))
}

/// When a point at `p`, moving at `vel`, first touches a capsule of `radius` at the origin from
/// now on, around the box of half size `half`, which has no width but along one of its axes at
/// most: [`capsule_touch`], along that axis.
///
/// Which axis it is, x, y or z, is known only as the box is, so each vector's part across it is
/// picked by a select, and the end it is past is the box's corner on its side: across, the
/// box's half size is 0. As an index, `p[along]` went through memory. A box of one point, a
/// segment's of one point against a ball, has no axis, and the capsule is a ball about it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_capsule_touch(p: Vec3, half: Vec3, radius: f32, vel: Vec3) -> Option<f32> {
    let along = half.cmpne(Vec3::ZERO);
    let across = Vec3::select(along, Vec3::ZERO, p);
    let vel_across = Vec3::select(along, Vec3::ZERO, vel);
    let c = across.length_squared() - radius * radius;
    let time = if c <= 0.0 {
        0.0
    } else {
        point_ball_times(across, c, radius, vel_across)?.0
    };
    let at = p + vel * time;
    if !(at.abs().cmpgt(half) & along).any() {
        return Some(time);
    }
    // By the ball's times, which work out no normal: by `point_ball_touch`, two capsules'
    // `toi` kept the call of `against` for one, which LLVM didn't leave out.
    point_ball_entry_and_exit(p - half.copysign(at), radius, vel).map(|(entry, _)| entry)
}

/// When a point at `p`, moving at `vel`, last touches a capsule of `radius` at the origin, around
/// the box of half size `half`, which has no width but along one of its axes at most, if it
/// touches it from now on: [`point_capsule_touch`], the other way round, as [`capsule_exit`] is
/// [`capsule_touch`]'s. Not at rest.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_capsule_exit(p: Vec3, half: Vec3, radius: f32, vel: Vec3) -> Option<f32> {
    let along = half.cmpne(Vec3::ZERO);
    let across = Vec3::select(along, Vec3::ZERO, p);
    let vel_across = Vec3::select(along, Vec3::ZERO, vel);
    // ∞ if it moves along the axis, and so past an end then. Across it, `at` is then NaN, as
    // `vel` is 0 there, which the test leaves out.
    let (_, time) = point_ball_entry_and_exit(across, radius, vel_across)?;
    let at = p + vel * time;
    if !(at.abs().cmpgt(half) & along).any() {
        return Some(time);
    }
    point_ball_entry_and_exit(p - half.copysign(at), radius, vel).map(|(_, exit)| exit)
}

#[cfg(test)]
mod tests {
    use super::Cores;
    use crate::prelude::*;

    /// A shape of the game's own, by its support function alone.
    struct Own;

    impl Shape for Own {
        fn support(&self, _: Vec3) -> Vec3 {
            Vec3::ZERO
        }
    }

    /// A transformation of the game's own, which keeps every default.
    struct At(Vec3);

    impl Transformation3d for At {
        fn apply_to_origin(&self) -> Vec3 {
            self.0
        }

        fn apply(&self, point: Vec3) -> Vec3 {
            point + self.0
        }

        fn support_direction(&self, dir: Vec3) -> Vec3 {
            dir
        }
    }

    /// Whether a pair's types say that a core can be curved: its cast holds the steps at a curve
    /// only then.
    const fn curves<S1: Shape, S2: Shape, T1: Transformation3d, T2: Transformation3d>() -> bool {
        <(S1, S2, T1, T2) as Cores>::CAN_CURVE
    }

    #[test]
    fn the_built_in_shapes_cannot_curve_under_the_built_in_transformations() {
        assert!(!curves::<Ball, Capsule, Vec3, Transform3d>());
        assert!(!curves::<Capsule, Ball, ScaleTranslate3d, Vec3>());
        assert!(!curves::<Shape3d, Shape3d, Transform3d, Transform3d>());
        assert!(!curves::<Poly3d, Segment, Transform3d, ScaleTranslate3d>());
    }

    #[test]
    fn a_shape_that_is_never_curved_cannot_curve_under_any_transformation() {
        assert!(!curves::<Point, Box3d, At, At>());
        assert!(!curves::<Segment, Poly3d, At, At>());
    }

    #[test]
    fn a_shape_of_the_games_own_can_curve_wherever_it_is() {
        assert!(curves::<Own, Point, Vec3, Vec3>());
        assert!(curves::<Point, Own, Vec3, Vec3>());
        assert!(curves::<Own, Own, Transform3d, ScaleTranslate3d>());
    }

    #[test]
    fn a_ball_or_a_capsule_can_curve_under_a_transformation_of_the_games_own() {
        assert!(curves::<Ball, Point, At, Vec3>());
        assert!(curves::<Point, Capsule, Vec3, At>());
        assert!(curves::<Shape3d, Point, At, Vec3>());
        assert!(!curves::<Point, Ball, At, Vec3>());
    }

    #[cfg(feature = "bevy")]
    #[test]
    fn a_ball_or_a_capsule_can_curve_under_bevys_transform() {
        use bevy::prelude::Transform;
        assert!(curves::<Ball, Point, Transform, Vec3>());
        assert!(curves::<Box3d, Shape3d, Vec3, Transform>());
        assert!(!curves::<Box3d, Poly3d, Transform, Transform>());
    }
}
