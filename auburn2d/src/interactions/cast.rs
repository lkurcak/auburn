//! The casts between any two colliders, whatever their shapes and transformations.
//!
//! Built-in shapes that their transformations keep as they are (see [`Shape::primitive`] and
//! [`Transformation2d::rotation_and_scale`]) have exact formulas: points, balls and boxes
//! against each other, polygons and segments against points, boxes, polygons and segments, a
//! point or a segment that moves against a segment by where it crosses it, as a game's own ray
//! does, with a point at rest on a segment only where `collides` finds it, and the pairs of a
//! [`RoundedPair`] by the formula of a ball against a box: a ball against a segment or a capsule,
//! and a capsule against a box, a segment or a capsule turned the same way. A box that doesn't
//! turn and a segment along x or along y, as a crate against a level's floors and walls, are two
//! boxes turned the same way, by [`Form::upright_boxes`]. Every other pair goes through
//! [`rounded_shape_cast`], on the support functions of the colliders' cores, a ball's its center,
//! rounded by its radius, and a capsule's its segment, rounded by its own: a ball or a capsule
//! against a polygon, a capsule against a shape turned another way, and any shape without a
//! primitive or under a transformation without a rotation and scale. Those but the last take
//! [`overlaps`]' answer at rest, so that a cast at rest finds them overlapping exactly when
//! `collides` does.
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
//! nearby, boxes, polygons and segments by [`hit_from_far`], and any pair that goes through the
//! support functions by [`touch_from_nearby`]: the time is good to a rounding of how far `a` came,
//! which is more than the sides that face each other are found by. The formulas of a ball against a
//! box, and so a [`RoundedPair`]'s, don't, as asking would cost the hot path a branch: at a corner,
//! their normal is off by that rounding over the radius.
//!
//! None of the formulas has a tolerance to tune for the shapes' size. Boxes turned the same
//! way, as boxes that don't rotate are, take the fewest steps.
//!
//! The formulas are `#[inline]`: without it they aren't inlined into the crate that casts.
//! `toi` and `toi_and_exit` themselves, the formulas of the casts for the basic pairs, the
//! matches on the pair's forms and the forms themselves are `#[inline(always)]`, as LLVM keeps
//! some of them as calls otherwise, in a caller as large as `cast`. A call hides which pair it
//! is, so every other pair's code stays too, and the cheapest casts take three times as long.
//! So are the basic pairs' rare paths: as a call, even one that isn't made, ball–ball `toi`
//! took 10.1 ns instead of 7.8. What only polygons need is kept out of line. Two boxes turned
//! different ways have a test of their own, in [`turned_boxes`], inlined, which each cast takes
//! first, only for shapes and transformations that [can be](turned_boxes::can_be) such boxes.
//! A pair with a capsule each cast takes after the basic pairs, by [`with_capsule`], if [the
//! shapes' types can be one](can_have_capsule): a [`RoundedPair`] by the formula of a ball
//! against a box, with its contact point, inlined, as a ball's against a box are, and any other
//! pair with a capsule out of line, by a copy of the cast that takes the colliders, as
//! [`toi_by_cores`]. A box
//! and a segment are taken first too, if [they can be](can_be_box_and_segment), as two boxes by
//! [`Form::upright_boxes`], and any other box and segment out of line: see
//! [`are_box_and_segment`]. Two points, balls or boxes that a [`Shape2d`](crate::shape::Shape2d)
//! or a game's enum of shapes hands out, by [`Shape::primitive`], each cast hands to itself
//! first, with colliders of their own types, by [`by_types!`], and any other pair of such shapes
//! to a copy of itself out of line, as [`toi_others`], but a box and a segment along x or along
//! y: see [`by_type`].
//!
//! Inlining is forced only where `debug_assertions` is off, as in release builds and the
//! benchmarks'. In an unoptimized build nothing folds away the arms a pair never takes, so each
//! use of a query carried all of them, and the randomized suite took 27 GB to compile.

use crate::Rotation2d;
use crate::Vec2;
use crate::algorithm::toi::{
    Cores, Radii, RayHit, Sweep, nearest_to_origin, out_along, overlaps_now, rounded_shape_cast,
    rounded_shape_toi,
};
use crate::algorithm::{epa, gjk};
use crate::cast::{CastHit, against, direction_and_speed, from_span, is_at_rest, unit};
use crate::collider::Collider;
use crate::interactions::by_type::{self, by_own_types, by_types};
use crate::interactions::generic::{
    ball_in_rect, ball_rect_penetration, basic_penetration, in_rounded_aabb, length_and_direction,
    overlaps, penetration,
};
use crate::interactions::turned_boxes;
use crate::shape::{Primitive, Shape};
use crate::transformation::Transformation2d;
use std::borrow::Cow;
use std::hint::select_unpredictable;

/// [`Collider::toi_and_exit`].
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn toi_and_exit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    by_types!(S1, S2, |a, b| toi_and_exit(a, b, vel));
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = Form::upright_boxes(a, b)
    {
        return basic_entry_and_exit(&Form::Rect(r), &Form::Rect(s), vel).flatten();
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return toi_and_exit_out_of_line(*a, *b, vel);
    }
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return toi_and_exit_others(*a, *b, vel);
    }
    toi_and_exit_by_forms(a, b, vel)
}

/// [`toi_and_exit`] of a pair of which either shape can be any shape, as a [`Shape2d`] can, out of
/// line, but two points, balls or boxes, and a box and a segment along x or along y: each
/// built-in shape by its own types' path, and any other shape by [`toi_and_exit_by_forms`]. See
/// [`by_type`].
///
/// [`Shape2d`]: crate::shape::Shape2d
#[inline(never)]
fn toi_and_exit_others<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| toi_and_exit(a, b, vel));
    toi_and_exit_by_forms(a, b, vel)
}

/// [`toi_and_exit`] by the pair's forms, as [`Form::of`] finds them: all but a box that doesn't
/// turn and a segment along x or along y, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn toi_and_exit_by_forms<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if const { turned_boxes::can_be::<S1, S2, T1, T2>() }
        && let Some((r, s)) = turned_boxes::of(&x, &y)
    {
        return turned_boxes::entry_and_exit(r, s, vel);
    }
    let entry_and_exit = if const { S1::BASIC.0 && S2::BASIC.0 } {
        basic_entry_and_exit(&x, &y, vel)
    } else if const { can_have_capsule::<S1, S2>() } && with_capsule(&x, &y) {
        return match pair_with_capsule(&x, &y) {
            Some(pair) => pair.entry_and_exit(vel),
            None => toi_and_exit_by_cores(*a, *b, vel),
        };
    } else {
        entry_and_exit(&x, &y, vel)
    };
    match entry_and_exit {
        Some(entry_and_exit) => entry_and_exit,
        None => support_span(a, b, &x, &y, vel),
    }
}

/// [`toi_and_exit`] for a pair with a capsule that isn't a [`RoundedPair`], out of line, by the
/// forms it finds again: see [`with_capsule`].
#[inline(never)]
fn toi_and_exit_by_cores<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(&a), Form::of(&b));
    match entry_and_exit(&x, &y, vel) {
        Some(entry_and_exit) => entry_and_exit,
        None => support_span(&a, &b, &x, &y, vel),
    }
}

/// [`toi_and_exit_by_forms`], out of line, for a box and a segment that aren't two upright boxes:
/// see [`are_box_and_segment`].
#[inline(never)]
fn toi_and_exit_out_of_line<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    toi_and_exit_by_forms(&a, &b, vel)
}

/// [`Collider::toi`].
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn toi<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    by_types!(S1, S2, |a, b| toi(a, b, vel));
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = Form::upright_boxes(a, b)
    {
        return basic_entry(&Form::Rect(r), &Form::Rect(s), vel).flatten();
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return toi_out_of_line(*a, *b, vel);
    }
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return toi_others(*a, *b, vel);
    }
    toi_by_forms(a, b, vel)
}

/// [`toi`] of a pair of which either shape can be any shape, as a [`Shape2d`] can, out of
/// line, but two points, balls or boxes, and a box and a segment along x or along y: each
/// built-in shape by its own types' path, and any other shape by [`toi_by_forms`]. See
/// [`by_type`].
///
/// [`Shape2d`]: crate::shape::Shape2d
#[inline(never)]
fn toi_others<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| toi(a, b, vel));
    toi_by_forms(a, b, vel)
}

/// [`toi`] by the pair's forms, as [`Form::of`] finds them: all but a box that doesn't turn and a
/// segment along x or along y, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn toi_by_forms<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if const { turned_boxes::can_be::<S1, S2, T1, T2>() }
        && let Some((r, s)) = turned_boxes::of(&x, &y)
    {
        return turned_boxes::touch(r, s, vel).map(Touch::time);
    }
    let entry = if const { S1::BASIC.0 && S2::BASIC.0 } {
        basic_entry(&x, &y, vel)
    } else if const { can_have_capsule::<S1, S2>() } && with_capsule(&x, &y) {
        return match pair_with_capsule(&x, &y) {
            Some(pair) => pair.entry(vel),
            None => toi_by_cores(*a, *b, vel),
        };
    } else {
        entry(&x, &y, vel)
    };
    match entry {
        Some(entry) => entry,
        None => support_toi(a, b, &x, &y, vel),
    }
}

/// [`toi`] for a pair with a capsule that isn't a [`RoundedPair`], out of line, by the forms it
/// finds again: see [`with_capsule`].
#[inline(never)]
fn toi_by_cores<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(&a), Form::of(&b));
    match entry(&x, &y, vel) {
        Some(entry) => entry,
        None => support_toi(&a, &b, &x, &y, vel),
    }
}

/// [`toi_by_forms`], out of line, for a box and a segment that aren't two upright boxes: see
/// [`are_box_and_segment`].
#[inline(never)]
fn toi_out_of_line<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    toi_by_forms(&a, &b, vel)
}

/// When `a`, moving at `vel`, overlaps `b` from now on (touching counts), through the support
/// functions of the colliders' cores, `x` and `y` being their forms: from when to when, or `None`
/// if never.
fn support_span<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    x: &Form<'_>,
    y: &Form<'_>,
    vel: Vec2,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let place = x.origin(a) - y.origin(b);
    let (core_a, core_b) = (x.core(a, place), y.core(b, Vec2::ZERO));
    rounded_shape_cast(core_a, core_b, radii(a, x, b, y), vel)
}

/// [`support_span`]'s entry, with no exit: when `a`, moving at `vel`, first touches `b` from now
/// on.
fn support_toi<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    x: &Form<'_>,
    y: &Form<'_>,
    vel: Vec2,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let place = x.origin(a) - y.origin(b);
    let (core_a, core_b) = (x.core(a, place), y.core(b, Vec2::ZERO));
    rounded_shape_toi(core_a, core_b, radii(a, x, b, y), vel)
}

/// [`Collider::cast`]: when and how `a`, moving at `vel`, first touches `b` from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    by_types!(S1, S2, |a, b| hit(a, b, vel));
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = Form::upright_boxes(a, b)
    {
        return basic_formula_hit(&Form::Rect(r), &Form::Rect(s), vel).flatten();
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return hit_out_of_line(*a, *b, vel);
    }
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return hit_others(*a, *b, vel);
    }
    hit_by_forms(a, b, vel)
}

/// [`hit`] of a pair of which either shape can be any shape, as a [`Shape2d`] can, out of
/// line, but two points, balls or boxes, and a box and a segment along x or along y: each
/// built-in shape by its own types' path, and any other shape by [`hit_by_forms`]. See
/// [`by_type`].
///
/// [`Shape2d`]: crate::shape::Shape2d
#[inline(never)]
fn hit_others<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| hit(a, b, vel));
    hit_by_forms(a, b, vel)
}

/// [`hit`] by the pair's forms, as [`Form::of`] finds them: all but a box that doesn't turn and a
/// segment along x or along y, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn hit_by_forms<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if const { turned_boxes::can_be::<S1, S2, T1, T2>() }
        && let Some((r, s)) = turned_boxes::of(&x, &y)
    {
        // The forms go first: one can own a polygon's vertices, to drop if a call unwinds, so
        // with them held across the call to `hit_from_far`, LLVM kept both in memory on every
        // pass, and boxes 40 apart took 1.27 times as long to miss, not 1.16.
        let (r, s) = (*r, *s);
        drop((x, y));
        return turned_boxes::hit(&r, &s, (a, b), vel);
    }
    let hit = if const { S1::BASIC.0 && S2::BASIC.0 } {
        basic_formula_hit(&x, &y, vel)
    } else if const { can_have_capsule::<S1, S2>() } && with_capsule(&x, &y) {
        return capsule_hit(a, b, &x, &y, vel);
    } else {
        let corners = const { can_have_corners::<S1>() && can_have_corners::<S2>() };
        formula_hit(&x, &y, vel, corners)
    };
    if let Some(hit) = hit {
        return hit;
    }
    support_hit((a, &x), (b, &y), Vec2::ZERO, radii(a, &x, b, &y), vel)
}

/// [`hit`] for a pair with a capsule, whose forms are `x` and `y`: a [`RoundedPair`] by its
/// formula, inlined, and any other out of line, by [`hit_by_cores`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn capsule_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    x: &Form<'_>,
    y: &Form<'_>,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let Some(pair) = pair_with_capsule(x, y) else {
        return hit_by_cores(*a, *b, vel);
    };
    Some(match pair.touch(vel)? {
        Touch::At { time, normal } => CastHit {
            time,
            normal,
            point: pair_contact_point(x, y, time * vel, normal),
        },
        // They overlap now, touching counts: out by the shortest move.
        Touch::Overlapping => {
            let (normal, depth) = pair.penetration();
            CastHit {
                time: 0.0,
                normal,
                point: pair_contact_point(x, y, depth * normal, normal),
            }
        }
    })
}

/// [`hit`] for a pair with a capsule that isn't a [`RoundedPair`], out of line, by the forms it
/// finds again: see [`with_capsule`].
#[inline(never)]
fn hit_by_cores<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(&a), Form::of(&b));
    // A formula for a capsule takes no contact again from nearby: only `support_hit` does.
    if let Some(hit) = formula_hit(&x, &y, vel, false) {
        return hit;
    }
    support_hit((&a, &x), (&b, &y), Vec2::ZERO, radii(&a, &x, &b, &y), vel)
}

/// Whether `a` or `b` is a capsule, and the other any shape.
///
/// Each cast takes such a pair after the basic pairs: a [`RoundedPair`], as an upright
/// character against a level's boxes, segments and capsules, by its formula, inlined, with its
/// contact point, and any other, as a capsule against a box turned another way, out of line, by
/// a copy of the cast that takes the colliders and finds the forms again, as [`toi_by_cores`].
/// In the matches on the forms, with the other pairs' arms, the loops held the cast through
/// support functions, and the contact point was a call, `rounded_contact_point`, which took the
/// forms by reference: at `Vec2`, a capsule's `cast` against a box took 36.3 ns, to the
/// formula's 13.6, and takes 23.6, and its `toi` 18.2, to 10.2, and takes 13.3, with
/// [`ball_rect_entry`].
///
/// `collides` and `penetrates` take a capsule's pairs in the matches still: taken first, so, they
/// took 0.97 to 1.04 times as long, as LLVM leaves them a call either way.
#[cfg_attr(not(debug_assertions), inline(always))]
fn with_capsule(a: &Form<'_>, b: &Form<'_>) -> bool {
    matches!((a, b), (Form::Rounded(..), _) | (_, Form::Rounded(..)))
}

/// [`contact_point`] for a [`RoundedPair`]'s shapes: where a point or a ball touches, or where
/// the boxes that the two round would touch, turned the same way, once `a` has moved towards `b`,
/// along the normal, by their radii. A capsule's point is that far out from its box's.
///
/// In such a pair, a capsule's box and the other's turn alike, so it takes the formula of two
/// boxes turned the same way, [`aligned_contact_point`], inlined, and a segment as its box of no
/// width, where [`rounded_contact_point`], a call that takes the forms by reference, picks the
/// formula by whether they turn alike, and takes a segment by the polygons' [`facing_point`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn pair_contact_point(a: &Form<'_>, b: &Form<'_>, shift: Vec2, normal: Vec2) -> Vec2 {
    use Form::{Ball, Point};
    match (a, b) {
        (_, Point(q)) => *q,
        (Point(p), _) => *p + shift,
        (_, Ball(q, r)) => *q + normal * *r,
        (Ball(p, r), _) => *p + shift - normal * *r,
        _ => {
            let core = |form: &Form<'_>| match form {
                Form::Rounded(rect, r) => (*rect, *r),
                Form::Rect(rect) => (*rect, 0.0),
                Form::Segment(segment) => (segment.as_box(), 0.0),
                _ => unreachable!("not a box, a segment or a capsule"),
            };
            let ((core_a, radius_a), (core_b, radius_b)) = (core(a), core(b));
            let shift = shift - normal * (radius_a + radius_b);
            aligned_contact_point(&core_a, &core_b, shift) + normal * radius_b
        }
    }
}

/// [`hit_by_forms`], out of line, for a box and a segment that aren't two upright boxes: see
/// [`are_box_and_segment`].
#[inline(never)]
fn hit_out_of_line<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    hit_by_forms(&a, &b, vel)
}

/// When and how `a`, moving at `vel`, first touches `b` from now on, by the pair's exact
/// formula: `None` if it has none, and `Some(None)` if they never touch from now on.
///
/// `corners` says whether both shapes' types can be a box, a polygon or a segment, by
/// [`can_have_corners`]: only then is it asked whether they come from far away, for
/// [`hit_from_far`]. It is a constant where this is inlined, so no other pair's code has the
/// test: with it, a point's `cast` against a segment, a ray against a wall, took 1.05 times as
/// long, though a point never comes to it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn formula_hit(a: &Form<'_>, b: &Form<'_>, vel: Vec2, corners: bool) -> Option<Option<CastHit>> {
    if Form::are_basic(a, b) {
        return basic_formula_hit(a, b, vel);
    }
    let Some(touch) = touch(a, b, vel)? else {
        return Some(None);
    };
    Some(Some(match touch {
        Touch::At { time, normal } => {
            if corners && comes_from_far(a, b, time * vel) {
                return Some(Some(hit_from_far(a, b, vel, time, normal)));
            }
            CastHit {
                time,
                normal,
                point: contact_point(a, b, time * vel, normal),
            }
        }
        Touch::Overlapping => {
            let (normal, depth) = penetration(a, b, vel);
            CastHit {
                time: 0.0,
                normal,
                point: contact_point(a, b, depth * normal, normal),
            }
        }
    }))
}

/// How many times the shapes' size a cast's path to where they touch is, from which the
/// polygons' test and two turned boxes' take its contact again from nearby, by
/// [`hit_from_far`], as 3D's separating axis tests do.
///
/// A rounding of a path that long is a twentieth of [`FACING_TOLERANCE`], which finds the sides
/// that face each other. At all of it, from 84 sizes away, they were found short, and at a
/// sixth, from 7, 3D's segment that met a box's edge beside a face 7e-5 rad from it was 3e-3
/// off on a quarter of 2000 nudges: the two crates keep one limit.
pub(super) const FAR: f32 = 4.0;

/// Whether shapes of `size` that touch once `a` has moved by `shift` do so from far away: from
/// more than [`FAR`] times their size.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn is_far(shift: Vec2, size: f32) -> bool {
    shift.length_squared() > (FAR * size) * (FAR * size)
}

/// Whether shape `S` can be a box, a polygon or a segment, whose casts from far away take
/// their contact again from nearby: any but a point, a ball and a capsule.
const fn can_have_corners<S: Shape>() -> bool {
    S::BOX.0 || S::SEGMENT.0 || !(S::BASIC.0 || S::CURVED.0)
}

/// Whether `a` touches `b`, each a box, a polygon or a segment, more than a point, once it has
/// moved by `shift`, from far away.
#[cfg_attr(not(debug_assertions), inline(always))]
fn comes_from_far(a: &Form<'_>, b: &Form<'_>, shift: Vec2) -> bool {
    use Form::{Polygon, Rect, Segment};
    match (a, b) {
        (Rect(_) | Polygon(_) | Segment(_), Rect(_) | Polygon(_) | Segment(_)) => {
            is_far(shift, a.size() + b.size())
        }
        _ => false,
    }
}

/// How `a`, moving at `vel`, touches `b` at `time`, from far away, each a box, a polygon or a
/// segment: the contact's unit normal, out of `b`, and where they touch, by the same test from
/// where `a` is their size short of that, and by `normal`, the far test's, only if it doesn't
/// first touch `b` from there, by rounding.
///
/// A cast's time is good to a rounding of how far `a` came, and so is where it puts `a`. So
/// the slab it enters last is picked by rounding among those it enters within that, each a
/// normal of its own, and the sides that face each other across it, found within
/// [`FACING_TOLERANCE`] of the shapes' size, miss each other: two polygons from 1000 away took
/// the normal of a side 1.1e-3 rad from the one that was hit, and the point was the other's
/// corner, 0.03 outside the moving one, on 18% of 2000 nudges. From 1000 away or more, the
/// point of 0.18% of the randomized suite's casts between boxes, polygons and segments was past
/// its slack, and of none from here, where the path's rounding is one of the shapes' size. Two
/// segments, which touch where they cross, take their crossing again. The time stays the far
/// test's, which `toi` has too.
#[cold]
#[inline(never)]
fn hit_from_far(a: &Form<'_>, b: &Form<'_>, vel: Vec2, time: f32, normal: Vec2) -> CastHit {
    let (dir, _) = direction_and_speed(vel);
    let shift = time * vel;
    let near = a.moved(shift - (a.size() + b.size()) * dir);
    let span = match (&near, b) {
        (Form::Segment(s), Form::Segment(t)) => crossing_span(s, t, &near, b, vel),
        _ => separating_axes(&near, b, vel),
    };
    let (normal, point) = match Touch::from_span(span, vel) {
        Some(Touch::At { time, normal }) if time > 0.0 => {
            (normal, contact_point(&near, b, time * vel, normal))
        }
        _ => (normal, contact_point(a, b, shift, normal)),
    };
    CastHit {
        time,
        normal,
        point,
    }
}

/// [`formula_hit`] for points, balls and boxes: `None` for any other pair.
#[cfg_attr(not(debug_assertions), inline(always))]
fn basic_formula_hit(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Option<CastHit>> {
    let Some(touch) = basic_touch(a, b, vel)? else {
        return Some(None);
    };
    Some(Some(match touch {
        Touch::At { time, normal } => CastHit {
            time,
            normal,
            point: basic_contact_point(a, b, time * vel, normal),
        },
        Touch::Overlapping => {
            let (normal, depth) = basic_penetration(a, b, vel);
            CastHit {
                time: 0.0,
                normal,
                point: basic_contact_point(a, b, depth * normal, normal),
            }
        }
    }))
}

/// How `a`, moving at `vel`, first touches `b` from now on, by the pair's exact formula:
/// `None` if it has none, and `Some(None)` if they never touch from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn touch(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Option<Touch>> {
    use Form::{Ball, Point, Polygon, Rect, Rounded, Segment};
    if Form::are_basic(a, b) {
        return basic_touch(a, b, vel);
    }
    Some(match (a, b) {
        (Point(p), Segment(s)) => point_segment(*p, s, vel, |touch, _| touch),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Segment(s), Point(p)) => point_segment(*p, s, -vel, |touch, _| touch.swapped()),
        (Segment(s), Segment(t)) => Touch::inlined_from_span(crossing_span(s, t, a, b, vel), vel),
        (
            Point(_) | Rect(_) | Polygon(_) | Segment(_),
            Point(_) | Rect(_) | Polygon(_) | Segment(_),
        ) => Touch::from_span(separating_axes(a, b, vel), vel),
        (Ball(p, r), Segment(s)) => ball_rect_touch(*p, *r, &s.as_box(), vel),
        (Segment(s), Ball(p, r)) => ball_rect_touch(*p, *r, &s.as_box(), -vel).map(Touch::swapped),
        (Rounded(..), _) | (_, Rounded(..)) => match pair_with_capsule(a, b) {
            Some(pair) => pair.touch(vel),
            None => at_rest(a, b, vel)?.then_some(Touch::Overlapping),
        },
        (Ball(..), Polygon(_)) | (Polygon(_), Ball(..)) => {
            at_rest(a, b, vel)?.then_some(Touch::Overlapping)
        }
        _ => return None,
    })
}

/// [`touch`] for points, balls and boxes: `None` for any other pair.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn basic_touch(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Option<Touch>> {
    use Form::{Ball, Point, Rect};
    Some(match (a, b) {
        (Point(p), Point(q)) => Touch::from_span(point_point(*p, *q, vel), vel),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => point_ball_touch(*p - *q, *r, vel),
        (Ball(p, r), Ball(q, s)) => point_ball_touch(*p - *q, r + s, vel),
        (Ball(p, r), Rect(rect)) => ball_rect_touch(*p, *r, rect, vel),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Rect(rect), Ball(p, r)) => ball_rect_touch(*p, *r, rect, -vel).map(Touch::swapped),
        (Point(p), Rect(rect)) => aligned_touch(*p, rect.half, rect, vel),
        (Rect(rect), Point(p)) => aligned_touch(*p, rect.half, rect, -vel).map(Touch::swapped),
        // Turned the same way, `a` overlaps `b` while its center is in a box with both half
        // sizes. Turned different ways, the casts take them first, by `turned_boxes::of`.
        (Rect(r), Rect(s)) if r.rot == s.rot => aligned_touch(r.center, r.half + s.half, s, vel),
        _ => return None,
    })
}

/// Whether `a` overlaps `b`, for a pair that is cast through support functions, as
/// [`overlaps`] finds it, if `vel` is at rest: a cast at rest finds them overlapping exactly
/// when `collides` does. `None` if `vel` isn't at rest, or the pair has no formula for it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn at_rest(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<bool> {
    if is_at_rest(vel) {
        overlaps(a, b)
    } else {
        None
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
fn entry(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Option<f32>> {
    use Form::{Point, Segment};
    if Form::are_basic(a, b) {
        return basic_entry(a, b, vel);
    }
    Some(match (a, b) {
        // As `touch` has them, which the compiler finds without the normal.
        (Point(p), Segment(s)) => point_segment(*p, s, vel, |touch, _| touch.time()),
        (Segment(s), Point(p)) => point_segment(*p, s, -vel, |touch, _| touch.time()),
        _ => touch(a, b, vel)?.map(Touch::time),
    })
}

/// [`entry`] for points, balls and boxes: `None` for any other pair.
#[cfg_attr(not(debug_assertions), inline(always))]
fn basic_entry(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Option<f32>> {
    use Form::{Ball, Point};
    match (a, b) {
        (Point(_) | Ball(..), Ball(..)) | (Ball(..), Point(_)) => {
            Some(basic_entry_and_exit(a, b, vel)?.map(|(entry, _)| entry))
        }
        _ => Some(basic_touch(a, b, vel)?.map(Touch::time)),
    }
}

/// When `a`, moving at `vel`, first touches `b` from now on, as [`touch`] finds it, and when
/// it last does, by the pair's exact formula: `None` if it has none, and `Some(None)` if they
/// never touch from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
fn entry_and_exit(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Option<(f32, f32)>> {
    use Form::{Ball, Point, Polygon, Rect, Rounded, Segment};
    if Form::are_basic(a, b) {
        return basic_entry_and_exit(a, b, vel);
    }
    let times = |touch: Touch, exit| (touch.time(), exit);
    Some(match (a, b) {
        (Point(p), Segment(s)) => point_segment(*p, s, vel, times),
        (Segment(s), Point(p)) => point_segment(*p, s, -vel, times),
        (Segment(s), Segment(t)) => Span::forward(crossing_span(s, t, a, b, vel)),
        (
            Point(_) | Rect(_) | Polygon(_) | Segment(_),
            Point(_) | Rect(_) | Polygon(_) | Segment(_),
        ) => Span::forward(separating_axes(a, b, vel)),
        (Ball(p, r), Segment(s)) => ball_rect_entry_and_exit(*p, *r, &s.as_box(), vel),
        (Segment(s), Ball(p, r)) => ball_rect_entry_and_exit(*p, *r, &s.as_box(), -vel),
        (Rounded(..), _) | (_, Rounded(..)) => match pair_with_capsule(a, b) {
            Some(pair) => pair.entry_and_exit(vel),
            None => at_rest(a, b, vel)?.then_some((0.0, f32::INFINITY)),
        },
        (Ball(..), Polygon(_)) | (Polygon(_), Ball(..)) => {
            at_rest(a, b, vel)?.then_some((0.0, f32::INFINITY))
        }
        _ => return None,
    })
}

/// [`entry_and_exit`] for points, balls and boxes: `None` for any other pair.
#[cfg_attr(not(debug_assertions), inline(always))]
fn basic_entry_and_exit(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Option<(f32, f32)>> {
    use Form::{Ball, Point, Rect};
    Some(match (a, b) {
        (Point(p), Point(q)) => Span::forward(point_point(*p, *q, vel)),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => {
            point_ball_entry_and_exit(*p - *q, *r, vel)
        }
        (Ball(p, r), Ball(q, s)) => point_ball_entry_and_exit(*p - *q, r + s, vel),
        (Ball(p, r), Rect(rect)) => ball_rect_entry_and_exit(*p, *r, rect, vel),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Rect(rect), Ball(p, r)) => ball_rect_entry_and_exit(*p, *r, rect, -vel),
        (Point(p), Rect(rect)) => aligned_entry_and_exit(*p, rect.half, rect, vel),
        (Rect(rect), Point(p)) => aligned_entry_and_exit(*p, rect.half, rect, -vel),
        // As in `basic_touch`.
        (Rect(r), Rect(s)) if r.rot == s.rot => {
            aligned_entry_and_exit(r.center, r.half + s.half, s, vel)
        }
        _ => return None,
    })
}

/// A point where `a`, moved by `shift`, touches `b`, with `normal` the contact's normal. Only
/// for pairs with an exact formula.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn contact_point(a: &Form<'_>, b: &Form<'_>, shift: Vec2, normal: Vec2) -> Vec2 {
    use Form::{Ball, Point, Rect, Rounded};
    if Form::are_basic(a, b) {
        return basic_contact_point(a, b, shift, normal);
    }
    match (a, b) {
        (_, Point(q)) => *q,
        (Point(p), _) => *p + shift,
        (_, Ball(q, r)) => *q + normal * *r,
        (Ball(p, r), _) => *p + shift - normal * *r,
        (Rect(r), Rect(s)) => rect_contact_point(r, s, shift, normal),
        (Rounded(..), _) | (_, Rounded(..)) => rounded_contact_point(a, b, shift, normal),
        _ => facing_point(a, b, shift, normal),
    }
}

/// [`contact_point`] for points, balls and boxes.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn basic_contact_point(a: &Form<'_>, b: &Form<'_>, shift: Vec2, normal: Vec2) -> Vec2 {
    use Form::{Ball, Point, Rect};
    match (a, b) {
        (_, Point(q)) => *q,
        (Point(p), _) => *p + shift,
        (_, Ball(q, r)) => *q + normal * *r,
        (Ball(p, r), _) => *p + shift - normal * *r,
        (Rect(r), Rect(s)) => aligned_contact_point(r, s, shift),
        _ => unreachable!("not a point, ball or box"),
    }
}

/// [`contact_point`] for a capsule against a box, a polygon, a segment or a capsule: where the
/// box that each capsule rounds would touch the other's, once it has moved towards it, along
/// the normal, by its radius. A capsule's point is that far out from its box's.
fn rounded_contact_point(a: &Form<'_>, b: &Form<'_>, shift: Vec2, normal: Vec2) -> Vec2 {
    let core = |form: &Form<'_>| match form {
        Form::Rounded(rect, r) => (Some(Form::Rect(*rect)), *r),
        _ => (None, 0.0),
    };
    let ((core_a, radius_a), (core_b, radius_b)) = (core(a), core(b));
    let (a, b) = (core_a.as_ref().unwrap_or(a), core_b.as_ref().unwrap_or(b));
    let shift = shift - normal * (radius_a + radius_b);
    let point = match (a, b) {
        (Form::Rect(r), Form::Rect(s)) => rect_contact_point(r, s, shift, normal),
        _ => facing_point(a, b, shift, normal),
    };
    point + normal * radius_b
}

/// [`contact_point`] for two boxes, turned alike or not: two capsules' boxes, or a capsule's and
/// a box's, as [`rounded_contact_point`] has them. The basic pairs take
/// [`aligned_contact_point`], as the casts take two boxes turned different ways first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn rect_contact_point(a: &Rect, b: &Rect, shift: Vec2, normal: Vec2) -> Vec2 {
    if a.rot != b.rot {
        return turned_boxes::contact_point(a, b, shift, normal);
    }
    aligned_contact_point(a, b, shift)
}

/// [`contact_point`] for two boxes turned the same way.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_contact_point(a: &Rect, b: &Rect, shift: Vec2) -> Vec2 {
    debug_assert!(a.rot == b.rot, "boxes turned different ways");
    // In `b`'s frame, the middle of where they overlap: on its side, as they touch.
    let center = b.local(a.center + shift);
    let lo = (center - a.half).max(-b.half);
    let hi = (center + a.half).min(b.half);
    b.center + b.in_world(0.5 * (lo + hi))
}

/// [`contact_point`] for polygons and segments, against each other and against boxes: where the
/// side or corner of each that faces the other overlap, along the contact, the middle of it, on
/// `b`'s side, or the middle of where they are nearest, by [`nearest`], if those miss each other by
/// more than a rounding, and failing that, the middle of `b`'s.
fn facing_point(a: &Form<'_>, b: &Form<'_>, shift: Vec2, normal: Vec2) -> Vec2 {
    let across = normal.perp();
    let offset = (a.anchor() - b.anchor() + shift).dot(across);
    let (b_lo, b_hi, level, b_tolerance) = b.facing(normal, across);
    let (a_lo, a_hi, _, a_tolerance) = a.facing(-normal, across);
    let (lo, hi) = (b_lo.max(a_lo + offset), b_hi.min(a_hi + offset));
    let on_b = |along: f32| b.anchor() + normal * level + across * along;
    let tolerance = a_tolerance.max(b_tolerance);
    if lo > hi + tolerance {
        return nearest(a, b, shift, normal, tolerance)
            .unwrap_or_else(|| on_b(0.5 * (b_lo + b_hi)));
    }
    on_b(0.5 * (lo + hi))
}

/// Where `a`, moved by `shift`, touches `b`, polygons, segments or boxes, across the unit vector
/// `normal`, out of `b`, where the side or corner of each that faces the other miss each other: the
/// middle of their nearest points, found by GJK with `a` moved apart by `tolerance` along `normal`.
/// `None` if they overlap even so.
///
/// Rounding can make the slab that `a` enters last one whose axis is only nearly that of where
/// they touch. Where a side beside one's side or corner lies nearly across that axis, but too far
/// from it over its length to be part of what faces the other within a rounding, the two miss each
/// other by a rounding over that side's slope: a polygon's corner was 163 past the end of the
/// other's side, at the end of a side 24,000 long that runs at 2.2e-5 rad to it, and the middle of
/// the two, as it was, put the point 82 outside the other, where their nearest points are the
/// other's corner and the point under it on that side. As 3D's polyhedra (#146).
///
/// The middle, not `b`'s point, as 3D takes, where `b` is always a polyhedron: here it can be a
/// capsule's core, which the shapes touch a radius out from. At rest, the way out between a
/// capsule's end and a segment's was 6e-4 rad off, as the depth changes with the square of that, by
/// 7.8e-7, so the segment's end and the capsule's core missed each other by that times the radius,
/// 2.5e-3, as their nearest points, and `b`'s point was that far outside the segment. The middle is
/// the old point there, 1.3e-3 from each.
#[cold]
#[inline(never)]
fn nearest(
    a: &Form<'_>,
    b: &Form<'_>,
    shift: Vec2,
    normal: Vec2,
    tolerance: f32,
) -> Option<Vec2> {
    // Measured from `b`'s anchor, so that it is as precise far from the origin as near it.
    let apart = a.anchor() - b.anchor() + shift + tolerance * normal;
    let furthest = |form: &Form<'_>, dir: Vec2| {
        let mut best = (Vec2::ZERO, f32::NEG_INFINITY);
        form.each_corner(|p| {
            let along = p.dot(dir);
            if along > best.1 {
                best = (p, along);
            }
        });
        best.0
    };
    let support_a = |dir: Vec2| apart + furthest(a, dir);
    let support_b = |dir: Vec2| furthest(b, dir);
    // From `a`'s nearest point to `b`'s, with `a` moved apart.
    let (gap, on_b) = nearest_to_origin(support_a, support_b)?;
    Some(b.anchor() + on_b - 0.5 * (gap + tolerance * normal))
}

/// Whether the core of a shape `S` under a transformation `T` can be curved, with no radius to
/// round it by, for all their types say, as [`Form::can_curve`] says whether a collider's is: a
/// shape that can be one of the game's own, or a ball or a capsule under a transformation that
/// can stretch it.
pub(super) const fn can_curve<S: Shape, T: Transformation2d>() -> bool {
    S::CURVED.0 && (S::OWN.0 || T::STRETCHES.0)
}

/// A pair's types, shapes `S1` and `S2` under transformations `T1` and `T2`, say whether either
/// core can be curved: a cast through the support functions takes them so, as
/// `support_hit::<(S1, S2, T1, T2), _, _>`, and leaves its steps at a curve out of the code of
/// every pair that can't be.
impl<S1, S2, T1, T2> Cores for (S1, S2, T1, T2)
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    const CAN_CURVE: bool = can_curve::<S1, T1>() || can_curve::<S2, T2>();
}

/// `collider`'s support function, measured from its own origin, turned and scaled as its
/// transformation says, so that it is as precise far from the world's origin as near it.
///
/// Only under a transformation of the game's own that doesn't say how, whose
/// [`rotation_and_scale`](Transformation2d::rotation_and_scale) is `None`, does it go through the
/// world, where a rounding of its position moves each support point: by 1e-3 at 1e4 from the
/// origin, which turned the way out of a game's own shape by up to 0.5 rad.
pub(super) fn own_support<'s, S: Shape, T: Transformation2d>(
    collider: &'s Collider<'_, S, T>,
) -> impl Fn(Vec2) -> Vec2 + Copy + 's {
    // It asks how the shape is turned and scaled on each call, which only reads it off, but for
    // bevy's `Transform`: what the closure keeps goes through memory, and each thing more took time.
    move |dir| match collider.transformation.rotation_and_scale() {
        Some((rotation, scale)) => {
            let p = scale * collider.shape.support(collider.transformation.support_direction(dir));
            if const { T::TURNS.0 } { rotation * p } else { p }
        }
        None => collider.support(dir) - collider.transformation.apply_to_origin(),
    }
}

/// [`own_support`], measured from `origin`.
pub(super) fn support_from<'s, S: Shape, T: Transformation2d>(
    collider: &'s Collider<'_, S, T>,
    origin: Vec2,
) -> impl Fn(Vec2) -> Vec2 + Copy + 's {
    let (at, support) = (collider.transformation.apply_to_origin() - origin, own_support(collider));
    move |dir| at + support(dir)
}

/// The radii that round the cores of `a` and `b`, at their forms `x` and `y`, in a cast
/// through support functions: a ball's and a capsule's, and none for any other shape, and
/// whether either core can be curved.
pub(super) fn radii<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form<'_>,
    b: &Collider<'_, S2, T2>,
    y: &Form<'_>,
) -> Radii
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let radius = |form: &Form<'_>| match form {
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
pub(super) fn support_hit<S1, S2, T1, T2>(
    (a, x): (&Collider<'_, S1, T1>, &Form<'_>),
    (b, y): (&Collider<'_, S2, T2>, &Form<'_>),
    shift: Vec2,
    radii: Radii,
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let origin = y.origin(b);
    let place = x.origin(a) - origin + shift;
    let (core_a, core_b) = (x.core(a, place), y.core(b, Vec2::ZERO));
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
    let normal = way_out(core_a, core_b).unwrap_or_else(|| against(vel));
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
    (a, x): (&Collider<'_, S1, T1>, &Form<'_>),
    (b, y): (&Collider<'_, S2, T2>, &Form<'_>),
    place: Vec2,
    radii: Radii,
    dir: Vec2,
) -> Option<RayHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let sweep = Sweep::new(x.core(a, place), y.core(b, Vec2::ZERO), radii, dir);
    let entry = sweep.enter().filter(|entry| entry.distance > 0.0)?;
    Some(sweep.touch::<(S1, S2, T1, T2)>(entry))
}

/// The shortest way out for `a`, which overlaps `b` now: the unit normal out of `b`. `None` if
/// it can't be found, which happens only for shapes of no size.
pub(super) fn way_out<F1, F2>(core_a: F1, core_b: F2) -> Option<Vec2>
where
    F1: Fn(Vec2) -> Vec2 + Copy,
    F2: Fn(Vec2) -> Vec2 + Copy,
{
    // If the cores don't overlap, out of the rounding, straight away from their nearest points.
    let near = nearest_to_origin(core_a, core_b).and_then(|(near, _)| unit(-near));
    let near = near.map(|normal| (normal, reach_past(core_a, core_b, normal)));
    if let Some((normal, past)) = near
        && past <= 0.0
    {
        return Some(normal);
    }
    // Otherwise EPA has the way out of the cores. Where they only touch, GJK finds no simplex with a
    // direction for it to start from.
    let out = gjk(core_a, core_b)
        .and_then(|simplex| epa::penetration(simplex, core_a, core_b))
        .or_else(|| epa::touching(core_a, core_b));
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
pub(super) fn reach_past<F1, F2>(core_a: F1, core_b: F2, normal: Vec2) -> f32
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    let (a, b) = (core_a(-normal), core_b(normal));
    let size = a.abs().max(b.abs()).max_element();
    (b - a).dot(normal) - 4.0 * f32::EPSILON * size
}

/// How `a`, moving at `vel`, first touches `b` from now on.
#[derive(Clone, Copy)]
pub(super) enum Touch {
    /// They overlap already, touching counts: at time 0.
    Overlapping,
    /// They first touch at `time`, from now on (`time >= 0`), with `normal` the contact's
    /// normal, a unit vector out of `b`.
    At { time: f32, normal: Vec2 },
}

impl Touch {
    /// When they first touch, from now on.
    fn time(self) -> f32 {
        match self {
            Touch::Overlapping => 0.0,
            Touch::At { time, .. } => time,
        }
    }

    /// How `b`, moving at `-vel`, first touches `a`, from how `a`, moving at `vel`, first
    /// touches `b`: at the same time, with the normal out of the other shape.
    fn swapped(self) -> Self {
        match self {
            Touch::Overlapping => Touch::Overlapping,
            Touch::At { time, normal } => Touch::At {
                time,
                normal: -normal,
            },
        }
    }

    /// The same touch, with its normal from `rect`'s frame turned back into the world.
    fn in_world(self, rect: &Rect) -> Self {
        match self {
            Touch::Overlapping => Touch::Overlapping,
            Touch::At { time, normal } => Touch::At {
                time,
                normal: rect.in_world(normal),
            },
        }
    }

    /// The first touch from now on, from the span of a cast at `vel` over all of time.
    pub(super) fn from_span(span: Option<Span>, vel: Vec2) -> Option<Self> {
        Self::inlined_from_span(span, vel)
    }

    /// [`Touch::from_span`], inlined, for two segments' crossing. As a call, LLVM can't tell that
    /// what [`touch`] makes of its answer is never `None`, a value of the answer's own tag, so
    /// it kept the cast through support functions in the loop of a point against a segment, which
    /// came this way until [`point_segment`], and a jump on the forms to every pair's code: a
    /// ray's `toi` took 21.2 ns, and 17.4 inlined. Inlined everywhere, it changed the loops of
    /// other pairs, and 2D box–box `cast` at `Vec2` took 13.1 ns instead of 12.6.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn inlined_from_span(span: Option<Span>, vel: Vec2) -> Option<Self> {
        let span = span.filter(|span| span.exit >= 0.0)?;
        Some(if span.entry >= 0.0 {
            Touch::At {
                time: span.entry,
                normal: unit(span.normal).unwrap_or_else(|| against(vel)),
            }
        } else {
            Touch::Overlapping
        })
    }
}

/// When `a`, moving at `vel`, overlaps `b`, over all of time, and how they touch as it starts.
#[derive(Clone, Copy)]
pub(super) struct Span {
    entry: f32,
    exit: f32,
    /// Along the contact's normal at `entry`, out of `b`, not necessarily of length 1.
    normal: Vec2,
}

impl Span {
    /// At rest, overlapping for all of time: there is no entry, so no normal.
    const ALWAYS: Self = Self {
        entry: f32::NEG_INFINITY,
        exit: f32::INFINITY,
        normal: Vec2::ZERO,
    };

    /// When a cast from now on first touches and when it last does, from its span over all
    /// of time.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn forward(span: Option<Self>) -> Option<(f32, f32)> {
        from_span::toi_and_exit(span.map(|span| (span.entry, span.exit)))
    }
}

/// Whether shapes `S1` and `S2` can be a box and a segment, either way round, by
/// [`Shape::BOX`] and [`Shape::SEGMENT`].
///
/// Each query takes a box that doesn't turn and a segment along x or along y first, by
/// [`Form::upright_boxes`], after an `if` on this, in an inline `const`, as it takes two turned
/// boxes, so that rustc leaves the test out of every other pair's code. Taken in the matches on
/// the pair's forms instead, after the basic pairs, the test made 2D ball–capsule `cast`, which
/// never runs it, three times the size, as LLVM inlined it otherwise.
pub(super) const fn can_be_box_and_segment<S1: Shape, S2: Shape>() -> bool {
    (S1::BOX.0 && S2::SEGMENT.0) || (S1::SEGMENT.0 && S2::BOX.0)
}

/// Whether shapes `S1` and `S2` can only be a box and a segment, either way round, as a [`Box2d`]
/// and a [`Segment`](crate::shape::Segment) are: one can't be a segment, and the other can't be a
/// box.
///
/// Each query takes such a pair, but for two upright boxes, out of line, by a copy of itself that
/// takes the colliders, so that it finds the forms there. Inlined, the forms that the polygons'
/// test takes by reference were built and stored on every pass of a loop that took the formula:
/// a box's `toi` against a segment took 14.2 ns at `Vec2`, where it takes 5.4, to the formula's
/// 2.1.
///
/// [`Box2d`]: crate::shape::Box2d
pub(super) const fn are_box_and_segment<S1: Shape, S2: Shape>() -> bool {
    (S1::BOX.0 && !S1::SEGMENT.0 && S2::SEGMENT.0 && !S2::BOX.0)
        || (S1::SEGMENT.0 && !S1::BOX.0 && S2::BOX.0 && !S2::SEGMENT.0)
}

/// Whether shapes `S1` and `S2` can be a pair with a capsule, by their types: whether either is,
/// by its type, none of a point, a ball, a box and a segment, as a [`Capsule`] isn't, and a
/// polygon, a [`Shape2d`] and a game's own shape aren't.
///
/// Each cast takes a pair with a capsule by [`with_capsule`], after an `if` on this, in an
/// inline `const`, so that rustc leaves the test out of the code of every other pair. Taken by
/// the test alone, which LLVM folds away for those pairs, it moved the loops of a point's and a
/// ball's casts against a segment. A shape that can be any, as a `Shape2d`, takes it only out of
/// line, as [`toi_others`], and only where it isn't a point, a ball, a box, a segment or a
/// capsule: with the capsule's path inline in the casts of two `Shape2d`s, whose loops held every
/// pair's code, the basic pairs among them took 0.72 to 1.11 times their time.
///
/// [`Capsule`]: crate::shape::Capsule
/// [`Shape2d`]: crate::shape::Shape2d
const fn can_have_capsule<S1: Shape, S2: Shape>() -> bool {
    const fn can_be_one<S: Shape>() -> bool {
        !S::BASIC.0 && !(S::SEGMENT.0 && !S::BOX.0)
    }
    can_be_one::<S1>() || can_be_one::<S2>()
}

/// A collider in world space, in a form with exact casts if it has one.
pub(super) enum Form<'a> {
    Point(Vec2),
    /// A ball's center and radius.
    Ball(Vec2, f32),
    Rect(Rect),
    Polygon(Polygon<'a>),
    Segment(Segment),
    /// A box rounded by a radius: a capsule is the box of no width along its segment, rounded by
    /// its radius, as a ball is its center rounded by its own. See [`RoundedPair`].
    Rounded(Rect, f32),
    /// Anything else, cast through its support function: see [`core`](Self::core).
    Other,
}

/// A box in world space.
#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub(super) center: Vec2,
    pub(super) rot: Rotation2d,
    /// Where `rot` turns X and Y, along the box's edges.
    axes: [Vec2; 2],
    pub(super) half: Vec2,
}

/// A convex polygon in world space: its vertices, relative to `origin`.
pub(super) struct Polygon<'a> {
    origin: Vec2,
    vertices: Cow<'a, [Vec2]>,
}

/// A segment in world space: its ends, relative to `origin`.
///
/// A point is on it as [`holds`](Self::holds) has it, and a point or a segment that moves
/// crosses it as a game's ray would, by [`point_segment`] and [`segment_segment`]. Otherwise, the
/// polygons' test takes it as a polygon of two vertices, its ends.
#[derive(Clone, Copy)]
pub(super) struct Segment {
    origin: Vec2,
    ends: [Vec2; 2],
}

impl Segment {
    /// Whether the point `p` is on the segment, as computed: on its line, by a cross product of
    /// zero, and between its ends, as in 3D. A point touches a segment only there, as two points
    /// touch only where they coincide.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn holds(&self, p: Vec2) -> bool {
        let (w, e) = self.offsets(p);
        on_segment(w, e)
    }

    /// From its first end to its second.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn vector(&self) -> Vec2 {
        let [a, b] = self.ends;
        b - a
    }

    /// The point `p` from the segment's first end, and its second end from its first. From its
    /// anchor first, so that it is as precise far from the origin as near it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn offsets(&self, p: Vec2) -> (Vec2, Vec2) {
        let [a, _] = self.ends;
        (p - self.origin - a, self.vector())
    }

    /// The segment as a box of no width along it, which a ball rounds by its radius, as it
    /// rounds a capsule's: see [`RoundedPair`].
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn as_box(&self) -> Rect {
        self.by_box(|rect| *rect)
    }

    /// `f` of the segment as a box of no width along it, which a ball rounds by its radius, as
    /// it rounds a capsule's: see [`RoundedPair`].
    ///
    /// Along x or along y, as a level's floors and walls, `f` takes the box that doesn't turn by
    /// a copy of its own, which knows that it doesn't. Taking either box, as
    /// [`as_box`](Self::as_box) gives it, the formula tests whether it turns, after the test of
    /// whether it lies along an axis, as LLVM doesn't thread a float comparison through the
    /// merge of the two: a ball's `collides` against a segment took 2.6 ns at `Vec2` so, where it
    /// takes 2.2, to the formula's 1.3. Only that query takes a copy for each, in
    /// [`overlaps`], as the others took longer so.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn by_box<R>(&self, f: impl Fn(&Rect) -> R) -> R {
        let [p, q] = self.ends;
        let (center, e) = (self.origin + 0.5 * (p + q), q - p);
        match upright_extent(e) {
            Some(extent) => f(&Rect::new(center, Rotation2d::IDENTITY, 0.5 * extent)),
            None => f(&Rect::pointing(center, e)),
        }
    }

    /// The segment as a box of no width that doesn't turn, if it lies along x or along y, as a
    /// level's floors and walls do: `None` if it lies along neither. Against a box that doesn't
    /// turn, it makes two boxes turned the same way: see [`Form::upright_boxes`].
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn upright_box(&self) -> Option<Rect> {
        let [p, q] = self.ends;
        let extent = upright_extent(q - p)?;
        Some(Rect::new(
            self.origin + 0.5 * (p + q),
            Rotation2d::IDENTITY,
            0.5 * extent,
        ))
    }
}

/// How far `e` reaches along x and along y, if it lies along either, as a level's floors and
/// walls do, or an upright capsule's segment in its frame: `None` if it lies along neither.
///
/// It lies along one if the lesser of its extents along them is zero: one comparison, as a
/// level's segments lie along either about evenly. LLVM split `e.x == 0.0 | e.y == 0.0` into a
/// branch on each, and so would it `||`, or an `if` on each, as [`Rect::along`] had, and the
/// first one missed on every other segment: a ball's `collides` against a segment took 8.7 ns,
/// to the formula's 1.3. The lesser is a select, without `f32::min`'s fixup for NaN.
#[cfg_attr(not(debug_assertions), inline(always))]
fn upright_extent(e: Vec2) -> Option<Vec2> {
    let extent = e.abs();
    let lesser = if extent.x < extent.y {
        extent.x
    } else {
        extent.y
    };
    (lesser == 0.0).then_some(extent)
}

/// A pair of shapes as a point that moves against a box rounded by a radius: the ball–box
/// formulas, at the point, with the sum of the radii. A ball or a point against a capsule, or a
/// ball against a segment, is its center against the capsule's box, or the segment as a box of
/// no width. A capsule against a box, a segment or a capsule turned the same way, as an upright
/// character against a level's walls, is `a`'s center against `b`'s box widened by `a`'s, as for
/// two boxes.
#[derive(Clone, Copy)]
pub(super) struct RoundedPair {
    point: Vec2,
    radius: f32,
    rect: Rect,
    /// Whether the point is `b`'s, and the box `a`'s: `b` moving at `-vel` is `a` moving at
    /// `vel`, with the normal out of the other shape.
    swapped: bool,
}

impl RoundedPair {
    /// The pair, if it is one of those: `None` for any other, as for a capsule against a box
    /// turned another way.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn of(a: &Form<'_>, b: &Form<'_>) -> Option<Self> {
        let pair = |point, radius, segment: &Segment, swapped| {
            Some(Self {
                point,
                radius,
                rect: segment.as_box(),
                swapped,
            })
        };
        match (a, b) {
            (Form::Ball(p, r), Form::Segment(segment)) => pair(*p, *r, segment, false),
            (Form::Segment(segment), Form::Ball(q, r)) => pair(*q, *r, segment, true),
            _ => pair_with_capsule(a, b),
        }
    }

    /// The pair `a` and `b`, with `a` grown by `skin`, if it is one of those, as
    /// `move_and_slide` grows it: a point grown by it is a ball, a ball and a capsule take it on
    /// their radius, and a box is a box rounded by it, as a capsule is its box rounded by its
    /// radius. `None` for any other pair, as for points, balls and boxes against each other.
    ///
    /// Its radius is the grown shapes', summed as [`of`](Self::of) sums them: built from the
    /// grown forms, the pair took a capsule's moves on a floor of tiles to 68 ns a tile, as each
    /// tile's box was copied into a form, and into the pair of grown forms, and read back.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn grown(a: &Form<'_>, b: &Form<'_>, skin: f32) -> Option<Self> {
        use Form::{Ball, Point, Rounded, Segment};
        let pair = |point, radius, rect, swapped| {
            Some(Self {
                point,
                radius,
                rect,
                swapped,
            })
        };
        // `c`'s center against `d` widened by `c`, if they turn alike, as `pair_with_capsule`
        // has it.
        let aligned = |c: &Rect, d: &Rect, radius| {
            (c.rot == d.rot).then(|| Self {
                point: c.center,
                radius,
                rect: d.widened(c.half),
                swapped: false,
            })
        };
        match (a, b) {
            (Point(p), Rounded(rect, r)) => pair(*p, skin + r, *rect, false),
            (Point(p), Segment(segment)) => pair(*p, skin, segment.as_box(), false),
            (Ball(p, s), Rounded(rect, r)) => pair(*p, (s + skin) + r, *rect, false),
            (Ball(p, r), Segment(segment)) => pair(*p, r + skin, segment.as_box(), false),
            (Form::Rect(c), Rounded(d, r)) => aligned(c, d, skin + r),
            (Form::Rect(c), Segment(segment)) => aligned(c, &segment.as_box(), skin),
            (Rounded(rect, r), Point(q)) => pair(*q, r + skin, *rect, true),
            (Rounded(rect, r), Ball(q, s)) => pair(*q, (r + skin) + s, *rect, true),
            (Rounded(c, r), Rounded(d, s)) => aligned(c, d, (r + skin) + s),
            (Rounded(c, r), Form::Rect(d)) => aligned(c, d, r + skin),
            (Rounded(c, r), Segment(segment)) => aligned(c, &segment.as_box(), r + skin),
            _ => None,
        }
    }

    /// Whether the shapes overlap (touching counts).
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn overlaps(&self) -> bool {
        ball_in_rect(self.point, self.radius, &self.rect)
    }

    /// How to part `a` from `b`, which it overlaps, by the shortest move: the unit normal out of
    /// `b`, and how far.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn penetration(&self) -> (Vec2, f32) {
        let (normal, depth) = ball_rect_penetration(self.point, self.radius, &self.rect);
        if self.swapped {
            (-normal, depth)
        } else {
            (normal, depth)
        }
    }

    /// How `a`, moving at `vel`, first touches `b` from now on.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn touch(&self, vel: Vec2) -> Option<Touch> {
        if self.swapped {
            ball_rect_touch(self.point, self.radius, &self.rect, -vel).map(Touch::swapped)
        } else {
            ball_rect_touch(self.point, self.radius, &self.rect, vel)
        }
    }

    /// When `a`, moving at `vel`, first touches `b` from now on, as [`touch`](Self::touch) finds
    /// it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn entry(&self, vel: Vec2) -> Option<f32> {
        let vel = if self.swapped { -vel } else { vel };
        ball_rect_entry(self.point, self.radius, &self.rect, vel)
    }

    /// When `a`, moving at `vel`, first touches `b` from now on, as [`touch`](Self::touch)
    /// finds it, and when it last does.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn entry_and_exit(&self, vel: Vec2) -> Option<(f32, f32)> {
        let vel = if self.swapped { -vel } else { vel };
        ball_rect_entry_and_exit(self.point, self.radius, &self.rect, vel)
    }
}

impl<'a> Form<'a> {
    /// The collider's form: a point, ball or box's by [`basic`](Self::basic), which is all a
    /// [basic](Shape::BASIC) shape's code has.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn of<S: Shape, T: Transformation2d>(c: &Collider<'a, S, T>) -> Self {
        let shape = c.shape.primitive();
        // The queries leave out the test of two boxes turned different ways by these.
        debug_assert!(
            S::BOX.0 || !matches!(shape, Primitive::Box2d(_)),
            "a shape that can't be a box is one"
        );
        debug_assert!(
            S::SEGMENT.0 || !matches!(shape, Primitive::Segment(_)),
            "a shape that can't be a segment is one"
        );
        debug_assert!(
            T::TURNS.0
                || (c.transformation.rotation_and_scale())
                    .is_none_or(|(rot, _)| rot == Rotation2d::IDENTITY),
            "a transformation that can't turn a shape turns it"
        );
        if const { S::BASIC.0 } {
            return Self::basic(shape, c.transformation);
        }
        if let Primitive::Point | Primitive::Ball(_) | Primitive::Box2d(_) = shape {
            return Self::basic(shape, c.transformation);
        }
        let Some((rot, scale)) = c.transformation.rotation_and_scale() else {
            return Form::Other;
        };
        let at = c.transformation.apply_to_origin();
        match shape {
            Primitive::Poly2d(poly) => {
                let local = poly.vertices();
                let vertices = if rot == Rotation2d::IDENTITY && scale == Vec2::ONE {
                    Cow::Borrowed(local)
                } else {
                    Cow::Owned(local.iter().map(|&p| rot * (scale * p)).collect())
                };
                Form::Polygon(Polygon {
                    origin: at,
                    vertices,
                })
            }
            Primitive::Segment(segment) => {
                let ends = [segment.a, segment.b];
                // As polygons do: turning by the identity multiplies by 0, which the compiler
                // can't leave out, as it isn't 0 for ∞.
                let ends = if rot == Rotation2d::IDENTITY && scale == Vec2::ONE {
                    ends
                } else {
                    ends.map(|p| rot * (scale * p))
                };
                Form::Segment(Segment { origin: at, ends })
            }
            // As a ball, a capsule stays one only if it is scaled the same along both axes.
            Primitive::Capsule(capsule) if scale.x.abs().to_bits() == scale.y.abs().to_bits() => {
                let (middle, e) = (0.5 * (capsule.a + capsule.b), capsule.b - capsule.a);
                let (center, e) = if rot == Rotation2d::IDENTITY && scale == Vec2::ONE {
                    (at + middle, e)
                } else {
                    (at + rot * (scale * middle), scale * e)
                };
                let radius = capsule.radius * scale.x.abs();
                // A capsule of one point is a ball, with the ball's formulas against every shape.
                // `==` is a branch for each component, but by one bitmask with whether it lies along
                // an axis, as 3D has it, two capsules' `toi` took 1.10 times as long.
                if e == Vec2::ZERO {
                    return Form::Ball(center, radius);
                }
                Form::Rounded(Rect::along(center, e, rot), radius)
            }
            _ => Form::Other,
        }
    }

    /// A box that doesn't turn and a segment along x or along y, if colliders `a` and `b` are, as
    /// a game's crates against a level's floors and walls: as two boxes turned the same way, in
    /// the order of `a` and `b`, the segment's the box of no width along it, by
    /// [`Segment::upright_box`]. `None` for any other pair.
    ///
    /// Each query takes them first, if [`can_be_box_and_segment`], by the basic pairs' formulas.
    /// By the polygons' test, out of line, a box's `collides` against a segment took 25.0 ns at
    /// `Vec2`, to the formula's 1.1, and its `toi` 59.2, to 2.1.
    ///
    /// It finds the box's form first, and the segment's only if the box doesn't turn: finding both
    /// first, it made a turned box's `collides` against a segment take 32.2 ns instead of 29.7.
    /// It matches the forms by reference: by value, the loop of `toi` built the box's center
    /// through the stack, and read it back with a load wider than the stores that wrote it.
    ///
    /// It finds no polygon's form, which under a turn collects its vertices, as a polygon held in
    /// a game's enum goes on to a copy of the cast that finds its form again: finding it here too,
    /// two hulls' `toi_and_exit` under a `Transform2d` took 1.10 times as long. It asks whether the shape is
    /// a polygon, not whether it is a box: asked so, a `Shape2d`'s point–box `cast` under a
    /// `Transform2d` took 1.04 times as long, with 137 more spills in the loop.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn upright_boxes<'b, S1, S2, T1, T2>(
        a: &Collider<'a, S1, T1>,
        b: &Collider<'b, S2, T2>,
    ) -> Option<(Rect, Rect)>
    where
        S1: Shape,
        S2: Shape,
        T1: Transformation2d,
        T2: Transformation2d,
    {
        if const { S1::BOX.0 }
            && !matches!(a.shape.primitive(), Primitive::Poly2d(_))
            && let Form::Rect(r) = &Form::of(a)
            && r.rot == Rotation2d::IDENTITY
        {
            return match &Form::of(b) {
                Form::Segment(s) => Some((*r, s.upright_box()?)),
                _ => None,
            };
        }
        if const { S2::BOX.0 }
            && !matches!(b.shape.primitive(), Primitive::Poly2d(_))
            && let Form::Rect(r) = &Form::of(b)
            && r.rot == Rotation2d::IDENTITY
        {
            return match &Form::of(a) {
                Form::Segment(s) => Some((s.upright_box()?, *r)),
                _ => None,
            };
        }
        None
    }

    /// The form of a point, a ball or a box, `shape`, placed by `transformation`: any other
    /// shape's is [`Other`](Form::Other).
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn basic<T: Transformation2d>(shape: Primitive<'_>, transformation: &T) -> Self {
        let at = transformation.apply_to_origin();
        if let Primitive::Point = shape {
            return Form::Point(at);
        }
        let Some((rot, scale)) = transformation.rotation_and_scale() else {
            return Form::Other;
        };
        match shape {
            // A ball stays a ball only if it is scaled the same along both axes. Compared as
            // bits, which is the same but for NaN, so that a scale that is one number, as
            // `Transform2d`'s, is known to be uniform without a check: a float compared with
            // itself isn't, as it could be NaN.
            Primitive::Ball(ball) if scale.x.abs().to_bits() == scale.y.abs().to_bits() => {
                Form::Ball(at, ball.radius * scale.x.abs())
            }
            // Mirroring a box leaves it as it was.
            Primitive::Box2d(b) => Form::Rect(Rect::new(at, rot, b.half_size * scale.abs())),
            _ => Form::Other,
        }
    }

    /// Whether both forms are a point's, a ball's or a box's, which the basic pairs' own
    /// formulas take.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn are_basic(a: &Self, b: &Self) -> bool {
        let basic = |form: &Self| matches!(form, Form::Point(_) | Form::Ball(..) | Form::Rect(_));
        basic(a) && basic(b)
    }

    /// The point that [`span`](Self::span) measures from, for a point, ball, box, polygon or
    /// segment.
    pub(super) fn anchor(&self) -> Vec2 {
        match self {
            Form::Point(p) | Form::Ball(p, _) => *p,
            Form::Rect(rect) => rect.center,
            Form::Polygon(Polygon { origin, .. }) | Form::Segment(Segment { origin, .. }) => {
                *origin
            }
            Form::Rounded(rect, _) => rect.center,
            Form::Other => unreachable!("not a point, ball, box, polygon, segment or capsule"),
        }
    }

    /// A polygon's or a segment's vertices, measured from its anchor: the polygons' test takes
    /// a segment as a polygon of two vertices, its ends. `None` for any other form.
    fn vertices(&self) -> Option<&[Vec2]> {
        match self {
            Form::Polygon(polygon) => Some(&polygon.vertices),
            Form::Segment(segment) => Some(&segment.ends),
            _ => None,
        }
    }

    /// The span of a point, ball, box, polygon or segment along `axis`, measured from its
    /// anchor.
    fn span(&self, axis: Vec2) -> (f32, f32) {
        match self {
            Form::Point(_) => (0.0, 0.0),
            Form::Ball(_, r) => {
                let reach = r * axis.length();
                (-reach, reach)
            }
            Form::Rect(rect) => {
                let reach = rect.reach(axis);
                (-reach, reach)
            }
            Form::Polygon(Polygon { vertices, .. }) => project(vertices, axis),
            Form::Segment(Segment { ends, .. }) => project(ends, axis),
            Form::Rounded(rect, r) => {
                let reach = rect.reach(axis) + r * axis.length();
                (-reach, reach)
            }
            Form::Other => unreachable!("not a point, ball, box, polygon, segment or capsule"),
        }
    }

    /// Calls `f` with each corner of a point, ball, box, polygon, segment or capsule, measured
    /// from its anchor: a ball's center, a polygon's or a segment's vertices, and the corners
    /// of a box, or of the box a capsule rounds, where they are at once.
    fn each_corner(&self, mut f: impl FnMut(Vec2)) {
        match self {
            Form::Point(_) | Form::Ball(..) => f(Vec2::ZERO),
            Form::Rect(rect) | Form::Rounded(rect, _) => rect.corners().into_iter().for_each(f),
            Form::Polygon(Polygon { vertices, .. }) => vertices.iter().copied().for_each(f),
            Form::Segment(Segment { ends, .. }) => ends.iter().copied().for_each(f),
            Form::Other => unreachable!("not a point, ball, box, polygon, segment or capsule"),
        }
    }

    /// Whether it is rounded by a radius: a ball or a capsule.
    fn is_rounded(&self) -> bool {
        matches!(self, Form::Ball(..) | Form::Rounded(..))
    }

    /// Whether its core, `collider`'s, can be curved: a game's own shape, or a ball or a capsule
    /// under a scale that isn't the same along every axis, which have no form and no radius.
    /// The other shapes' cores are polygons, whose contacts the ray cast finds exactly.
    pub(super) fn can_curve<S: Shape, T: Transformation2d>(
        &self,
        collider: &Collider<'_, S, T>,
    ) -> bool {
        use Primitive::{Box2d, Point, Poly2d, Segment};
        let polygon = matches!(collider.shape.primitive(), Point | Box2d(_) | Segment(_) | Poly2d(_));
        let curved = matches!(self, Form::Other) && !polygon;
        // A cast leaves its steps at a curve out of a pair's code by this.
        debug_assert!(
            !curved || can_curve::<S, T>(),
            "a core is curved, which its shape's and its transformation's types say can't be"
        );
        curved
    }

    /// Where its core is measured from in a cast through support functions, as `b`: its anchor,
    /// a ball's center, or where `collider` puts its origin.
    pub(super) fn origin<S: Shape, T: Transformation2d>(
        &self,
        collider: &Collider<'_, S, T>,
    ) -> Vec2 {
        match self {
            Form::Point(p) | Form::Ball(p, _) => *p,
            Form::Rect(rect) => rect.center,
            Form::Polygon(Polygon { origin, .. }) | Form::Segment(Segment { origin, .. }) => {
                *origin
            }
            Form::Rounded(rect, _) => rect.center,
            Form::Other => collider.transformation.apply_to_origin(),
        }
    }

    /// The support function of its core, with its [`origin`](Self::origin) at `place`: a ball is
    /// its center, and a capsule its segment, rounded by its radius, and any other shape is its own
    /// core.
    ///
    /// Each shape is measured from its own anchor first, so that it is as precise far from the
    /// world's origin as near it, and one without a form as [`own_support`] has it. `place` is a
    /// number, and not a closure of each caller's own around this one, so that a build has one copy
    /// for each pair of what takes it, whether `a` is where it is, or moved.
    pub(super) fn core<'s, S: Shape, T: Transformation2d>(
        &'s self,
        collider: &'s Collider<'_, S, T>,
        place: Vec2,
    ) -> impl Fn(Vec2) -> Vec2 + Copy + 's {
        // Of a shape without a form, and used only for such a shape.
        let other = own_support(collider);
        move |dir: Vec2| match self {
            Form::Point(_) | Form::Ball(..) => place,
            Form::Rect(rect) | Form::Rounded(rect, _) => {
                let [x, y] = rect.axes;
                let x = x * rect.half.x.copysign(dir.dot(x));
                let y = y * rect.half.y.copysign(dir.dot(y));
                place + x + y
            }
            Form::Polygon(polygon) => place + furthest(&polygon.vertices, dir),
            Form::Segment(segment) => place + furthest(&segment.ends, dir),
            Form::Other => place + other(dir),
        }
    }

    /// A box, a polygon or a segment moved by `shift`.
    fn moved(&self, shift: Vec2) -> Form<'_> {
        match self {
            Form::Rect(rect) => Form::Rect(rect.shifted(shift)),
            Form::Polygon(Polygon { origin, vertices }) => Form::Polygon(Polygon {
                origin: *origin + shift,
                vertices: Cow::Borrowed(vertices),
            }),
            Form::Segment(segment) => Form::Segment(Segment {
                origin: segment.origin + shift,
                ..*segment
            }),
            _ => unreachable!("not a box, a polygon or a segment"),
        }
    }

    /// How far a point, box, polygon or segment reaches from its anchor along x or along y, at
    /// most: for a box, no less than that.
    fn size(&self) -> f32 {
        match self {
            Form::Point(_) => 0.0,
            Form::Rect(rect) => rect.half.x + rect.half.y,
            Form::Polygon(Polygon { vertices, .. }) => size(vertices),
            Form::Segment(Segment { ends, .. }) => size(ends),
            _ => unreachable!("not a point, box, polygon or segment"),
        }
    }

    /// The segment that a point, box, polygon or segment is, if it is no thicker than `rounding`,
    /// and `None` if it is thicker: a box of no width, or a polygon of points on a line.
    fn as_segment(&self, rounding: f32) -> Option<Segment> {
        let (origin, ends) = match self {
            Form::Point(p) => (*p, [Vec2::ZERO; 2]),
            Form::Segment(segment) => return Some(*segment),
            Form::Rect(Rect {
                center, axes, half, ..
            }) => {
                if half.min_element() > rounding {
                    return None;
                }
                let [x, y] = [axes[0] * half.x, axes[1] * half.y];
                let end = if half.x > half.y { x } else { y };
                (*center, [-end, end])
            }
            Form::Polygon(Polygon { origin, vertices }) => {
                let on_a_line = |v: &[Vec2]| {
                    let (e, f) = (v[1] - v[0], v[2] - v[0]);
                    e.perp_dot(f).abs() <= rounding * (e.abs() + f.abs()).max_element()
                };
                if !vertices.windows(3).all(on_a_line) {
                    return None;
                }
                // The point of it furthest from one of them is an end.
                let furthest_from = |p: Vec2| {
                    let furthest = vertices
                        .iter()
                        .max_by(|q, r| q.distance_squared(p).total_cmp(&r.distance_squared(p)));
                    *furthest.expect("a polygon has vertices")
                };
                let end = furthest_from(vertices[0]);
                (*origin, [end, furthest_from(end)])
            }
            _ => unreachable!("not a point, box, polygon or segment"),
        };
        Some(Segment { origin, ends })
    }

    /// The side or corner of a point, box, polygon or segment that faces the unit vector `m`,
    /// measured from its anchor: where it spans along `across`, how far along `m` it is, and how
    /// far short of that a corner of it can be.
    fn facing(&self, m: Vec2, across: Vec2) -> (f32, f32, f32, f32) {
        match self {
            Form::Point(_) => (0.0, 0.0, 0.0, 0.0),
            Form::Rect(rect) => facing(&rect.corners(), m, across),
            Form::Polygon(Polygon { vertices, .. }) => facing(vertices, m, across),
            Form::Segment(Segment { ends, .. }) => facing(ends, m, across),
            Form::Ball(..) | Form::Rounded(..) | Form::Other => {
                unreachable!("not a point, box, polygon or segment")
            }
        }
    }
}

impl Rect {
    /// A box at `center`, turned by `rot`, of half size `half` along its own axes.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn new(center: Vec2, rot: Rotation2d, half: Vec2) -> Self {
        Self {
            center,
            rot,
            axes: [rot * Vec2::X, rot * Vec2::Y],
            half,
        }
    }

    /// The box of no width at `center`, along `e`, in `rot`'s frame: a segment of that length,
    /// as a capsule rounds it. Along an axis of `rot`'s frame, as an upright capsule's segment
    /// is, it is turned as `rot` is, so that it is turned as the boxes in that frame are, and
    /// otherwise as `e` points.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn along(center: Vec2, e: Vec2, rot: Rotation2d) -> Self {
        match upright_extent(e) {
            Some(extent) => Rect::new(center, rot, 0.5 * extent),
            None => Rect::pointing(center, rot * e),
        }
    }

    /// The box of no width at `center`, along `e`, turned as `e` points.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn pointing(center: Vec2, e: Vec2) -> Self {
        let length = e.length();
        let dir = e / length;
        let rot = Rotation2d::from_cos_sin(dir.x, dir.y);
        Rect::new(center, rot, Vec2::new(0.5 * length, 0.0))
    }

    /// How far the box reaches from its center along `axis`, times its length.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn reach(&self, axis: Vec2) -> f32 {
        let [x, y] = self.axes;
        self.half.x * axis.dot(x).abs() + self.half.y * axis.dot(y).abs()
    }

    /// Its corners, measured from its center.
    fn corners(&self) -> [Vec2; 4] {
        let [x, y] = [self.axes[0] * self.half.x, self.axes[1] * self.half.y];
        [x + y, y - x, -x - y, x - y]
    }

    /// The box moved by `shift`.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn shifted(&self, shift: Vec2) -> Rect {
        Rect {
            center: self.center + shift,
            ..*self
        }
    }

    /// The box widened by `by` along each of its own axes, at each end: a box with both half
    /// sizes.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn widened(&self, by: Vec2) -> Rect {
        Rect {
            half: self.half + by,
            ..*self
        }
    }

    /// The point `p` in the box's frame: from its center, turned with it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn local(&self, p: Vec2) -> Vec2 {
        let p = p - self.center;
        if self.rot == Rotation2d::IDENTITY {
            p
        } else {
            self.rot.inverse() * p
        }
    }

    /// A vector `v` in the box's frame, turned back into the world.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn in_world(&self, v: Vec2) -> Vec2 {
        if self.rot == Rotation2d::IDENTITY {
            v
        } else {
            self.rot * v
        }
    }

    /// The point `p` and the velocity `vel` in the box's frame: from its center, turned with
    /// it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn in_frame(&self, p: Vec2, vel: Vec2) -> (Vec2, Vec2) {
        let p = p - self.center;
        if self.rot == Rotation2d::IDENTITY {
            return (p, vel);
        }
        // Turning a velocity at rest could make one of its components count as moving.
        let vel = if is_at_rest(vel) { Vec2::ZERO } else { vel };
        let inverse = self.rot.inverse();
        (inverse * p, inverse * vel)
    }
}

/// When a point at `a` coincides with one at `b` while it moves at `vel`, over all of time: the
/// moment it passes through, `None` if it misses by more than rounding, or forever if it is at
/// rest on the other point.
#[inline]
fn point_point(a: Vec2, b: Vec2, vel: Vec2) -> Option<Span> {
    let p = a - b;
    if is_at_rest(vel) {
        return (p == Vec2::ZERO).then_some(Span::ALWAYS);
    }
    let (dir, speed) = direction_and_speed(vel);
    let along = p.dot(dir);
    let miss = p - dir * along;
    // Positions are only good to a unit in their last place, so a path straight through can
    // seem to miss by a few of them.
    (miss.length() <= 4.0 * f32::EPSILON * (a.length() + b.length())).then(|| {
        let t = -along / speed;
        Span {
            entry: t,
            exit: t,
            normal: -dir,
        }
    })
}

/// When segment `a`, moving at `vel`, overlaps segment `b`, over all of time, `x` and `y` being
/// their forms: by where one crosses the other, as [`segment_segment`] has it, but where that
/// has no answer, which the polygons' test has.
#[cfg_attr(not(debug_assertions), inline(always))]
fn crossing_span(a: &Segment, b: &Segment, x: &Form<'_>, y: &Form<'_>, vel: Vec2) -> Option<Span> {
    match segment_segment(a, b, vel) {
        Some(span) => span,
        None => separating_axes(x, y, vel),
    }
}

/// How a point at `p`, moving at `vel`, first touches `segment` from now on, and when it last
/// does, as `answer` of the two makes the query's answer, or `None` if never.
///
/// It touches it as it crosses the segment's line between its ends (touching counts), and leaves
/// it at once, out of the side it comes from. At rest, it is on it forever if it is on it as
/// [`Segment::holds`] has it, so that a cast at rest agrees with `collides`. Nearly along the
/// segment's line, and against a segment whose ends are the same point, it is
/// [`point_along_segment`]'s.
///
/// When it crosses the line is the formula a game writes for a ray: where
/// `p + vel t = a + (b - a) s`, crossed with `b - a`. Whether that is between the ends isn't by `s`,
/// a second quotient over the same number, but by which side of the path each end is on. Nearly
/// along the segment, `s` is one rounding over another, and a ray that had left the segment by its end
/// hit it long after. And where two walls share a corner, each finds the corner's side of the path by
/// the same numbers, so none goes between them, as 1 in 30 of those aimed at the corner did by `s`.
///
/// A segment has no width, so the polygons' test takes the moment twice, across its normal and
/// across X or Y, and where the two differ by rounding, as for a segment turned by a right angle that
/// rounds, it misses.
///
/// Whether a path crosses the segment, and whether ahead, are a toss-up for paths at random, so
/// it picks its answer by a select, as the formula does, between `answer`'s and none: with a
/// branch on each, a ray's `toi` took 17.1 ns, to the formula's 2.5.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_segment<R>(
    p: Vec2,
    segment: &Segment,
    vel: Vec2,
    answer: impl FnOnce(Touch, f32) -> R,
) -> Option<R> {
    let p = p - segment.origin;
    let ([a, b], e) = (segment.ends.map(|end| end - p), segment.vector());
    let (x, y) = (vel.x * e.y, vel.y * e.x);
    let cross = x - y;
    // By squares, so that one at rest, where both are 0, goes this way too, as NaN does.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(cross * cross > NEARLY_ALONG * (x * y)) {
        if is_at_rest(vel) {
            return on_segment(-a, e).then(|| answer(Touch::Overlapping, f32::INFINITY));
        }
        let span = point_along_segment(a, b, vel)?;
        return Touch::from_span(Some(span), vel).map(|touch| answer(touch, span.exit));
    }
    let time = a.perp_dot(e) / cross;
    // How far across the path each end is.
    let (c, d) = (vel.perp_dot(a), vel.perp_dot(b));
    let (least, most) = if c < d { (c, d) } else { (d, c) };
    // Each test as a bool of its own, as `&&` would branch on each.
    let hits = (time >= 0.0) & (least <= 0.0) & (most >= 0.0);
    // Out of the side it comes from, against `vel`.
    let normal = unit(e.perp() * cross.signum()).unwrap_or_else(|| against(vel));
    let crossed = answer(Touch::At { time, normal }, time);
    select_unpredictable(hits, Some(crossed), None)
}

/// The square of a thousandth: where the two products of `vel × e` are within that of each other, all
/// but a thousandth of each cancels, as where a path is nearly along a segment turned at random, and
/// [`point_segment`]'s time, which is over what is left, would be off by a thousand roundings or more.
const NEARLY_ALONG: f32 = 1e-6;

/// When a point at the origin, moving at `vel` nearly along the segment from `a` to `b`, or against
/// one whose ends are the same point, overlaps it, over all of time: see [`point_segment`]. Not at
/// rest.
///
/// It crosses the segment where it is as far along it as the ends are across the path from each
/// other, which is between them however the path's angle to it rounds. With both ends on its path, it
/// takes the polygons' test.
///
/// Out of line and cold, as it is hardly ever taken, and handed the ends, which go in registers:
/// handed the forms, the loop of a ray's `toi` stored them on every pass.
#[cold]
#[inline(never)]
fn point_along_segment(a: Vec2, b: Vec2, vel: Vec2) -> Option<Span> {
    let (c, d) = (vel.perp_dot(a), vel.perp_dot(b));
    if c.min(d) > 0.0 || c.max(d) < 0.0 {
        return None;
    }
    if c == d {
        let segment = Segment {
            origin: Vec2::ZERO,
            ends: [a, b],
        };
        return separating_axes(&Form::Point(Vec2::ZERO), &Form::Segment(segment), vel);
    }
    let (dir, speed) = direction_and_speed(vel);
    let time = (a + (b - a) * (c / (c - d))).dot(dir) / speed;
    Some(Span {
        entry: time,
        exit: time,
        normal: (b - a).perp() * (d - c).signum(),
    })
}

/// Whether the point `w` is on the segment from the origin to `e`, as computed: on its line, by
/// a cross product of zero, and between its ends, as in 3D. Most points are off its line, which
/// it answers first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn on_segment(w: Vec2, e: Vec2) -> bool {
    if w.perp_dot(e) != 0.0 {
        return false;
    }
    if e == Vec2::ZERO {
        return w == Vec2::ZERO;
    }
    let along = w.dot(e);
    0.0 <= along && along <= e.dot(e)
}

/// When segment `a`, moving at `vel`, overlaps segment `b`, over all of time, or `Some(None)` if it
/// never does. `None` at rest, and for two along the path's own line, which the polygons' test has.
///
/// The moves that put `a` onto `b` make a parallelogram, whose corners are the moves that put an end
/// of one on an end of the other, and the path through it enters by one side and leaves by another.
/// Where the segments are parallel, it is a segment itself, which the polygons' test misses where
/// rounding turns one of them, as it does a point and a segment.
///
/// Each corner's place is worked out once, for the two sides that meet there, as a [point and a
/// segment](point_segment) go by each end's: the path crosses two sides or none, and each between its
/// corners. Worked out for each side apart, a path that entered near a corner crossed the one side
/// alone, and had the other segment's normal, and along a side, it crossed that anywhere. The path
/// from `a`'s anchor to `b`'s is shared by the four as well, so that they are of one line within a
/// rounding of the path, however far away it starts.
#[inline]
fn segment_segment(a: &Segment, b: &Segment, vel: Vec2) -> Option<Option<Span>> {
    if is_at_rest(vel) {
        return None;
    }
    let (dir, speed) = direction_and_speed(vel);
    let offset = b.origin - a.origin;
    let (along, across) = (dir.dot(offset), dir.perp_dot(offset));
    let ([p, q], [r, s]) = (a.ends, b.ends);
    // Around it in order, how far along the path each corner is, from `offset`, and across it.
    let corners = [r - p, r - q, s - q, s - p].map(|to| (dir.dot(to), across + dir.perp_dot(to)));
    let (e, f) = (q - p, s - r);
    let sides = [-e, f, e, -f];
    let least = (corners.iter()).fold(f32::INFINITY, |least, &(_, c)| least.min(c));
    // Whether a corner is past the path, on the one side of it. Touching counts, so one on the path is
    // past it where no other is.
    let past = |c: f32| c < 0.0 || (c == 0.0 && least == 0.0);
    let (mut into, mut out) = (None, None);
    for (i, side) in sides.into_iter().enumerate() {
        let ((u, c), (v, d)) = (corners[i], corners[(i + 1) % 4]);
        if past(c) != past(d) {
            let at = u + (v - u) * (c / (c - d));
            // Out of the side that `dir` comes from.
            let crossing = Some((at, side.perp() * (d - c).signum()));
            *(if past(d) { &mut into } else { &mut out }) = crossing;
        }
    }
    let (Some(into), Some(out)) = (into, out) else {
        let on_the_path = corners.iter().all(|&(_, c)| c == 0.0);
        return if on_the_path { None } else { Some(None) };
    };
    // Around it the one way, the path enters by the side that goes past it.
    let normal = if e.perp_dot(f) < 0.0 { into.1 } else { out.1 };
    Some(Some(Span {
        entry: (into.0.min(out.0) + along) / speed,
        exit: (into.0.max(out.0) + along) / speed,
        normal,
    }))
}

/// How a point at `p`, relative to the center of a ball of `radius`, first touches it from now
/// on, while it moves at `vel`.
///
/// It is in the ball while `|p + vel t|² <= radius²`, and the smaller root of that quadratic
/// is when it enters.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_touch(p: Vec2, radius: f32, vel: Vec2) -> Option<Touch> {
    let c = p.length_squared() - radius * radius;
    if c <= 0.0 {
        return Some(Touch::Overlapping);
    }
    let (time, _) = point_ball_times(p, c, radius, vel)?;
    // Where it enters, out from the center.
    let normal = match length_and_direction(p + vel * time) {
        Some((_, normal)) => normal,
        None => against(vel),
    };
    Some(Touch::At { time, normal })
}

/// When a point at `p`, relative to the center of a ball of `radius`, first touches it from now
/// on, while it moves at `vel`, as [`point_ball_touch`] finds it, and when it last does.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_entry_and_exit(p: Vec2, radius: f32, vel: Vec2) -> Option<(f32, f32)> {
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
fn point_ball_times(p: Vec2, c: f32, radius: f32, vel: Vec2) -> Option<(f32, f32)> {
    let speed_squared = vel.length_squared();
    if !speed_squared.is_normal() {
        return point_ball_times_scaled(p, c, radius, vel);
    }
    chord_times(p, c, radius, vel, speed_squared)
}

/// [`point_ball_times`] at a speed whose square isn't a normal number: too slow or too fast,
/// so in units of its largest component, or at rest. It is inlined, though it is hardly ever
/// taken, as the module's documentation says.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_times_scaled(p: Vec2, c: f32, radius: f32, vel: Vec2) -> Option<(f32, f32)> {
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
/// It branches once, on whether a path from outside misses the ball, and picks the rest by
/// selects, as in 3D.
#[cfg_attr(not(debug_assertions), inline(always))]
fn chord_times(p: Vec2, c: f32, radius: f32, vel: Vec2, speed_squared: f32) -> Option<(f32, f32)> {
    let half_chord_squared = half_chord_squared(p, radius, vel, speed_squared);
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
    let entry = c.max(0.0) / far;
    let entry = if entry < exit { entry } else { exit };
    // From outside, moving away from the center, or across, it never gets nearer. `c <= 0.0` is
    // the caller's own test, if it has one, so that the compiler knows its answer.
    let ahead = (c <= 0.0) | (along < 0.0);
    select_unpredictable(
        ahead,
        Some((entry, exit)),
        None,
    )
}

/// When a point at `p`, relative to the center of a ball of `radius`, last touches it, while
/// it moves at `vel`, if its path goes through it from now on: the larger root of
/// [`point_ball_times`], without its tests of whether the path goes through and is ahead, as
/// the caller knows. A path that misses by rounding gives NaN. Not at rest.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_exit(p: Vec2, radius: f32, vel: Vec2) -> f32 {
    let exit = |vel: Vec2, speed_squared: f32| {
        let half_chord_squared = half_chord_squared(p, radius, vel, speed_squared);
        (half_chord_squared.sqrt() - p.dot(vel)) / speed_squared
    };
    let speed_squared = vel.length_squared();
    if !speed_squared.is_normal() {
        // In units of its largest component, as in `point_ball_times_scaled`.
        let largest = vel.abs().max_element();
        let vel = vel / largest;
        return exit(vel, vel.length_squared()) / largest;
    }
    exit(vel, speed_squared)
}

/// The square of the half chord that the path of a point at `p` cuts through a ball of
/// `radius` at the origin, while it moves at `vel`, times `speed_squared`, the square of its
/// speed: negative if it misses.
///
/// The distance by which the path misses the center is from the cross product, which stays
/// precise however far away the point starts.
#[cfg_attr(not(debug_assertions), inline(always))]
fn half_chord_squared(p: Vec2, radius: f32, vel: Vec2, speed_squared: f32) -> f32 {
    let miss = p.perp_dot(vel);
    speed_squared * (radius * radius) - miss * miss
}

/// When a point at `p`, moving at `vel`, first touches the box at the origin with half size
/// `half`, from now on (touching counts): the time, 0 if it is in the box already, and the
/// normal out of the side it enters through then. `None` if never.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_aabb_entry(p: Vec2, half: Vec2, vel: Vec2) -> Option<(f32, Vec2)> {
    let (near, far) = slab_times(p, half, vel);
    let (entry, exit) = (near.max_element(), far.min_element());
    if entry > exit {
        return None;
    }
    // Out of the side it enters through, against its velocity.
    let out = -Vec2::ONE.copysign(vel);
    let normal = if near.x >= near.y {
        Vec2::new(out.x, 0.0)
    } else {
        Vec2::new(0.0, out.y)
    };
    Some((entry, normal))
}

/// When a point at `p`, moving at `vel`, first touches the box at the origin with half size
/// `half`, from now on, as [`point_aabb_entry`] finds it, and when it last does: `f32::MAX` if
/// it never leaves, as at rest, which [`unbounded`] makes ∞. `None` if never.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_aabb_entry_and_exit(p: Vec2, half: Vec2, vel: Vec2) -> Option<(f32, f32)> {
    let (near, far) = slab_times(p, half, vel);
    let (entry, exit) = (near.max_element(), far.min_element());
    (entry <= exit).then_some((entry, exit))
}

/// An exit of `f32::MAX`, where no side bounds it, as ∞: it never leaves.
///
/// Only for the answer. Worked out before a test of where the exit is, the test waited for it,
/// and 2D ball–box `toi_and_exit` took 0.5 ns more.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn unbounded(exit: f32) -> f32 {
    if exit < f32::MAX { exit } else { f32::INFINITY }
}

/// When a point at `p`, moving at `vel`, is between the two sides of each axis of the box at
/// the origin with half size `half`, from now on: from when to when, along each axis,
/// `f32::MAX` where no side bounds it.
///
/// It is the slab test, read from now on: the point is in the box while it is between the
/// two sides of each axis, and it reaches first the side it moves towards. Along an axis it
/// doesn't move along, the reciprocal of its velocity is infinite, and so is the time to each
/// side, but where it starts on a side, 0 × ∞ is NaN, which is skipped: it touches that side
/// all along. Which side is which goes by the velocity's sign, zeros too, with no branch:
/// random signs would mispredict one. It is the sign of the velocity itself, which is its
/// reciprocal's, so that the sides don't wait for the division.
///
/// [`at_least`] and [`at_most`] skip the NaN in an instruction or two, for both axes at once.
/// `f32::max` and `f32::min` skip it too, but where either side can be NaN, each takes five on
/// x86, for one axis.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn slab_times(p: Vec2, half: Vec2, vel: Vec2) -> (Vec2, Vec2) {
    let inv = vel.recip();
    let side = half.copysign(vel);
    let (near, far) = ((-side - p) * inv, (side - p) * inv);
    // From now on, and NaN skipped. At rest outside the box, every time is infinite: `f32::MAX`
    // keeps the entry from fitting before the exit.
    (
        at_least(near, Vec2::ZERO),
        at_most(far, Vec2::splat(f32::MAX)),
    )
}

/// The later of the times `t` and `then`, which isn't NaN: `then` if `t` is.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn later(then: f32, t: f32) -> f32 {
    if t > then { t } else { then }
}

/// `v`, or `floor` along each axis where `v` is less or NaN.
#[cfg_attr(not(debug_assertions), inline(always))]
fn at_least(v: Vec2, floor: Vec2) -> Vec2 {
    let at_least = |v: f32, floor: f32| if v > floor { v } else { floor };
    Vec2::new(at_least(v.x, floor.x), at_least(v.y, floor.y))
}

/// `v`, or `ceiling` along each axis where `v` is greater or NaN.
#[cfg_attr(not(debug_assertions), inline(always))]
fn at_most(v: Vec2, ceiling: Vec2) -> Vec2 {
    let at_most = |v: f32, ceiling: f32| if v < ceiling { v } else { ceiling };
    Vec2::new(at_most(v.x, ceiling.x), at_most(v.y, ceiling.y))
}

/// How a point at `p`, moving at `vel`, first touches a box turned as `rect` is, at its center,
/// with half size `half`, from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_touch(p: Vec2, half: Vec2, rect: &Rect, vel: Vec2) -> Option<Touch> {
    let (p, vel) = rect.in_frame(p, vel);
    let (time, normal) = point_aabb_entry(p, half, vel)?;
    // The time is never NaN or -0, so this is `time != 0.0`, which took `toi` two more
    // instructions, to turn -0 into 0.
    Some(if time > 0.0 {
        Touch::At {
            time,
            normal: rect.in_world(normal),
        }
    } else {
        Touch::Overlapping
    })
}

/// When a point at `p`, moving at `vel`, first touches a box turned as `rect` is, at its
/// center, with half size `half`, from now on, as [`aligned_touch`] finds it, and when it last
/// does.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_entry_and_exit(p: Vec2, half: Vec2, rect: &Rect, vel: Vec2) -> Option<(f32, f32)> {
    let (p, vel) = rect.in_frame(p, vel);
    let (entry, exit) = point_aabb_entry_and_exit(p, half, vel)?;
    Some((entry, unbounded(exit)))
}

/// How a ball at `center`, moving at `vel`, first touches `rect` from now on.
///
/// Its center is then within `radius` of the box. That rounded box is the box widened by
/// `radius`, except in the four squares at its corners, where only a quarter disk around the
/// box's corner is in it. The center enters the widened box first, and if that is in a corner
/// square, it enters the rounded box through the corner's disk, or not at all: it leaves the
/// square for a side only through the disk.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ball_rect_touch(center: Vec2, radius: f32, rect: &Rect, vel: Vec2) -> Option<Touch> {
    let half = rect.half;
    let (p, vel) = rect.in_frame(center, vel);
    // As `collides` has it, so that casts at rest agree with it.
    if in_rounded_aabb(p, half, radius) {
        return Some(Touch::Overlapping);
    }
    let (time, normal) = point_aabb_entry(p, half + radius, vel)?;
    let q = p + vel * time;
    if q.x.abs() > half.x && q.y.abs() > half.y {
        let touch = point_ball_touch(p - half.copysign(q), radius, vel)?;
        return Some(touch.in_world(rect));
    }
    // Along a side, it is in the widened box at time 0 only by rounding: at rest, apart, as
    // `collides` finds it. Moving, it is on that side, and has entered along both axes at 0, so
    // the normal goes by which it is outside the box along: by the entry, a ball on a floor, where
    // a cast left it, hit a wall.
    let normal = if time == 0.0 {
        if is_at_rest(vel) {
            return None;
        }
        let out = Vec2::ONE.copysign(p);
        if p.x.abs() > half.x {
            Vec2::new(out.x, 0.0)
        } else {
            Vec2::new(0.0, out.y)
        }
    } else {
        normal
    };
    Some(Touch::At {
        time,
        normal: rect.in_world(normal),
    })
}

/// When a ball at `center`, moving at `vel`, first touches `rect` from now on, as
/// [`ball_rect_touch`] finds it.
///
/// A ball in the rounded box already touches it at 0, by a select: [`ball_rect_touch`] branches
/// first on whether it is in it, as its normal needs, and a ball and a box, or a capsule and a
/// box, overlap in about two of the benchmarks' pairs in five. Moving, a ball in it has entered
/// the widened box at 0, so only the corners' disks need the test, which a ball in one skips.
/// So a capsule's `toi` against a box or a capsule, and a ball's against a capsule, take 0.81 to
/// 0.86 times as long as by [`ball_rect_touch`]: a capsule's against a box 13.3 ns at `Vec2`, to
/// the formula's 10.2.
/// [`ball_rect_entry_and_exit`] took as long by the same select.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ball_rect_entry(center: Vec2, radius: f32, rect: &Rect, vel: Vec2) -> Option<f32> {
    let half = rect.half;
    let (p, vel) = rect.in_frame(center, vel);
    // As `collides` has it, so that casts at rest agree with it.
    let inside = in_rounded_aabb(p, half, radius);
    if is_at_rest(vel) {
        return inside.then_some(0.0);
    }
    let Some((entry, _)) = point_aabb_entry(p, half + radius, vel) else {
        // In the rounded box only by rounding, on its side.
        return inside.then_some(0.0);
    };
    let q = p + vel * entry;
    if !inside & (q.x.abs() > half.x) & (q.y.abs() > half.y) {
        return Some(point_ball_entry_and_exit(p - half.copysign(q), radius, vel)?.0);
    }
    Some(select_unpredictable(inside, 0.0, entry))
}

/// When a ball at `center`, moving at `vel`, first touches `rect` from now on, as
/// [`ball_rect_touch`] finds it, and when it last does.
///
/// Its center leaves the rounded box as it enters it, the other way round: where it leaves the
/// box widened by `radius`, unless that is in a corner square, where it leaves through the
/// corner's disk.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ball_rect_entry_and_exit(
    center: Vec2,
    radius: f32,
    rect: &Rect,
    vel: Vec2,
) -> Option<(f32, f32)> {
    let half = rect.half;
    let (p, vel) = rect.in_frame(center, vel);
    // As `collides` has it, so that casts at rest agree with it.
    let inside = in_rounded_aabb(p, half, radius);
    let Some((entry, exit)) = point_aabb_entry_and_exit(p, half + radius, vel) else {
        // In the rounded box only by rounding, on its side: leaving at once, unless at rest.
        let exit = if is_at_rest(vel) { f32::INFINITY } else { 0.0 };
        return inside.then_some((0.0, exit));
    };
    // From `p`, the center of the disk at the corner of the square that `q` is in, if any.
    let corner = |q: Vec2| (q.x.abs() > half.x && q.y.abs() > half.y).then(|| p - half.copysign(q));
    let entry = if inside {
        0.0
    } else if let Some(p) = corner(p + vel * entry) {
        point_ball_entry_and_exit(p, radius, vel)?.0
    } else if entry == 0.0 && is_at_rest(vel) {
        // Along a side, it is in the widened box at time 0 only by rounding: at rest, apart, as
        // `collides` finds it.
        return None;
    } else {
        entry
    };
    let exit = match corner(p + vel * exit) {
        // Its path goes through the disk, as it enters the rounded box. Rounding can make it
        // miss a graze, which enters and exits at once, and gives NaN.
        // Unless it never leaves, as at rest.
        Some(p) if exit < f32::MAX => point_ball_exit(p, radius, vel),
        _ => unbounded(exit),
    };
    Some((entry, later(entry, exit)))
}

/// When `a`, moving at `vel`, overlaps `b`, over all of time, by the separating axis theorem.
/// Each is a point, box, polygon or segment.
///
/// Two convex shapes overlap while their spans overlap along every axis that could separate
/// them: for these, the normals of their edges. Against a polygon or a segment, X and Y are
/// tested too, so that a segment, or a polygon with fewer than three vertices, is the segment or
/// point it looks like, not a line or the whole plane. An axis that isn't needed never changes
/// the answer, and nothing here depends on which way round a polygon goes or on how long the
/// axes are.
///
/// Two flat shapes touch for no time as they pass through each other, and the slabs of two axes
/// square on to both have that moment a rounding apart: where they leave none, [`flat_crossing`]
/// has it.
fn separating_axes(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Span> {
    // At rest is at rest along every axis, however long.
    let vel = if is_at_rest(vel) { Vec2::ZERO } else { vel };
    // Measured from `b`'s anchor, so that the spans stay as precise as the shapes far from
    // the origin.
    let offset = a.anchor() - b.anchor();
    let mut span = Span::ALWAYS;
    let meet = each_axis(a, b, |axis| {
        let (lo, hi) = overlap(a, b, offset, axis);
        let speed = vel.dot(axis);
        let (axis_entry, axis_exit) = slab(lo, hi, speed)?;
        if axis_entry > span.entry {
            span.entry = axis_entry;
            // `a` enters through the side of the slab it moves away from.
            span.normal = if speed > 0.0 { -axis } else { axis };
        }
        span.exit = span.exit.min(axis_exit);
        (span.entry <= span.exit).then_some(())
    });
    if meet.is_none() {
        return flat_crossing(a, b, vel);
    }
    Some(span)
}

/// A few roundings of a number, as a fraction of it.
pub(super) const ROUNDINGS: f32 = 8.0 * f32::EPSILON;

/// When `a` and `b`, each a point, box, polygon or segment, pass through each other, over all of
/// time, with `a` moving at `vel`, if both are flat but for a few roundings of how far they are from
/// each other and reach: as the segments that they are, by [`segment_segment`]. `None` if either has
/// a thickness, as if they miss each other.
fn flat_crossing(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> Option<Span> {
    let offset = (a.anchor() - b.anchor()).abs().max_element();
    let rounding = ROUNDINGS * (offset + a.size() + b.size());
    segment_segment(&a.as_segment(rounding)?, &b.as_segment(rounding)?, vel)?
}

/// [`flat_crossing`] for two boxes turned different ways, as
/// [`turned_boxes`] has them.
///
/// By value, so that the boxes aren't in memory on every pass of a loop that never comes here.
#[cold]
#[inline(never)]
pub(super) fn flat_boxes_crossing(a: Rect, b: Rect, vel: Vec2) -> Option<Span> {
    flat_crossing(&Form::Rect(a), &Form::Rect(b), vel)
}

/// The axes that could separate `a` from `b`, each a point, box, polygon or segment, or a ball
/// against a polygon or a segment, handed to `along` until it gives `None`, which it then gives
/// too.
///
/// For these, they are the normals of their edges. Against a polygon or a segment, X and Y are
/// tested too, so that a segment, or a polygon with fewer than three vertices, is the segment or
/// point it looks like, not a line or the whole plane. A ball has no edges, but a polygon or a
/// segment it doesn't overlap is apart from it across an edge or along the line from its center
/// to the nearest vertex.
///
/// That holds only where they are, not along a cast, as a ball moving past a polygon could
/// first touch it at any vertex: a ball's casts against a polygon or a segment go through
/// support functions.
#[inline]
pub(super) fn each_axis(
    a: &Form<'_>,
    b: &Form<'_>,
    mut along: impl FnMut(Vec2) -> Option<()>,
) -> Option<()> {
    let mut x_and_y = false;
    for shape in [a, b] {
        match shape {
            Form::Rect(rect) | Form::Rounded(rect, _) if rect.rot == Rotation2d::IDENTITY => {
                x_and_y = true;
            }
            Form::Rect(rect) | Form::Rounded(rect, _) => {
                along(rect.axes[0])?;
                along(rect.axes[1])?;
            }
            _ => {
                if let Some(vertices) = shape.vertices() {
                    x_and_y = true;
                    for axis in edge_normals(vertices) {
                        along(axis)?;
                    }
                }
            }
        }
    }
    if x_and_y {
        along(Vec2::X)?;
        along(Vec2::Y)?;
    }
    if a.is_rounded() || b.is_rounded() {
        along(nearest_corners(a, b))?;
    }
    Some(())
}

/// From the corner of `a` nearest to one of `b`'s, to that one: see [`Form::each_corner`].
fn nearest_corners(a: &Form<'_>, b: &Form<'_>) -> Vec2 {
    let offset = a.anchor() - b.anchor();
    let mut nearest = (f32::INFINITY, Vec2::ZERO);
    a.each_corner(|p| {
        let p = p + offset;
        b.each_corner(|q| {
            let d = q - p;
            if d.length_squared() < nearest.0 {
                nearest = (d.length_squared(), d);
            }
        });
    });
    nearest.1
}

/// How far along `axis`, times its length, `a` can move from where it is and still overlap
/// `b`: from `lo` to `hi`. `offset` is from `b`'s anchor to `a`'s.
#[inline]
pub(super) fn overlap(a: &Form<'_>, b: &Form<'_>, offset: Vec2, axis: Vec2) -> (f32, f32) {
    let (min_a, max_a) = a.span(axis);
    let (min_b, max_b) = b.span(axis);
    let d = offset.dot(axis);
    (min_b - max_a - d, max_b - min_a - d)
}

/// When something moving at `vel` along one axis is within `lo..=hi` of where it starts: from
/// when to when (unbounded in both directions if it doesn't move), or `None` if never.
///
/// A velocity too small for its reciprocal to be finite (zero of either sign, or subnormal)
/// counts as not moving: the slab method would otherwise multiply 0 by infinity where the
/// motion starts exactly on `lo` or `hi`.
#[inline]
fn slab(lo: f32, hi: f32, vel: f32) -> Option<(f32, f32)> {
    let inv_vel = 1.0 / vel;
    if !inv_vel.is_finite() {
        return (lo <= 0.0 && 0.0 <= hi).then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    let (a, b) = (lo * inv_vel, hi * inv_vel);
    if a <= b { Some((a, b)) } else { Some((b, a)) }
}

/// A normal to each edge of the polygon through `vertices`, not normalized: one for a segment,
/// whose two edges are the same.
fn edge_normals(vertices: &[Vec2]) -> impl Iterator<Item = Vec2> + '_ {
    let next = vertices.iter().skip(1).chain(vertices.first());
    let edges = if vertices.len() == 2 {
        1
    } else {
        vertices.len()
    };
    let edges = vertices.iter().zip(next).take(edges);
    edges.map(|(&p, &q)| (q - p).perp())
}

/// How far short of the furthest along a direction a polygon's vertex, or a turned box's corner,
/// is still part of the side or corner that faces it, as a fraction of the shape's size.
pub(super) const FACING_TOLERANCE: f32 = 1e-5;

/// The side or corner of the polygon through `vertices` that faces the unit vector `m`: where
/// it spans along `across`, how far along `m` it is, and how far short of that a vertex of it can
/// be.
///
/// A vertex within rounding of the furthest along `m` is part of it, so that a side square on
/// to `m` counts whole. Any point of the side or corner, as found, is within that of the
/// polygon.
fn facing(vertices: &[Vec2], m: Vec2, across: Vec2) -> (f32, f32, f32, f32) {
    let level = vertices
        .iter()
        .map(|p| p.dot(m))
        .fold(f32::NEG_INFINITY, f32::max);
    let tolerance = FACING_TOLERANCE * size(vertices);
    let (lo, hi) = vertices
        .iter()
        .filter(|p| p.dot(m) >= level - tolerance)
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
            let d = p.dot(across);
            (lo.min(d), hi.max(d))
        });
    (lo, hi, level, tolerance)
}

/// How far `vertices` reach from where they are measured along x or along y, at most.
fn size(vertices: &[Vec2]) -> f32 {
    vertices
        .iter()
        .map(|p| p.abs().max_element())
        .fold(0.0, f32::max)
}

/// The vertex of `vertices` furthest along `dir`.
fn furthest(vertices: &[Vec2], dir: Vec2) -> Vec2 {
    let furthest = vertices
        .iter()
        .max_by(|p, q| p.dot(dir).total_cmp(&q.dot(dir)));
    *furthest.expect("a polygon has vertices")
}

/// The span of `vertices` along `axis`.
fn project(vertices: &[Vec2], axis: Vec2) -> (f32, f32) {
    vertices
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
            let d = p.dot(axis);
            (lo.min(d), hi.max(d))
        })
}

/// [`RoundedPair::of`], for a pair with a capsule: `None` for any other pair.
///
/// [`touch`] and [`entry_and_exit`] take a ball against a segment in arms of their own, and a
/// capsule's pair by this. Until #82, the basic pairs took the same matches, and how this was
/// written moved their loops: with both in one match, LLVM laid out the loop of 2D ball–box
/// `cast` under `Transform2d` otherwise, though it takes neither, and it took 23.5 ns instead
/// of 23.1, as with this a method of `RoundedPair`, or a function of another name. They have a
/// path of their own since, with none of this: renaming it left their loops as they were. The
/// casts take a capsule's pairs by this before the matches, by [`with_capsule`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn pair_with_capsule(a: &Form<'_>, b: &Form<'_>) -> Option<RoundedPair> {
    use Form::{Ball, Point, Rounded};
    let pair = |point, radius, rect, swapped| {
        Some(RoundedPair {
            point,
            radius,
            rect,
            swapped,
        })
    };
    // `c`'s center against `d` widened by `c`, if they turn alike.
    let aligned = |c: &Rect, d: &Rect, radius| {
        (c.rot == d.rot).then(|| RoundedPair {
            point: c.center,
            radius,
            rect: d.widened(c.half),
            swapped: false,
        })
    };
    match (a, b) {
        (Point(p), Rounded(rect, r)) => pair(*p, *r, *rect, false),
        (Ball(p, s), Rounded(rect, r)) => pair(*p, s + r, *rect, false),
        (Rounded(rect, r), Point(q)) => pair(*q, *r, *rect, true),
        (Rounded(rect, r), Ball(q, s)) => pair(*q, r + s, *rect, true),
        (Rounded(c, r), Rounded(d, s)) => aligned(c, d, r + s),
        (Rounded(c, r), Form::Rect(d)) | (Form::Rect(c), Rounded(d, r)) => aligned(c, d, *r),
        (Rounded(c, r), Form::Segment(segment)) => aligned(c, &segment.as_box(), *r),
        (Form::Segment(segment), Rounded(d, r)) => aligned(&segment.as_box(), d, *r),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::Cores;
    use crate::prelude::*;

    /// A shape of the game's own, by its support function alone.
    struct Own;

    impl Shape for Own {
        fn support(&self, _: Vec2) -> Vec2 {
            Vec2::ZERO
        }
    }

    /// A transformation of the game's own, which keeps every default.
    struct At(Vec2);

    impl Transformation2d for At {
        fn apply_to_origin(&self) -> Vec2 {
            self.0
        }

        fn apply(&self, point: Vec2) -> Vec2 {
            point + self.0
        }

        fn support_direction(&self, dir: Vec2) -> Vec2 {
            dir
        }
    }

    /// Whether a pair's types say that a core can be curved: its cast holds the steps at a curve
    /// only then.
    const fn curves<S1: Shape, S2: Shape, T1: Transformation2d, T2: Transformation2d>() -> bool {
        <(S1, S2, T1, T2) as Cores>::CAN_CURVE
    }

    #[test]
    fn the_built_in_shapes_cannot_curve_under_the_built_in_transformations() {
        assert!(!curves::<Ball, Capsule, Vec2, Transform2d>());
        assert!(!curves::<Capsule, Ball, ScaleTranslate2d, Vec2>());
        assert!(!curves::<Shape2d, Shape2d, Transform2d, Transform2d>());
        assert!(!curves::<Poly2d, Segment, Transform2d, ScaleTranslate2d>());
    }

    #[test]
    fn a_shape_that_is_never_curved_cannot_curve_under_any_transformation() {
        assert!(!curves::<Point, Box2d, At, At>());
        assert!(!curves::<Segment, Poly2d, At, At>());
    }

    #[test]
    fn a_shape_of_the_games_own_can_curve_wherever_it_is() {
        assert!(curves::<Own, Point, Vec2, Vec2>());
        assert!(curves::<Point, Own, Vec2, Vec2>());
        assert!(curves::<Own, Own, Transform2d, ScaleTranslate2d>());
    }

    #[test]
    fn a_ball_or_a_capsule_can_curve_under_a_transformation_of_the_games_own() {
        assert!(curves::<Ball, Point, At, Vec2>());
        assert!(curves::<Point, Capsule, Vec2, At>());
        assert!(curves::<Shape2d, Point, At, Vec2>());
        assert!(!curves::<Point, Ball, At, Vec2>());
    }

    #[cfg(feature = "bevy")]
    #[test]
    fn a_ball_or_a_capsule_can_curve_under_bevys_transform() {
        use bevy::prelude::Transform;
        assert!(curves::<Ball, Point, Transform, Vec2>());
        assert!(curves::<Box2d, Shape2d, Vec2, Transform>());
        assert!(!curves::<Box2d, Poly2d, Transform, Transform>());
    }
}
