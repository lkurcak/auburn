//! Whether two colliders overlap, and the shortest move that parts them:
//! [`Collider::collides`] and [`Collider::penetrates`] between any two colliders, whatever their
//! shapes and transformations.
//!
//! Built-in shapes that their transformations keep as they are (see [`Shape::primitive`] and
//! [`Transformation2d::rotation_and_scale`]) have exact formulas: points, balls, boxes,
//! polygons, segments and capsules against each other. A capsule against a shape turned another
//! way, or a polygon, takes the separating axis test with each span widened by the radii, and
//! one more axis, between the nearest corners of the two shapes' cores, where they meet on
//! their rounded ends. Every other pair goes through GJK, and EPA for the way out, on the
//! colliders' support functions, measured from `b`'s origin.
//!
//! `collides` and `penetrates` are `#[inline]`, as the methods that call them are, so that a
//! generic instance is in every codegen unit that calls it, and the match on the pair's forms,
//! with the ways out that it picks for the basic pairs, is `#[inline(always)]`. A call left in
//! the caller hides which pair it is, so every other pair's code stays, and it hands its answer
//! back through memory: a caller that reads it with a load wider than the callee's stores
//! stalls, for about 5 ns.
//!
//! Points, balls and boxes against each other go by matches of their own, [`basic_overlaps`]
//! and [`basic_way_out`], which `collides` and `penetrates` pick by an `if` on
//! [`Shape::BASIC`], so that those pairs' code has none of the other pairs'. The matches for
//! the other pairs, [`overlaps`] and [`shortest_move`], hand those pairs to them, take a
//! capsule's pairs and a ball against a segment by [`RoundedPair`], inlined, but for whether a
//! ball overlaps a segment, which takes the segment's box by [`Segment::by_box`], a point against
//! a segment by whether it is on it, inlined too, and the rest of the polygons' and segments' by
//! the separating axis test, out of line. Two points, balls or boxes that a [`Shape2d`] or a
//! game's enum of shapes hands out, by [`Shape::primitive`], `collides` and `penetrates` hand to
//! themselves first, with colliders of their own types, by [`by_types!`].
//!
//! [`Shape2d`]: crate::shape::Shape2d
//!
//! Two boxes turned different ways take a test of their own, in [`turned_boxes`], inlined:
//! `collides` and `penetrates` take them first, by [`turned_boxes::of`], after an `if` on
//! [`turned_boxes::can_be`], which rustc settles for each pair of types, so that no other pair's
//! code has the test. For two turned boxes, LLVM leaves `collides` a call in the benchmarks'
//! loop, as it did before.
//!
//! A box that doesn't turn and a segment along x or along y are two boxes turned the same way,
//! by [`Form::upright_boxes`]: `collides` and `penetrates` take them first, after an `if` on
//! [`can_be_box_and_segment`], and any other box and segment out of line, by
//! [`are_box_and_segment`], so that the forms the polygons' test takes stay out of the loop that
//! takes the formula.

use crate::Vec2;
use crate::algorithm::{epa, gjk};
use crate::cast::{against, unit};
use crate::collider::Collider;
use crate::interactions::by_type::{self, by_own_types, by_types};
use crate::interactions::cast::{
    Form, Rect, RoundedPair, Segment, are_box_and_segment, can_be_box_and_segment, each_axis,
    overlap, own_support, support_from,
};
use crate::interactions::turned_boxes;
use crate::shape::Shape;
use crate::transformation::Transformation2d;
use std::hint::select_unpredictable;

/// [`Collider::collides`].
///
/// Two points, balls or boxes that a [`Shape2d`](crate::shape::Shape2d) or a game's enum of
/// shapes hands out it hands to itself, with colliders of their own types, and any other pair of
/// which either shape can be any to [`collides_others`], out of line. With every pair's code,
/// `collides` of two `Shape2d`s was 1164 instructions at `Vec2`, and two boxes took 3.2 ns, where
/// it is 135 and they take 2.3, to their own types' 1.0. LLVM leaves it a call still.
#[inline]
pub(crate) fn collides<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    by_types!(S1, S2, |a, b| collides(a, b), else collides_others(*a, *b));
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return collides_others(*a, *b);
    }
    collides_of_types(a, b)
}

/// [`collides`] of shapes whose types say what they are, or of the other pairs of those that
/// don't: all but two points, balls or boxes that a shape's `primitive` gives.
#[cfg_attr(not(debug_assertions), inline(always))]
fn collides_of_types<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = Form::upright_boxes(a, b)
    {
        return in_aabb(s.local(r.center), r.half + s.half);
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return collides_out_of_line(*a, *b);
    }
    collides_by_forms(a, b)
}

/// [`collides`] by the pair's forms, as [`Form::of`] finds them: all but a box that doesn't turn
/// and a segment along x or along y, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn collides_by_forms<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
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
        return turned_boxes::overlap(r, s);
    }
    let overlaps = if const { S1::BASIC.0 && S2::BASIC.0 } {
        basic_overlaps(&x, &y)
    } else {
        overlaps(&x, &y)
    };
    match overlaps {
        Some(overlaps) => overlaps,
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
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| collides(a, b));
    collides_of_types(a, b)
}

/// [`collides_by_forms`], out of line, for a box and a segment that aren't two upright boxes: see
/// [`are_box_and_segment`].
#[inline(never)]
fn collides_out_of_line<S1, S2, T1, T2>(a: Collider<'_, S1, T1>, b: Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    collides_by_forms(&a, &b)
}

/// [`collides`] through the colliders' support functions, by GJK, measured from `b`'s origin, as
/// the casts measure them. By the forms' [`core`](Form::core), which a cast rounds by the radii,
/// two of a game's own balls took up to 3 times as long.
fn support_collides<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let origin = b.transformation.apply_to_origin();
    gjk(support_from(a, origin), own_support(b)).is_some()
}

/// [`Collider::penetrates`].
///
/// As [`collides`], it hands two points, balls or boxes that a shape's `primitive` gives to
/// itself, and any other pair of which either shape can be any to [`penetrates_others`], out of
/// line.
#[inline]
pub(crate) fn penetrates<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec2>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    by_types!(S1, S2, |a, b| penetrates(a, b), else penetrates_others(*a, *b));
    if const { by_type::either_can_be_any::<S1, S2>() } {
        return penetrates_others(*a, *b);
    }
    penetrates_of_types(a, b)
}

/// [`penetrates`] of shapes whose types say what they are, or of the other pairs of those that
/// don't: all but two points, balls or boxes that a shape's `primitive` gives.
#[cfg_attr(not(debug_assertions), inline(always))]
fn penetrates_of_types<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec2>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    if const { can_be_box_and_segment::<S1, S2>() }
        && let Some((r, s)) = Form::upright_boxes(a, b)
    {
        let way_out = basic_way_out(&Form::Rect(r), &Form::Rect(s)).flatten();
        return way_out.map(|(normal, depth)| normal * depth);
    }
    if const { are_box_and_segment::<S1, S2>() } {
        return penetrates_out_of_line(*a, *b);
    }
    penetrates_by_forms(a, b)
}

/// [`penetrates`] by the pair's forms, as [`Form::of`] finds them: all but a box that doesn't
/// turn and a segment along x or along y, which it takes first.
#[cfg_attr(not(debug_assertions), inline(always))]
fn penetrates_by_forms<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec2>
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
        return turned_boxes::way_out(r, s).map(|(normal, depth)| normal * depth);
    }
    if !const { S1::BASIC.0 && S2::BASIC.0 } {
        return match shortest_move(&x, &y) {
            Some(shortest) => shortest,
            None => support_penetrates(a, b),
        };
    }
    let Some(way_out) = basic_way_out(&x, &y) else {
        return support_penetrates(a, b);
    };
    way_out.map(|(normal, depth)| normal * depth)
}

/// [`penetrates`] of a pair of which either shape can be any shape, out of line, but two points,
/// balls or boxes: each built-in shape by its own types' path, and any other shape by
/// [`penetrates_of_types`]. See [`by_type`].
#[inline(never)]
fn penetrates_others<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
) -> Option<Vec2>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (a, b) = (&a, &b);
    by_own_types!(S1, S2, |a, b| penetrates(a, b));
    penetrates_of_types(a, b)
}

/// [`penetrates_by_forms`], out of line, for a box and a segment that aren't two upright boxes:
/// see [`are_box_and_segment`].
#[inline(never)]
fn penetrates_out_of_line<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
) -> Option<Vec2>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    penetrates_by_forms(&a, &b)
}

/// [`penetrates`] through the colliders' support functions, by GJK, as [`support_collides`] has
/// it, and EPA.
fn support_penetrates<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec2>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let origin = b.transformation.apply_to_origin();
    let simplex = gjk(support_from(a, origin), own_support(b))?;
    // EPA's vector pushes `b` away from `a`. Handed the closures that GJK took, it had them kept in
    // memory for GJK too, and shapes that miss took up to 10 ns more.
    Some(-epa(simplex, support_from(a, origin), own_support(b)))
}

/// The shortest move that parts `a` from `b`, if it overlaps it (touching counts), by the pair's
/// exact formula: `None` if the pair has none.
///
/// A point on a segment parts from it by no move at all, which needs no normal: with the
/// normal, `penetrates` of a point against a turned segment was too large for LLVM to inline.
#[cfg_attr(not(debug_assertions), inline(always))]
fn shortest_move(a: &Form<'_>, b: &Form<'_>) -> Option<Option<Vec2>> {
    let moved = |(normal, depth): (Vec2, f32)| normal * depth;
    if Form::are_basic(a, b) {
        return Some(basic_way_out(a, b)?.map(moved));
    }
    if let Some(pair) = RoundedPair::of(a, b) {
        return Some(pair.overlaps().then(|| moved(pair.penetration())));
    }
    if let Some((p, segment, _)) = point_and_segment(a, b) {
        return Some(segment.holds(p).then_some(Vec2::ZERO));
    }
    Some(overlaps(a, b)?.then(|| moved(penetration(a, b, Vec2::ZERO))))
}

/// How to part `a` from `b` by the shortest move, if it overlaps it (touching counts), by the
/// formula of points, balls and boxes: the unit normal out of `b`, and how far. `None` for any
/// other pair.
///
/// A point is in a box if it is no less than 0 deep through the side it is the least deep
/// through, which is the way out: so [`aligned_way_out`] tests the least depth, once, where
/// [`basic_overlaps`] tests every axis, as in 3D.
#[cfg_attr(not(debug_assertions), inline(always))]
fn basic_way_out(a: &Form<'_>, b: &Form<'_>) -> Option<Option<(Vec2, f32)>> {
    use Form::{Point, Rect};
    Some(match (a, b) {
        (Point(p), Rect(rect)) => aligned_way_out(*p, rect.half, rect),
        (Rect(rect), Point(p)) => {
            aligned_way_out(*p, rect.half, rect).map(|(normal, depth)| (-normal, depth))
        }
        // Turned the same way, out of the box with both half sizes.
        (Rect(r), Rect(s)) if r.rot == s.rot => aligned_way_out(r.center, r.half + s.half, s),
        // Turned different ways, `penetrates` takes them first, by `turned_boxes::of`, and
        // `basic_overlaps` leaves them out.
        _ => basic_overlaps(a, b)?.then(|| basic_penetration(a, b, Vec2::ZERO)),
    })
}

/// Whether `a` overlaps `b` (touching counts), by the pair's exact formula: `None` if it has
/// none.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn overlaps(a: &Form<'_>, b: &Form<'_>) -> Option<bool> {
    if Form::are_basic(a, b) {
        return basic_overlaps(a, b);
    }
    if let (Form::Other, _) | (_, Form::Other) = (a, b) {
        return None;
    }
    if let Some((p, segment, _)) = point_and_segment(a, b) {
        return Some(segment.holds(p));
    }
    if let Some((p, radius, segment)) = ball_and_segment(a, b) {
        return Some(segment.by_box(|rect| ball_in_rect(p, radius, rect)));
    }
    Some(match RoundedPair::of(a, b) {
        Some(pair) => pair.overlaps(),
        None => separating_axes_overlap(a, b),
    })
}

/// A point and a segment, `a` and `b` either way round: the point, the segment, and whether the
/// segment is `a`. `None` for any other pair.
///
/// A point touches a segment only where it is on it, as [`Segment::holds`] has it, which a cast
/// at rest takes too, and it parts from it by no move at all, across it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_and_segment<'f>(a: &'f Form<'_>, b: &'f Form<'_>) -> Option<(Vec2, &'f Segment, bool)> {
    match (a, b) {
        (Form::Point(p), Form::Segment(segment)) => Some((*p, segment, false)),
        (Form::Segment(segment), Form::Point(p)) => Some((*p, segment, true)),
        _ => None,
    }
}

/// A ball and a segment, `a` and `b` either way round: the ball's center and radius, and the
/// segment. `None` for any other pair.
///
/// Whether they overlap takes the segment by [`Segment::by_box`], so that along x or along y,
/// as a level's floors and walls, the formula knows that its box doesn't turn: `collides` takes
/// 2.2 ns at `Vec2`, where it took 2.6, though LLVM leaves it a call there, which hands back its
/// `bool` in a register. The other queries take the box by [`RoundedPair`], as one: by
/// a copy of each formula for each box, a ball's `penetrates` against a segment took 9.3 ns at
/// `Vec2`, where it takes 7.1, and its casts up to 6 ns longer, and under a `Transform2d` up to
/// 10 ns longer.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ball_and_segment<'f>(a: &'f Form<'_>, b: &'f Form<'_>) -> Option<(Vec2, f32, &'f Segment)> {
    match (a, b) {
        (Form::Ball(p, r), Form::Segment(segment)) | (Form::Segment(segment), Form::Ball(p, r)) => {
            Some((*p, *r, segment))
        }
        _ => None,
    }
}

/// How to part a point from `segment`, which it is on, by the shortest move: by none, across
/// it, as [`across`] has it. `swapped` if the segment moves at `vel`, and the normal is out of
/// the point.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_segment_penetration(segment: &Segment, swapped: bool, vel: Vec2) -> (Vec2, f32) {
    let e = segment.vector();
    // `b` moving at `-vel` is `a` moving at `vel`, with the normal out of the other shape.
    let normal = if swapped {
        -across(e, -vel)
    } else {
        across(e, vel)
    };
    (normal, 0.0)
}

/// A unit vector square on to the segment along `e`, against `vel` as far as that goes: the way
/// out for a point on it, which any way across it parts from it at once, as in 3D. Where `vel`
/// runs along the segment or is at rest, it is the segment's left, and where `e` is zero, against
/// `vel`, as for two points.
#[cfg_attr(not(debug_assertions), inline(always))]
fn across(e: Vec2, vel: Vec2) -> Vec2 {
    let Some(along) = unit(e) else {
        return against(vel);
    };
    let left = along.perp();
    if left.dot(vel) > 0.0 { -left } else { left }
}

/// [`overlaps`] for points, balls and boxes: `None` for any other pair.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn basic_overlaps(a: &Form<'_>, b: &Form<'_>) -> Option<bool> {
    use Form::{Ball, Point, Rect};
    Some(match (a, b) {
        (Point(p), Point(q)) => p == q,
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => in_ball(*p - *q, *r),
        (Ball(p, r), Ball(q, s)) => in_ball(*p - *q, r + s),
        (Ball(p, r), Rect(rect)) | (Rect(rect), Ball(p, r)) => ball_in_rect(*p, *r, rect),
        (Point(p), Rect(rect)) | (Rect(rect), Point(p)) => in_aabb(rect.local(*p), rect.half),
        // Turned the same way, `a` overlaps `b` while its center is in a box with both half
        // sizes.
        (Rect(r), Rect(s)) if r.rot == s.rot => in_aabb(s.local(r.center), r.half + s.half),
        // Turned different ways, `collides` takes them first, by `turned_boxes::of`.
        _ => return None,
    })
}

/// Whether a point at `p`, relative to the center of a ball of `radius`, is in it.
#[inline]
pub(super) fn in_ball(p: Vec2, radius: f32) -> bool {
    p.length_squared() <= radius * radius
}

/// Whether a point at `p`, relative to the center of a box of half size `half` that doesn't
/// turn, is in it.
#[inline]
fn in_aabb(p: Vec2, half: Vec2) -> bool {
    p.abs().cmple(half).all()
}

/// Whether a ball at `center` overlaps `rect`: whether its center is within `radius` of the
/// box.
#[inline]
pub(super) fn ball_in_rect(center: Vec2, radius: f32, rect: &Rect) -> bool {
    in_rounded_aabb(rect.local(center), rect.half, radius)
}

/// Whether a point at `p`, relative to the center of a box of half size `half` that doesn't
/// turn, is within `radius` of it.
#[inline]
pub(super) fn in_rounded_aabb(p: Vec2, half: Vec2, radius: f32) -> bool {
    // As `ball_rect_penetration` measures it, so that `penetrates` measures it once.
    outside_aabb(p, half).length_squared() <= radius * radius
}

/// How far a point at `p`, relative to the center of a box of half size `half` that doesn't
/// turn, is outside it along each axis: from the nearest point of the box, or zero inside it.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn outside_aabb(p: Vec2, half: Vec2) -> Vec2 {
    p - p.max(-half).min(half)
}

/// Whether `a` overlaps `b` by the separating axis theorem: whether their spans overlap
/// along every axis that could separate them. Each is a point, ball, box, polygon or segment,
/// and [`each_axis`] says which axes those are.
fn separating_axes_overlap(a: &Form<'_>, b: &Form<'_>) -> bool {
    // Measured from `b`'s anchor, so that the spans stay as precise as the shapes far from
    // the origin.
    let offset = a.anchor() - b.anchor();
    each_axis(a, b, |axis| {
        let (lo, hi) = overlap(a, b, offset, axis);
        (lo <= 0.0 && 0.0 <= hi).then_some(())
    })
    .is_some()
}

/// How to part `a` from `b`, which it overlaps now, by the shortest move: the unit normal out
/// of `b`, and how far. Where every direction parts them as soon, as for a point at a ball's
/// center or on another point, the normal is against `vel`, or +x at rest. Only for pairs with
/// an exact formula.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn penetration(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> (Vec2, f32) {
    if Form::are_basic(a, b) {
        return basic_penetration(a, b, vel);
    }
    if let Some((_, segment, swapped)) = point_and_segment(a, b) {
        return point_segment_penetration(segment, swapped, vel);
    }
    match RoundedPair::of(a, b) {
        Some(pair) => pair.penetration(),
        None => separating_axes_penetration(a, b),
    }
}

/// [`penetration`] for points, balls and boxes.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn basic_penetration(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> (Vec2, f32) {
    use Form::{Ball, Point, Rect};
    match (a, b) {
        (Point(_), Point(_)) => (against(vel), 0.0),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => point_ball_penetration(*p - *q, *r, vel),
        (Ball(p, r), Ball(q, s)) => point_ball_penetration(*p - *q, r + s, vel),
        (Ball(p, r), Rect(rect)) => ball_rect_penetration(*p, *r, rect),
        (Rect(rect), Ball(p, r)) => {
            let (normal, depth) = ball_rect_penetration(*p, *r, rect);
            (-normal, depth)
        }
        (Point(p), Rect(rect)) => aligned_penetration(*p, rect.half, rect),
        (Rect(rect), Point(p)) => {
            let (normal, depth) = aligned_penetration(*p, rect.half, rect);
            (-normal, depth)
        }
        (Rect(r), Rect(s)) => aligned_rect_penetration(r, s),
        _ => unreachable!("not a point, ball or box"),
    }
}

/// How to part a point at `p`, relative to the center of a ball of `radius` that holds it, by
/// the shortest move: straight out from the center, or against `vel` from the center itself.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_penetration(p: Vec2, radius: f32, vel: Vec2) -> (Vec2, f32) {
    match length_and_direction(p) {
        Some((length, normal)) => (normal, radius - length),
        None => (against(vel), radius),
    }
}

/// How to part box `a` from box `b`, turned the same way, which it overlaps, by the shortest
/// move: out of the box with both half sizes. The queries take boxes turned different ways
/// first, by `turned_boxes::of`, and the matches that lead here leave them out.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_rect_penetration(a: &Rect, b: &Rect) -> (Vec2, f32) {
    debug_assert!(a.rot == b.rot, "boxes turned different ways");
    aligned_penetration(a.center, a.half + b.half, b)
}

/// How to part a point at `p` from a box turned as `rect` is, at its center, with half size
/// `half`, which holds it, by the shortest move: through its nearest side.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_penetration(p: Vec2, half: Vec2, rect: &Rect) -> (Vec2, f32) {
    let (normal, depth) = out_of_aabb(rect.local(p), half);
    (rect.in_world(normal), depth)
}

/// [`aligned_penetration`], if the box holds the point (touching counts): `None` if it doesn't.
#[cfg_attr(not(debug_assertions), inline(always))]
fn aligned_way_out(p: Vec2, half: Vec2, rect: &Rect) -> Option<(Vec2, f32)> {
    let p = rect.local(p);
    let depth = half - p.abs();
    let least = depth.min_element();
    if least < 0.0 {
        return None;
    }
    Some((rect.in_world(nearest_side(p, depth)), least))
}

/// How to part a ball at `center` from `rect`, which it overlaps, by the shortest move: out
/// from the nearest point of the box, or if the center is in the box, through its nearest side.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn ball_rect_penetration(center: Vec2, radius: f32, rect: &Rect) -> (Vec2, f32) {
    let p = rect.local(center);
    let half = rect.half;
    let (normal, depth) = match length_and_direction(outside_aabb(p, half)) {
        Some((length, normal)) => (normal, radius - length),
        None => {
            let (normal, depth) = out_of_aabb(p, half);
            (normal, radius + depth)
        }
    };
    (rect.in_world(normal), depth)
}

/// The way out of a box of half size `half` that doesn't turn for a point at `p` in it,
/// relative to its center: through its nearest side, and how far. That is the side on `p`'s
/// side of the center along the axis where `p` is the least deep, the first of +x, -x, +y, -y
/// where it is as deep along several.
#[cfg_attr(not(debug_assertions), inline(always))]
fn out_of_aabb(p: Vec2, half: Vec2) -> (Vec2, f32) {
    // `half.x - |p.x|` is the depth through the nearer of the two sides along x, exactly.
    let depth = half - p.abs();
    (nearest_side(p, depth), depth.min_element())
}

/// The normal out of the side of [`out_of_aabb`]'s box nearest to a point at `p`, which is
/// `depth` deep along each axis, through the nearer side.
///
/// Which side that is is a toss-up for a point at random, so it is picked without a branch: by
/// a select between 1 and 0, which LLVM keeps as one, where it made a select between the two
/// sides' normals a branch. With the branch, 2D box–box `penetrates` took 12.9 ns instead of
/// 8.3, and the formula's, which branches there too, 10.0.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn nearest_side(p: Vec2, depth: Vec2) -> Vec2 {
    // `+ 0.0` makes -0 +0, which is on the side of +x and +y.
    let side = Vec2::ONE.copysign(p + 0.0);
    let along_x = select_unpredictable(depth.x <= depth.y, 1.0, 0.0);
    // `+ 0.0` again, so that the other axis is +0, not -0 from a negative side.
    side * Vec2::new(along_x, 1.0 - along_x) + 0.0
}

/// How to part `a` from `b`, which it overlaps, by the shortest move, by the separating axis
/// theorem: along the axis on which their spans overlap the least. Each is a point, ball, box,
/// polygon or segment, and [`each_axis`] says which axes could separate them.
fn separating_axes_penetration(a: &Form<'_>, b: &Form<'_>) -> (Vec2, f32) {
    let offset = a.anchor() - b.anchor();
    let mut best = (Vec2::X, f32::INFINITY);
    each_axis(a, b, |axis| {
        let Some(axis) = unit(axis) else {
            return Some(());
        };
        let (lo, hi) = overlap(a, b, offset, axis);
        best = nearest([best, (axis, hi), (-axis, -lo)]);
        Some(())
    });
    best
}

/// The way out of `ways`, each a direction and how far to go that way, that goes the least far:
/// the first of those that go as little.
#[cfg_attr(not(debug_assertions), inline(always))]
fn nearest<const N: usize>(ways: [(Vec2, f32); N]) -> (Vec2, f32) {
    // A loop, which LLVM inlines whole, where `reduce` leaves a call.
    let mut best = ways[0];
    for way in ways {
        if way.1 < best.1 {
            best = way;
        }
    }
    best
}

/// The length of `v` and its direction, a unit vector, or `None` if it is too short to have a
/// direction.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn length_and_direction(v: Vec2) -> Option<(f32, Vec2)> {
    let squared = v.length_squared();
    // A square that neither underflows nor overflows has an accurate root.
    if squared.is_normal() {
        let length = squared.sqrt();
        return Some((length, v / length));
    }
    let direction = unit(v)?;
    Some((v.dot(direction), direction))
}
