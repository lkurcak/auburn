//! A capsule against any shape, and a ball against a segment: whether they overlap, the shortest
//! move that parts them, and the casts. Each query takes these pairs, by [`is_pair`], to the
//! functions here: `collides` and `penetrates` to functions out of line, which take the colliders
//! and find their forms again, and the casts to functions inlined into them, which take the forms
//! they found, and call out of line for a pair that isn't a [`RoundedPair`]. Points, balls and
//! boxes against each other never reach that test, nor these functions: each query takes them by
//! a path of their own, which [`Shape::BASIC`] picks.
//!
//! A capsule is the box of no width along its segment, rounded by its radius, as a ball is its
//! center rounded by its own, and against a ball, a segment is that box too. So a point or a
//! ball against a capsule, a ball against a segment, and a capsule against a box, a segment or a
//! capsule turned the same way, as an upright character against a level's walls and floors,
//! are a point against a rounded box, as in 2D: the formulas of a ball against a box, with the
//! radii summed, and `b`'s box widened by `a`'s, as for two boxes. See [`RoundedPair`]. Where that
//! box has no width but along one of its axes, as a capsule's, two upright capsules' or a
//! segment's, it is a capsule, and the casts take a capsule's own formula: the cylinder around
//! its segment, and the ball at the end it is past.
//!
//! Turned another way, a capsule overlaps a shape while its segment is within its radius of it,
//! and the way out is the segment's, by the radius more, or out from the shape's nearest point:
//! against a segment or a capsule, by where the two segments are nearest, and against a box, by
//! the separating axis test, if the segment is in the box, as in [`separating_axes`], and
//! otherwise by the distance between them, by GJK, which is exact for two polytopes up to
//! rounding. The casts against a box sweep the segment across it, in [`turned_capsules`], and
//! against a segment or a capsule go through support functions, with a capsule as its segment
//! rounded by its radius. At rest, each takes `collides`' answer, so that the two agree. A
//! capsule and a ball against a polyhedron go the same way, in [`polyhedra`], which each query
//! takes first.
//!
//! [`separating_axes`]: super::separating_axes
//! [`polyhedra`]: super::polyhedra
//! [`turned_capsules`]: super::turned_capsules

use crate::Vec3;
use crate::algorithm::toi::{nearest_to_origin, rounded_shape_cast};
use crate::algorithm::{epa, gjk};
use crate::cast::{CastHit, from_span, is_at_rest};
use crate::collider::Collider;
use crate::interactions::cast::{
    Cuboid, Form, Found, Segment, Touch, ball_capsule_entry_and_exit, ball_capsule_touch,
    ball_cuboid_entry_and_exit, ball_cuboid_touch, ball_cuboid_touch_by_faces, cores_hit, radii,
};
use crate::interactions::generic::{
    ball_cuboid_penetration, in_rounded_aabb, length_and_direction,
};
use crate::interactions::segments::{across, between, nearest_between};
use crate::interactions::separating_axes::{
    segment_contact_point, segment_overlap, segment_penetration,
};
use crate::interactions::turned_capsules::{Turned, can_be_pair};
use crate::shape::Shape;
use crate::transformation::Transformation3d;

/// Whether `a` and `b` are a capsule and any shape, or a ball and a segment: the pairs this
/// takes.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn is_pair(a: &Form, b: &Form) -> bool {
    use Form::{Ball, Rounded, Segment};
    matches!(
        (a, b),
        (Rounded(..), _) | (_, Rounded(..)) | (Ball(..), Segment(_)) | (Segment(_), Ball(..))
    )
}

/// [`Collider::collides`] for a pair of [`is_pair`].
#[inline(never)]
pub(super) fn collides<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match RoundedPair::of(&Form::of(a), &Form::of(b)) {
        Some(pair) => pair.overlaps(),
        None => collides_by_cores(a, b),
    }
}

/// [`Collider::penetrates`] for a pair of [`is_pair`].
#[inline(never)]
pub(super) fn penetrates<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match RoundedPair::of(&Form::of(a), &Form::of(b)) {
        Some(pair) => pair.overlaps().then(|| {
            let (normal, depth) = pair.penetration();
            normal * depth
        }),
        None => penetrates_by_cores(a, b),
    }
}

// The casts take the forms that the query has found, and a `RoundedPair` by its formula, inlined
// into the query, as a ball against a box is. Out of line, as functions of the colliders that
// found the forms again, an upright capsule's casts against a box took 1.15 to 1.36 times the
// formula's time at `Vec3`, and take 1.09 to 1.24, where a ball's take 0.85 to 1.11 times it.
// Any other pair goes out of line, by its cores, with `vel` as three `f32`s, as the queries'
// other copies take it.

/// [`Collider::toi`] for a pair of [`is_pair`], whose forms are `x` and `y`.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn toi<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    x: &Form,
    y: &Form,
    vel: Vec3,
) -> Option<f32>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match RoundedPair::of(x, y) {
        Some(pair) => pair.touch(vel).map(|touch| touch.time),
        None => toi_by_cores(*a, *b, vel.x, vel.y, vel.z),
    }
}

/// [`Collider::toi_and_exit`] for a pair of [`is_pair`], whose forms are `x` and `y`.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn toi_and_exit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    x: &Form,
    y: &Form,
    vel: Vec3,
) -> Option<(f32, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match RoundedPair::of(x, y) {
        // From now on already, as a ball's against a box.
        Some(pair) => pair.entry_and_exit(vel),
        None => toi_and_exit_by_cores(*a, *b, vel.x, vel.y, vel.z),
    }
}

/// [`Collider::cast`] for a pair of [`is_pair`], whose forms are `x` and `y`: when and how `a`,
/// moving at `vel`, first touches `b` from now on.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    x: &Form,
    y: &Form,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let Some(pair) = RoundedPair::of(x, y) else {
        return hit_by_cores(*a, *b, vel.x, vel.y, vel.z);
    };
    let Touch { time, normal } = pair.touch(vel)?;
    Some(if time > 0.0 {
        CastHit {
            time,
            normal,
            point: rounded_contact_point(x, y, time * vel, normal),
        }
    } else {
        // They overlap now, touching counts: out by the shortest move.
        let (normal, depth) = pair.penetration();
        CastHit {
            time: 0.0,
            normal,
            point: rounded_contact_point(x, y, depth * normal, normal),
        }
    })
}

// The pairs that aren't a `RoundedPair`, by their cores. Each finds the forms again, as the
// queries' functions out of line do: with `way_out` in the functions above, which takes them by
// reference, out of line, the forms stayed in memory, and the formulas read a capsule's rotation
// back with a load wider than the stores that wrote it, and stalled. Ball–capsule `collides`
// took 15.7 ns so.

/// [`collides`] for a pair that isn't a [`RoundedPair`]: by [`way_out`] if it has a formula,
/// and otherwise by GJK.
#[inline(never)]
fn collides_by_cores<S1, S2, T1, T2>(a: &Collider<'_, S1, T1>, b: &Collider<'_, S2, T2>) -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match way_out(&Form::of(a), &Form::of(b), Vec3::ZERO) {
        Some(way_out) => way_out.is_some(),
        None => gjk(|dir| a.support(dir), |dir| b.support(dir)).is_some(),
    }
}

/// [`penetrates`] for a pair that isn't a [`RoundedPair`]: by [`way_out`] if it has a formula,
/// and otherwise by GJK and EPA.
#[inline(never)]
fn penetrates_by_cores<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
) -> Option<Vec3>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match way_out(&Form::of(a), &Form::of(b), Vec3::ZERO) {
        Some(way_out) => way_out.map(|(normal, depth)| normal * depth),
        None => {
            let (support_a, support_b) = (|dir| a.support(dir), |dir| b.support(dir));
            let simplex = gjk(support_a, support_b)?;
            // EPA's vector pushes `b` away from `a`.
            Some(-epa(simplex, support_a, support_b))
        }
    }
}

/// [`toi`] for a pair that isn't a [`RoundedPair`], with `vel` as its three components: a
/// capsule's against a box turned another way by the sweep of its segment, in
/// [`turned_capsules`](super::turned_capsules), and any other as [`span_by_cores`] has it.
///
/// The sweep goes after an `if` on whether the shapes can be a capsule and a box, by their
/// types, so that rustc leaves it out of a capsule's casts against a segment, a capsule or a
/// polyhedron, which are as they were.
#[inline(never)]
fn toi_by_cores<S1, S2, T1, T2>(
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
    let vel = Vec3::new(x, y, z);
    if const { can_be_pair::<S1, S2>() }
        && !is_at_rest(vel)
        && let Some(pair) = Turned::of(&Form::of(&a), &Form::of(&b))
    {
        return pair.toi(vel);
    }
    from_span::toi(span_by_cores(&a, &b, vel))
}

/// [`toi_and_exit`] for a pair that isn't a [`RoundedPair`], as [`toi_by_cores`] has it.
#[inline(never)]
fn toi_and_exit_by_cores<S1, S2, T1, T2>(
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
    let vel = Vec3::new(x, y, z);
    if const { can_be_pair::<S1, S2>() }
        && !is_at_rest(vel)
        && let Some(pair) = Turned::of(&Form::of(&a), &Form::of(&b))
    {
        return pair.toi_and_exit(vel);
    }
    from_span::toi_and_exit(span_by_cores(&a, &b, vel))
}

/// When `a`, moving at `vel`, overlaps `b`, over all of time (touching counts), for a pair of
/// [`is_pair`] that isn't a [`RoundedPair`]: through the support functions of the colliders'
/// cores, but at rest, where it takes `collides`' answer, if the pair has a formula for it. From
/// when to when, or `None` if never.
fn span_by_cores<S1, S2, T1, T2>(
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
    if is_at_rest(vel)
        && let Some(way_out) = way_out(&x, &y, vel)
    {
        return way_out.map(|_| (f32::NEG_INFINITY, f32::INFINITY));
    }
    let origin = y.origin(b);
    rounded_shape_cast(x.core(a, origin), y.core(b, origin), radii(&x, &y), vel)
}

/// [`hit`] for a pair that isn't a [`RoundedPair`], as [`toi_by_cores`] has it, so that the time
/// is `toi`'s, with `vel` as its three components.
#[inline(never)]
fn hit_by_cores<S1, S2, T1, T2>(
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
    let vel = Vec3::new(x, y, z);
    let (x, y) = (Form::of(&a), Form::of(&b));
    // At rest, as `collides` finds it.
    if is_at_rest(vel)
        && let Some(way_out) = way_out(&x, &y, vel)
    {
        let (normal, depth) = way_out?;
        return Some(CastHit {
            time: 0.0,
            normal,
            point: contact_point(&x, &y, depth * normal, normal),
        });
    }
    if const { can_be_pair::<S1, S2>() }
        && !is_at_rest(vel)
        && let Some(pair) = Turned::of(&x, &y)
    {
        return pair.hit(vel);
    }
    let origin = y.origin(&b);
    let hit = cores_hit(x.core(&a, origin), y.core(&b, origin), radii(&x, &y), vel)?;
    Some(CastHit {
        point: hit.point + origin,
        ..hit
    })
}

/// A pair of shapes as a point that moves against a box rounded by a radius: the ball–box
/// formulas, at the point, with the sum of the radii. A ball or a point against a capsule, or a
/// ball against a segment, is its center against the capsule's box, or the segment as a box of
/// no width. A capsule against a box, a segment or a capsule turned the same way, as an upright
/// character against a level's walls, is `a`'s center against `b`'s box widened by `a`'s, as for
/// two boxes.
///
/// Where the box has no width but along one of its axes, as a capsule's, the casts take a
/// capsule's own formula, by [`ball_capsule_touch`].
#[derive(Clone, Copy)]
pub(super) struct RoundedPair {
    point: Vec3,
    radius: f32,
    cuboid: Cuboid,
    /// Whether the point is `b`'s, and the box `a`'s: `b` moving at `-vel` is `a` moving at
    /// `vel`, with the normal out of the other shape.
    swapped: bool,
    /// Whether the box has no width but along one of its axes at most, as [`no_width`] finds
    /// it, so that the point moves against a capsule: always for a point or a ball against a
    /// capsule or a segment, by that test for two capsules turned the same way, as two upright
    /// characters are, and never for a capsule against a box or a segment, though a segment may
    /// lie along it. Each arm of the match sets it, so that it is known where the pair's types
    /// are: a point's or a ball's against a capsule, a capsule's against a box, and a capsule's
    /// against a segment have no branch on it. A level's segments lie along x, y and z, as the
    /// benchmarks' do, and a branch on whether one lies along the capsule would split them by
    /// chance.
    capsule: bool,
}

/// Whether a box of half size `half` has no width but along one of its axes at most: two zero
/// half sizes of three, by one test of the bitmask, as `beside_edge` has it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn no_width(half: Vec3) -> bool {
    let zero = half.cmpeq(Vec3::ZERO).bitmask();
    zero & zero.wrapping_sub(1) != 0
}

impl RoundedPair {
    /// The pair, if it is one of those: `None` for any other, as for a capsule against a box
    /// turned another way.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn of(a: &Form, b: &Form) -> Option<Self> {
        use Form::{Ball, Point, Rounded};
        // A point against a capsule's box, or a segment's.
        let pair = |point, radius, cuboid: Cuboid, swapped| {
            debug_assert!(no_width(cuboid.half), "a capsule's box has width");
            Some(Self {
                point,
                radius,
                cuboid,
                swapped,
                capsule: true,
            })
        };
        // `c`'s center against `d` widened by `c`, if they turn alike: a capsule if both are
        // capsules', along the same axis.
        let aligned = |c: &Cuboid, d: &Cuboid, radius, capsules: bool| {
            let cuboid = d.widened(c.half);
            c.turned_as(d).then(|| Self {
                point: c.center,
                radius,
                cuboid,
                swapped: false,
                capsule: capsules && no_width(cuboid.half),
            })
        };
        match (a, b) {
            (Point(p), Rounded(cuboid, r)) => pair(*p, *r, *cuboid, false),
            (Ball(p, s), Rounded(cuboid, r)) => pair(*p, s + r, *cuboid, false),
            (Rounded(cuboid, r), Point(q)) => pair(*q, *r, *cuboid, true),
            (Rounded(cuboid, r), Ball(q, s)) => pair(*q, r + s, *cuboid, true),
            (Ball(p, r), Form::Segment(segment)) => pair(*p, *r, segment.as_box(), false),
            (Form::Segment(segment), Ball(q, r)) => pair(*q, *r, segment.as_box(), true),
            (Rounded(c, r), Rounded(d, s)) => aligned(c, d, r + s, true),
            (Rounded(c, r), Form::Cuboid(d)) | (Form::Cuboid(c), Rounded(d, r)) => {
                aligned(c, d, *r, false)
            }
            (Rounded(c, r), Form::Segment(segment)) => aligned(c, &segment.as_box(), *r, false),
            (Form::Segment(segment), Rounded(d, r)) => aligned(&segment.as_box(), d, *r, false),
            _ => None,
        }
    }

    /// The pair `a` and `b`, with `a` grown by `skin`, if it is one of those, as
    /// `move_and_slide` grows it: a point grown by it is a ball, a ball and a capsule take it on
    /// their radius, and a box is a box rounded by it, as a capsule is its box rounded by its
    /// radius. `None` for any other pair, as for points, balls and boxes against each other.
    ///
    /// Its radius is the grown shapes', summed as [`of`](Self::of) sums them: built from the
    /// grown forms, the pair took 2D's capsule 68 ns a tile on a floor of tiles, as each tile's
    /// box was copied into a form, and into the pair of grown forms, and read back.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn grown(a: &Form, b: &Form, skin: f32) -> Option<Self> {
        use Form::{Ball, Point, Rounded, Segment};
        // As `of` has them.
        let pair = |point, radius, cuboid: Cuboid, swapped| {
            debug_assert!(no_width(cuboid.half), "a capsule's box has width");
            Some(Self {
                point,
                radius,
                cuboid,
                swapped,
                capsule: true,
            })
        };
        let aligned = |c: &Cuboid, d: &Cuboid, radius, capsules: bool| {
            let cuboid = d.widened(c.half);
            c.turned_as(d).then(|| Self {
                point: c.center,
                radius,
                cuboid,
                swapped: false,
                capsule: capsules && no_width(cuboid.half),
            })
        };
        match (a, b) {
            (Point(p), Rounded(cuboid, r)) => pair(*p, skin + r, *cuboid, false),
            (Point(p), Segment(segment)) => pair(*p, skin, segment.as_box(), false),
            (Ball(p, s), Rounded(cuboid, r)) => pair(*p, (s + skin) + r, *cuboid, false),
            (Ball(p, r), Segment(segment)) => pair(*p, r + skin, segment.as_box(), false),
            (Form::Cuboid(c), Rounded(d, r)) => aligned(c, d, skin + r, false),
            (Form::Cuboid(c), Segment(segment)) => aligned(c, &segment.as_box(), skin, false),
            (Rounded(cuboid, r), Point(q)) => pair(*q, r + skin, *cuboid, true),
            (Rounded(cuboid, r), Ball(q, s)) => pair(*q, (r + skin) + s, *cuboid, true),
            (Rounded(c, r), Rounded(d, s)) => aligned(c, d, (r + skin) + s, true),
            (Rounded(c, r), Form::Cuboid(d)) => aligned(c, d, r + skin, false),
            (Rounded(c, r), Segment(segment)) => aligned(c, &segment.as_box(), r + skin, false),
            _ => None,
        }
    }

    /// Whether the shapes overlap (touching counts).
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn overlaps(&self) -> bool {
        in_rounded_aabb(self.cuboid.local(self.point), self.cuboid.half, self.radius)
    }

    /// How to part `a` from `b`, which it overlaps, by the shortest move: the unit normal out of
    /// `b`, and how far.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn penetration(&self) -> (Vec3, f32) {
        let (normal, depth) = ball_cuboid_penetration(self.point, self.radius, &self.cuboid);
        if self.swapped {
            (-normal, depth)
        } else {
            (normal, depth)
        }
    }

    /// How the point, moving at `vel`, first touches the box rounded by the radius from now on:
    /// as a capsule, if it is one.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn point_touch(&self, vel: Vec3) -> Option<Touch> {
        if self.capsule {
            ball_capsule_touch(self.point, self.radius, &self.cuboid, vel)
        } else {
            ball_cuboid_touch(self.point, self.radius, &self.cuboid, vel)
        }
    }

    /// How `a`, moving at `vel`, first touches `b` from now on.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn touch(&self, vel: Vec3) -> Option<Touch> {
        if self.swapped {
            self.point_touch(-vel).map(Touch::swapped)
        } else {
            self.point_touch(vel)
        }
    }

    /// How `a`, moving at `vel`, first touches `b` from now on, as [`touch`](Self::touch) finds
    /// it, but for a path beside an edge or a corner of a box that isn't a capsule's, as
    /// [`ball_cuboid_touch_by_faces`] has it: a capsule's own formula finds the touch at once.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn touch_by_faces(&self, vel: Vec3) -> Option<Found> {
        if self.swapped {
            self.point_touch_by_faces(-vel).map(Found::swapped)
        } else {
            self.point_touch_by_faces(vel)
        }
    }

    /// How the point, moving at `vel`, first touches the box rounded by the radius from now on,
    /// as [`point_touch`](Self::point_touch) finds it, but for a path beside an edge or a corner
    /// of a box that isn't a capsule's.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn point_touch_by_faces(&self, vel: Vec3) -> Option<Found> {
        if self.capsule {
            ball_capsule_touch(self.point, self.radius, &self.cuboid, vel).map(Found::Touch)
        } else {
            ball_cuboid_touch_by_faces(self.point, self.radius, &self.cuboid, vel)
        }
    }

    /// When `a`, moving at `vel`, first touches `b` from now on, as [`touch`](Self::touch)
    /// finds it, and when it last does.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn entry_and_exit(&self, vel: Vec3) -> Option<(f32, f32)> {
        let vel = if self.swapped { -vel } else { vel };
        if self.capsule {
            ball_capsule_entry_and_exit(self.point, self.radius, &self.cuboid, vel)
        } else {
            ball_cuboid_entry_and_exit(self.point, self.radius, &self.cuboid, vel)
        }
    }
}

/// A point where `a`, moved by `shift`, touches `b`, a [`RoundedPair`]'s shapes, with `normal`
/// the contact's normal: where a point or a ball touches, or where the boxes that the two round
/// would touch, turned the same way, once `a` has moved towards `b`, along the normal, by their
/// radii. A capsule's point is that far out from its box's.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn rounded_contact_point(a: &Form, b: &Form, shift: Vec3, normal: Vec3) -> Vec3 {
    use Form::{Ball, Point};
    match (a, b) {
        (_, Point(q)) => *q,
        (Point(p), _) => *p + shift,
        (_, Ball(q, r)) => *q + normal * *r,
        (Ball(p, r), _) => *p + shift - normal * *r,
        _ => {
            let core = |form: &Form| match form {
                Form::Rounded(cuboid, r) => (*cuboid, *r),
                Form::Cuboid(cuboid) => (*cuboid, 0.0),
                Form::Segment(segment) => (segment.as_box(), 0.0),
                _ => unreachable!("not a box, a segment or a capsule"),
            };
            let ((core_a, radius_a), (core_b, radius_b)) = (core(a), core(b));
            let shift = shift - normal * (radius_a + radius_b);
            core_b.touching(&core_a, shift) + normal * radius_b
        }
    }
}

/// A capsule's core, a segment, or a box or a segment, and the radius that rounds it.
struct Core {
    shape: CoreShape,
    radius: f32,
}

enum CoreShape {
    Segment(Segment),
    Cuboid(Cuboid),
}

impl Core {
    /// The core of a capsule, a box or a segment: `None` for any other form.
    fn of(form: &Form) -> Option<Self> {
        let (shape, radius) = match form {
            Form::Rounded(cuboid, r) => {
                // Its segment, from its center to either end, as the box has it.
                let end = cuboid.in_world(cuboid.half);
                let segment = Segment {
                    origin: cuboid.center,
                    ends: [-end, end],
                };
                (CoreShape::Segment(segment), *r)
            }
            Form::Cuboid(cuboid) => (CoreShape::Cuboid(*cuboid), 0.0),
            Form::Segment(segment) => (CoreShape::Segment(*segment), 0.0),
            _ => return None,
        };
        Some(Self { shape, radius })
    }
}

/// How to part `a` from `b`, a pair of [`is_pair`] that isn't a [`RoundedPair`], by the
/// shortest move, if it overlaps it (touching counts): the unit normal out of `b`, and how far.
/// Where every way square on to the segments parts them as soon, as for two that cross, the
/// normal is against `vel`, as far as that goes. `None` outside if the pair has no formula.
pub(super) fn way_out(a: &Form, b: &Form, vel: Vec3) -> Option<Option<(Vec3, f32)>> {
    let (core_a, core_b) = (Core::of(a)?, Core::of(b)?);
    let radius = core_a.radius + core_b.radius;
    Some(match (&core_a.shape, &core_b.shape) {
        (CoreShape::Segment(s), CoreShape::Segment(t)) => segments_way_out(s, t, radius, vel),
        (CoreShape::Segment(s), CoreShape::Cuboid(c)) => segment_cuboid_way_out(s, c, radius),
        (CoreShape::Cuboid(c), CoreShape::Segment(s)) => {
            segment_cuboid_way_out(s, c, radius).map(|(normal, depth)| (-normal, depth))
        }
        (CoreShape::Cuboid(_), CoreShape::Cuboid(_)) => return None,
    })
}

/// [`way_out`] for segments `a` and `b`, rounded by `radius` together: out from where they are
/// nearest, or where they cross, square on to both.
fn segments_way_out(a: &Segment, b: &Segment, radius: f32, vel: Vec3) -> Option<(Vec3, f32)> {
    let (w, e, f) = between(a, b);
    let (s, u) = nearest_between(w, e, f);
    // From `b`'s nearest point to `a`'s. Near where they cross, it is short, and rounding in how
    // far along each segment they are turns it: by 1e-3 rad, for segments 6 long 5e-4 apart. So
    // within a segment, it is square on to it, and within both, along their cross product.
    let within = |t: f32| 0.0 < t && t < 1.0;
    let n = e.cross(f);
    let near = w + e * s - f * u;
    let near = match (within(s), within(u)) {
        (true, true) if n.length_squared().is_normal() => n * (w.dot(n) / n.length_squared()),
        (true, _) => near - e * (near.dot(e) / e.length_squared()),
        (_, true) => near - f * (near.dot(f) / f.length_squared()),
        _ => near,
    };
    match length_and_direction(near) {
        Some((distance, normal)) => (distance <= radius).then_some((normal, radius - distance)),
        None => {
            let normal = match crate::cast::unit(e.cross(f)) {
                Some(n) if n.dot(vel) > 0.0 => -n,
                Some(n) => n,
                // Parallel, or `a` of one point: square on to the one that isn't.
                None => across(if e == Vec3::ZERO { f } else { e }, vel),
            };
            Some((normal, radius))
        }
    }
}

/// [`way_out`] for segment `a` and box `b`, rounded by `radius` together: the segment's way out
/// of the box, by the separating axis test, and `radius` more, if it is in it, and otherwise out
/// from the box's nearest point.
///
/// First, a face of the box that has the segment more than `radius` beyond it parts them at
/// once, as an axis of a polyhedron's does, where GJK took as long to find them apart as to find
/// how near they are. That is the box a character stands on, by its skin, and most of those
/// around it: a capsule's move on a ramp of 16 turned boxes (`slide3d`), which takes the way out
/// of each first, took 5.3 µs with GJK for each, and takes 2.4, and `collides` and `penetrates`
/// take 0.61 and 0.60 times their time under a `Transform3d`.
pub(super) fn segment_cuboid_way_out(a: &Segment, b: &Cuboid, radius: f32) -> Option<(Vec3, f32)> {
    let [p, q] = a.ends;
    let middle = b.local(a.origin + 0.5 * (p + q));
    let reach = b.turned_in(0.5 * (q - p)).abs() + b.half;
    if (middle.abs() - reach).max_element() > radius {
        return None;
    }
    if segment_overlap(a, b) {
        let (normal, depth) = segment_penetration(a, b);
        return Some((normal, depth + radius));
    }
    let pair = SegmentFromBox::new(a, b);
    let Some((near, _)) = nearest_to_origin(|dir| pair.segment(dir), |dir| pair.cuboid(dir)) else {
        // In it by rounding, where the separating axis test has them apart: touching.
        let (normal, _) = segment_penetration(a, b);
        return Some((normal, radius));
    };
    // `near` is from the segment's nearest point to the box's.
    let (distance, normal) = length_and_direction(-near)?;
    (distance <= radius).then_some((normal, radius - distance))
}

/// A segment and a box, from the box's center, so that GJK between them is as precise far from
/// the world's origin as near it: their support functions.
///
/// Each caller of GJK takes them by closures of its own, so that its instance of
/// [`nearest_to_origin`] has one caller, and is inlined into it: shared, it was a call in
/// [`segment_cuboid_way_out`].
struct SegmentFromBox {
    /// From the box's center to the segment's origin.
    from: Vec3,
    ends: [Vec3; 2],
    /// The box's axes, in the world.
    axes: [Vec3; 3],
    half: Vec3,
}

impl SegmentFromBox {
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(a: &Segment, b: &Cuboid) -> Self {
        Self {
            from: a.origin - b.center,
            ends: a.ends,
            axes: [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| b.in_world(axis)),
            half: b.half,
        }
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn segment(&self, dir: Vec3) -> Vec3 {
        let [p, q] = self.ends;
        self.from + if (q - p).dot(dir) > 0.0 { q } else { p }
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn cuboid(&self, dir: Vec3) -> Vec3 {
        let ([x, y, z], half) = (self.axes, self.half);
        x * half.x.copysign(dir.dot(x))
            + y * half.y.copysign(dir.dot(y))
            + z * half.z.copysign(dir.dot(z))
    }
}

/// A point where `a`, moved by `shift`, touches `b`, a pair that [`way_out`] has a formula for,
/// with `normal` the contact's normal: where their cores would touch, once `a` has moved towards
/// `b`, along the normal, by their radii, and `b`'s radius out from there. `shift` is the way out
/// that [`way_out`] gives, as the cast at rest takes it.
fn contact_point(a: &Form, b: &Form, shift: Vec3, normal: Vec3) -> Vec3 {
    let (Some(core_a), Some(core_b)) = (Core::of(a), Core::of(b)) else {
        unreachable!("not a capsule, a box or a segment");
    };
    let shift = shift - normal * (core_a.radius + core_b.radius);
    let point = match (&core_a.shape, &core_b.shape) {
        (CoreShape::Segment(s), CoreShape::Segment(t)) => {
            let moved = Segment {
                origin: s.origin + shift,
                ..*s
            };
            let (w, e, f) = between(&moved, t);
            let (_, u) = nearest_between(w, e, f);
            t.origin + t.ends[0] + f * u
        }
        (CoreShape::Segment(s), CoreShape::Cuboid(c)) => segment_cuboid_point(s, c, shift, normal),
        // The segment, moved the other way, against the box where it is: so the box has moved
        // by `shift` where they touch.
        (CoreShape::Cuboid(c), CoreShape::Segment(s)) => {
            segment_cuboid_point(s, c, -shift, -normal) + shift
        }
        (CoreShape::Cuboid(_), CoreShape::Cuboid(_)) => unreachable!("not a capsule's pair"),
    };
    point + normal * core_b.radius
}

/// [`segment_contact_point`], for segment `a` and box `b` as [`way_out`] parts them: where the
/// segment is outside the box, the way out is along GJK's distance between them, and the box's
/// point nearest the segment is where they touch once it is out. The normal is too rough there
/// for [`segment_contact_point`] to tell which of the box's faces, edges or corners faces the
/// segment: off by 4e-5 rad, it took a box's edge that a segment crosses for its corner, and put
/// the point 1.27 outside a capsule. So this finds that point again, as only a cast at rest takes
/// it, and [`way_out`] stays as `collides` and `penetrates` take it: with the point in its
/// answer, two turned capsules' `penetrates` took 1.08 times as long.
pub(super) fn segment_cuboid_point(a: &Segment, b: &Cuboid, shift: Vec3, normal: Vec3) -> Vec3 {
    let pair = SegmentFromBox::new(a, b);
    if !segment_overlap(a, b)
        && let Some((_, on_b)) = nearest_to_origin(|dir| pair.segment(dir), |dir| pair.cuboid(dir))
    {
        return b.center + on_b;
    }
    segment_contact_point(a, b, shift, normal)
}
