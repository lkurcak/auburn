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
//! colliders' support functions.
//!
//! `collides` and `penetrates` are `#[inline]`, as the methods that call them are, so that a
//! generic instance is in every codegen unit that calls it, and the match on the pair's forms,
//! with the ways out that it picks for the basic pairs, is `#[inline(always)]`. A call left in
//! the caller hides which pair it is, so every other pair's code stays, and it hands its answer
//! back through memory: a caller that reads it with a load wider than the callee's stores
//! stalls, for about 5 ns. A capsule's pairs, and a ball against a segment, go first to
//! [`rounded_collides`] and [`rounded_penetrates`], which say why, and the other pairs that
//! aren't points, balls and boxes alone are out of line, in `other_overlap` and
//! `other_penetration`.

use crate::Vec2;
use crate::algorithm::{epa, gjk};
use crate::cast::{against, unit};
use crate::collider::Collider;
use crate::interactions::cast::{Form, Rect, RoundedPair, each_axis, overlap};
use crate::interactions::turned_boxes;
use crate::shape::Shape;
use crate::transformation::Transformation2d;
use std::hint::select_unpredictable;

const GJK_MAX_ITERATIONS: usize = 30;

/// [`Collider::collides`].
#[inline]
pub(crate) fn collides<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if RoundedPair::is_pair(&x, &y) {
        return rounded_collides(a, b);
    }
    match overlaps(&x, &y) {
        Some(overlaps) => overlaps,
        None => support_collides(a, b),
    }
}

/// [`collides`] for a pair of a [`RoundedPair`]'s shapes, which may have its formula: see
/// [`rounded_penetrates`].
#[inline]
fn rounded_collides<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    if let Some(pair) = RoundedPair::of(&x, &y) {
        return pair.overlaps();
    }
    match overlaps(&x, &y) {
        Some(overlaps) => overlaps,
        None => support_collides(a, b),
    }
}

/// [`collides`] through the colliders' support functions, by GJK.
fn support_collides<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    gjk(
        |dir| a.support(dir),
        |dir| b.support(dir),
        GJK_MAX_ITERATIONS,
    )
    .is_some()
}

/// [`Collider::penetrates`].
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
    let (x, y) = (Form::of(a), Form::of(b));
    if RoundedPair::is_pair(&x, &y) {
        return rounded_penetrates(a, b);
    }
    let Some(way_out) = way_out(&x, &y) else {
        return support_penetrates(a, b);
    };
    way_out.map(|(normal, depth)| normal * depth)
}

/// [`penetrates`] for a pair of a [`RoundedPair`]'s shapes, which may have its formula.
///
/// [`collides`] and `penetrates` take these pairs first, and these functions build the pair's
/// forms again, so that LLVM leaves them out for the other pairs, whose forms show they aren't
/// one. Inlined into [`overlaps`] and [`penetration`], they changed twelve of the basic pairs'
/// loops, and left some `penetrates` a call; out of line in those, taking the forms, a capsule's
/// `collides` took 11 to 13 ns, as the call read back the forms with loads wider than the stores
/// that wrote them.
#[inline]
fn rounded_penetrates<S1, S2, T1, T2>(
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
    if let Some(pair) = RoundedPair::of(&x, &y) {
        return pair.overlaps().then(|| {
            let (normal, depth) = pair.penetration();
            normal * depth
        });
    }
    let Some(way_out) = way_out(&x, &y) else {
        return support_penetrates(a, b);
    };
    way_out.map(|(normal, depth)| normal * depth)
}

/// [`penetrates`] through the colliders' support functions, by GJK and EPA.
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
    let (support_a, support_b) = (|dir| a.support(dir), |dir| b.support(dir));
    let simplex = gjk(support_a, support_b, GJK_MAX_ITERATIONS)?;
    // EPA's vector pushes `b` away from `a`.
    Some(-epa(simplex, support_a, support_b))
}

/// How to part `a` from `b` by the shortest move, if it overlaps it (touching counts), by the
/// pair's exact formula: the unit normal out of `b`, and how far. `None` if the pair has none.
///
/// A point is in a box if it is no less than 0 deep through the side it is the least deep
/// through, which is the way out: so [`aligned_way_out`] tests the least depth, once, where
/// [`overlaps`] tests every axis, as in 3D.
#[cfg_attr(not(debug_assertions), inline(always))]
fn way_out(a: &Form<'_>, b: &Form<'_>) -> Option<Option<(Vec2, f32)>> {
    use Form::{Point, Rect};
    Some(match (a, b) {
        (Point(p), Rect(rect)) => aligned_way_out(*p, rect.half, rect),
        (Rect(rect), Point(p)) => {
            aligned_way_out(*p, rect.half, rect).map(|(normal, depth)| (-normal, depth))
        }
        // Turned the same way, out of the box with both half sizes.
        (Rect(r), Rect(s)) if r.rot == s.rot => aligned_way_out(r.centre, r.half + s.half, s),
        (Rect(r), Rect(s)) => turned_boxes::way_out(r, s),
        _ => overlaps(a, b)?.then(|| penetration(a, b, Vec2::ZERO)),
    })
}

/// Whether `a` overlaps `b` (touching counts), by the pair's exact formula: `None` if it has
/// none.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn overlaps(a: &Form<'_>, b: &Form<'_>) -> Option<bool> {
    use Form::{Ball, Other, Point, Rect};
    Some(match (a, b) {
        (Other, _) | (_, Other) => return None,
        (Point(p), Point(q)) => p == q,
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => in_ball(*p - *q, *r),
        (Ball(p, r), Ball(q, s)) => in_ball(*p - *q, r + s),
        (Ball(p, r), Rect(rect)) | (Rect(rect), Ball(p, r)) => ball_in_rect(*p, *r, rect),
        (Point(p), Rect(rect)) | (Rect(rect), Point(p)) => in_aabb(rect.local(*p), rect.half),
        // Turned the same way, `a` overlaps `b` while its centre is in a box with both half
        // sizes.
        (Rect(r), Rect(s)) if r.rot == s.rot => in_aabb(s.local(r.centre), r.half + s.half),
        (Rect(r), Rect(s)) => turned_boxes::overlap(r, s),
        _ => other_overlap(a, b),
    })
}

/// [`overlaps`] for the pairs that aren't points, balls and boxes alone.
fn other_overlap(a: &Form<'_>, b: &Form<'_>) -> bool {
    match RoundedPair::of(a, b) {
        Some(pair) => pair.overlaps(),
        None => separating_axes_overlap(a, b),
    }
}

/// Whether a point at `p`, relative to the centre of a ball of `radius`, is in it.
#[inline]
pub(super) fn in_ball(p: Vec2, radius: f32) -> bool {
    p.length_squared() <= radius * radius
}

/// Whether a point at `p`, relative to the centre of a box of half size `half` that doesn't
/// turn, is in it.
#[inline]
fn in_aabb(p: Vec2, half: Vec2) -> bool {
    p.abs().cmple(half).all()
}

/// Whether a ball at `centre` overlaps `rect`: whether its centre is within `radius` of the
/// box.
#[inline]
pub(super) fn ball_in_rect(centre: Vec2, radius: f32, rect: &Rect) -> bool {
    in_rounded_aabb(rect.local(centre), rect.half, radius)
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
/// centre or on another point, the normal is against `vel`, or +x at rest. Only for pairs with
/// an exact formula.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn penetration(a: &Form<'_>, b: &Form<'_>, vel: Vec2) -> (Vec2, f32) {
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
        (Rect(r), Rect(s)) => rect_rect_penetration(r, s),
        _ => other_penetration(a, b),
    }
}

/// [`penetration`] for the pairs that aren't points, balls and boxes alone.
fn other_penetration(a: &Form<'_>, b: &Form<'_>) -> (Vec2, f32) {
    match RoundedPair::of(a, b) {
        Some(pair) => pair.penetration(),
        None => separating_axes_penetration(a, b),
    }
}

/// How to part a point at `p`, relative to the centre of a ball of `radius` that holds it, by
/// the shortest move: straight out from the centre, or against `vel` from the centre itself.
#[cfg_attr(not(debug_assertions), inline(always))]
fn point_ball_penetration(p: Vec2, radius: f32, vel: Vec2) -> (Vec2, f32) {
    match length_and_direction(p) {
        Some((length, normal)) => (normal, radius - length),
        None => (against(vel), radius),
    }
}

/// How to part box `a` from box `b`, which it overlaps, by the shortest move.
#[cfg_attr(not(debug_assertions), inline(always))]
fn rect_rect_penetration(a: &Rect, b: &Rect) -> (Vec2, f32) {
    if a.rot != b.rot {
        return turned_boxes::penetration(a, b);
    }
    // Out of the box with both half sizes.
    aligned_penetration(a.centre, a.half + b.half, b)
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

/// How to part a ball at `centre` from `rect`, which it overlaps, by the shortest move: out
/// from the nearest point of the box, or if the centre is in the box, through its nearest side.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn ball_rect_penetration(centre: Vec2, radius: f32, rect: &Rect) -> (Vec2, f32) {
    let p = rect.local(centre);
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
/// relative to its centre: through its nearest side, and how far. That is the side on `p`'s
/// side of the centre along the axis where `p` is the least deep, the first of +x, -x, +y, -y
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
