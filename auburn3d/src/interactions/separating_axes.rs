//! Two boxes turned different ways, and a segment against a box, by the separating axis test:
//! whether they overlap, the shortest move that parts them, the casts, and where a cast's shapes
//! touch, as 2D has them for its turned boxes and polygons.
//!
//! Two convex shapes overlap while their spans overlap along every axis that could separate
//! them. For two boxes, those are fifteen: the normals of the faces of each, three each, and
//! the cross products of an edge of each, nine. For a segment and a box, they are six: the
//! box's faces' normals, and the cross products of the segment with the box's edges. They are
//! the normals of the faces of the set of the moves that put `a` onto `b`, so `a`, moving at
//! `vel`, overlaps `b` while it is between the two faces of that set across each of them: a ray
//! through slabs, as a point through a box.
//!
//! It works in `b`'s frame, where `b`'s edges run along X, Y and Z, so that the cross product of
//! one of them with one of `a`'s edges, or with the segment, is exact. Each span is worked out
//! along the axis as found: where rounding turns an axis, as it does the cross product of two
//! edges that are nearly parallel, the test is still one of the shapes as they are, along that
//! axis. So the spans have no padding: the usual one widens the slab of two such edges by the
//! padding over the sine of their angle, and a cast hits early. Two parallel edges give an axis of
//! zero, along which the shapes always overlap, and the faces' axes test them.
//!
//! A cast whose shapes touch far along its path takes its contact again from nearby, by
//! [`from_nearby`]: its time is good to a rounding of how far `a` came, which is more than the
//! features that face each other are found by.
//!
//! Two turned boxes' tests, and the helpers that they share with a segment's, are
//! `#[inline(always)]`. The queries take two boxes turned different ways first, and only for
//! shapes and transformations that [can be](super::cast::can_be_turned_boxes) such boxes, so
//! that no other pair's code has the tests. Inlined, two turned boxes' `collides` took 32.7 ns
//! instead of 35.6, and `cast` 219 instead of 231 (#83). Left to LLVM, the helpers stayed calls,
//! and `collides` took 35.5 ns. Their contact point stays out of line: inlined, `cast` took as
//! long. A segment's tests stay out of line, as only a segment needs them, with the helpers
//! inlined into them: its `toi` against a box took 77.7 ns instead of 80.7.

use crate::algorithm::toi::nearest_to_origin;
use crate::cast::{CastHit, against, direction_and_speed, is_at_rest, unit};
use crate::interactions::cast::{Cuboid, Segment};
use crate::interactions::generic::length_and_direction;
use crate::transformation::product;
use crate::{Mat3, Vec2, Vec3, Vec3Swizzles};

/// Whether box `a` overlaps box `b`, turned a different way (touching counts).
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn overlap(a: &Cuboid, b: &Cuboid) -> bool {
    overlapping::<Pair>(a, b)
}

/// [`Collider::penetrates`](crate::collider::Collider::penetrates) for box `a` against box `b`,
/// turned a different way.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn penetrates(a: &Cuboid, b: &Cuboid) -> Option<Vec3> {
    overlap(a, b).then(|| {
        let (normal, depth) = penetration(a, b);
        normal * depth
    })
}

/// How to part box `a` from box `b`, turned a different way, which it overlaps, by the shortest
/// move, as [`least_overlap`] has it: the unit normal out of `b`, and how far.
#[cfg_attr(not(debug_assertions), inline(always))]
fn penetration(a: &Cuboid, b: &Cuboid) -> (Vec3, f32) {
    let (normal, depth) = least_overlap::<Pair>(a, b);
    (b.in_world(normal), depth)
}

/// When box `a`, moving at `vel`, overlaps box `b`, turned a different way, over all of time:
/// from when to when, or `None` if never. `toi` and `toi_and_exit` take theirs from it.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn span(a: &Cuboid, b: &Cuboid, vel: Vec3) -> Option<(f32, f32)> {
    slabs::<Pair>(a, b, vel).map(|span| (span.entry, span.exit))
}

/// [`Collider::cast`](crate::collider::Collider::cast) for box `a`, moving at `vel`, against box
/// `b`, turned a different way: when they first touch from now on, as [`span`] has it, the
/// normal of the slab that `a` enters last, and where they touch. If they overlap now, they part
/// by the shortest move instead.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn hit(a: &Cuboid, b: &Cuboid, vel: Vec3) -> Option<CastHit> {
    let (hit, _) = hit_by_slabs::<Pair>(a, b, vel, |a, shift, normal| {
        contact_point(a, b, shift, normal)
    })?;
    Some(hit)
}

/// Whether segment `a` overlaps box `b` (touching counts).
pub(super) fn segment_overlap(a: &Segment, b: &Cuboid) -> bool {
    overlapping::<SegmentInBox>(a, b)
}

/// How to part segment `a` from box `b`, which it overlaps, by the shortest move, as
/// [`least_overlap`] has it: the unit normal out of `b`, and how far.
pub(super) fn segment_penetration(a: &Segment, b: &Cuboid) -> (Vec3, f32) {
    let (normal, depth) = least_overlap::<SegmentInBox>(a, b);
    (b.in_world(normal), depth)
}

/// When segment `a`, moving at `vel`, overlaps box `b`, over all of time: from when to when, or
/// `None` if never.
pub(super) fn segment_span(a: &Segment, b: &Cuboid, vel: Vec3) -> Option<(f32, f32)> {
    slabs::<SegmentInBox>(a, b, vel).map(|span| (span.entry, span.exit))
}

/// [`hit`], for segment `a`, moving at `vel`, against box `b`: with how far `a` has moved where
/// they touch, by then or out along the normal.
pub(super) fn segment_hit(a: &Segment, b: &Cuboid, vel: Vec3) -> Option<(CastHit, Vec3)> {
    hit_by_slabs::<SegmentInBox>(a, b, vel, |a, shift, normal| {
        segment_contact_point(a, b, shift, normal)
    })
}

/// Whether `a` overlaps `b` (touching counts): whether their spans overlap along every axis.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn overlapping<P: Axes>(a: &P::A, b: &P::B) -> bool {
    P::new(a, b)
        .each_axis(Vec3::ZERO, |_, lo, hi, _| {
            (lo <= 0.0 && 0.0 <= hi).then_some(())
        })
        .is_some()
}

/// How to part `a` from `b`, which it overlaps, by the shortest move: along the axis on which
/// their spans overlap the least, the first of those that overlap as little. The unit normal
/// out of `b`, in `b`'s frame, and how far.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn least_overlap<P: Axes>(a: &P::A, b: &P::B) -> (Vec3, f32) {
    let mut best = (Vec3::X, f32::INFINITY);
    P::new(a, b).each_axis(Vec3::ZERO, |axis, lo, hi, _| {
        // An axis too short to have a direction is that of two parallel edges.
        if let Some((length, axis)) = length_and_direction(axis) {
            for way in [(axis, hi / length), (-axis, -lo / length)] {
                if way.1 < best.1 {
                    best = way;
                }
            }
        }
        Some(())
    });
    best
}

/// [`least_overlap`], if `a` overlaps `b` (touching counts), in one pass over the axes, which ends
/// at the first that parts them: `None` if one does.
pub(super) fn way_out<P: Axes>(a: &P::A, b: &P::B) -> Option<(Vec3, f32)> {
    let mut best = (Vec3::X, f32::INFINITY);
    P::new(a, b).each_axis(Vec3::ZERO, |axis, lo, hi, _| {
        if !(lo <= 0.0 && 0.0 <= hi) {
            return None;
        }
        if let Some((length, axis)) = length_and_direction(axis) {
            for way in [(axis, hi / length), (-axis, -lo / length)] {
                if way.1 < best.1 {
                    best = way;
                }
            }
        }
        Some(())
    })?;
    Some(best)
}

/// [`way_out`], for shapes that are no more than `near` apart along any axis: the way out of `b`
/// along the axis on which they overlap the least, or are the furthest apart, by less than 0 then.
/// `None` if they are further apart along one.
///
/// An axis has to have them overlap by `tolerance` less than those before it, so that where a face
/// lies on another but for a rounding, the normal is a face's, and stays the same one as they rock,
/// not the cross product of two of their edges.
pub(super) fn parting<P: Axes>(
    a: &P::A,
    b: &P::B,
    near: f32,
    tolerance: f32,
) -> Option<(Vec3, f32)> {
    let mut best = (Vec3::X, f32::INFINITY);
    P::new(a, b).each_axis(Vec3::ZERO, |axis, lo, hi, _| {
        // An axis too short to have a direction is that of two parallel edges.
        let Some((length, axis)) = length_and_direction(axis) else {
            return Some(());
        };
        for way in [(axis, hi / length), (-axis, -lo / length)] {
            if way.1 < best.1 - tolerance {
                best = way;
            }
        }
        (best.1 >= -near).then_some(())
    })?;
    Some((b.in_world(best.0), best.1))
}

/// [`parting`] for boxes `a` and `b`, however they are turned.
pub(super) fn boxes_parting(
    a: &Cuboid,
    b: &Cuboid,
    near: f32,
    tolerance: f32,
) -> Option<(Vec3, f32)> {
    parting::<Pair>(a, b, near, tolerance)
}

/// [`Collider::cast`](crate::collider::Collider::cast) for `a`, moving at `vel`, against box
/// `b`: when they first touch from now on, as [`slabs`] has it, the normal of the slab that `a`
/// enters last, and where they touch, by `contact_point`, from how far `a` has moved and the
/// normal. If they overlap now, they part by the shortest move instead. With the hit, how far
/// `a` has moved.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn hit_by_slabs<P: Axes>(
    a: &P::A,
    b: &P::B,
    vel: Vec3,
    contact_point: impl Fn(&P::A, Vec3, Vec3) -> Vec3,
) -> Option<(CastHit, Vec3)> {
    let span = slabs::<P>(a, b, vel).filter(|span| span.exit >= 0.0)?;
    let (time, normal, shift) = if span.entry > 0.0 {
        let shift = span.entry * vel;
        // A point touches where it is, whichever of the slabs it enters at once is the last.
        if const { !<P::A as Placed>::POINT }
            && is_far(shift, a.size() + b.size(), FAR)
            && let Some((normal, point)) = from_nearby::<P>(a, b, vel, shift, &contact_point)
        {
            let hit = CastHit {
                time: span.entry,
                normal,
                point,
            };
            return Some((hit, shift));
        }
        let normal = match unit(span.normal) {
            Some(normal) => b.in_world(normal),
            None => against(vel),
        };
        (span.entry, normal, shift)
    } else {
        let (normal, depth) = least_overlap::<P>(a, b);
        let normal = b.in_world(normal);
        (0.0, normal, depth * normal)
    };
    let point = contact_point(a, shift, normal);
    let hit = CastHit {
        time,
        normal,
        point,
    };
    Some((hit, shift))
}

/// How many times the shapes' size a cast's path to where they touch is, from which the
/// separating axis tests take its contact again from nearby, by [`from_nearby`], as 2D's do.
///
/// A rounding of a path that long is a twentieth of [`TOLERANCE`], which finds the features
/// that face each other. At all of it, from 84 sizes away, they were found short, and at a
/// sixth, from 7, a segment that met a box's edge beside a face 7e-5 rad from it was 3e-3 off
/// on a quarter of 2000 nudges.
pub(super) const FAR: f32 = 4.0;

/// Whether shapes of `size` that touch once `a` has moved by `shift` do so from far away: from
/// more than `times` their size.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn is_far(shift: Vec3, size: f32, times: f32) -> bool {
    shift.length_squared() > (times * size) * (times * size)
}

/// How `a`, moving at `vel`, touches `b` once it has moved by `shift`, from far away: the
/// contact's unit normal, out of `b`, and where they touch, by the same test from where `a` is
/// their size short of that. `None` if it doesn't first touch `b` from there, by rounding: the
/// contact is then the far test's.
///
/// A cast's time is good to a rounding of how far `a` came, and so is where `shift` puts it. So
/// the slab it enters last is picked by rounding among those it enters within that, each a
/// normal of its own, and the features that face each other, found within [`TOLERANCE`] of the
/// shapes' size, are found short once a rounding of the path is that much: a box's face that a
/// segment lies along, from 100 away, took the cross product of the segment and one of its
/// edges for the normal, 2e-5 rad from the face's, and the point was the box's corner, 0.40 off
/// the segment, on 85% of 2000 nudges of the box. From 1000 away or more, the point of 2.1% of
/// the randomized suite's casts between boxes, segments and polyhedra was past its slack, up to
/// 5.9 outside the moving shape, and of none from here, where the path's rounding is one of
/// the shapes' size. The time stays the far test's, which `toi` has too.
#[cold]
#[inline(never)]
fn from_nearby<P: Axes>(
    a: &P::A,
    b: &P::B,
    vel: Vec3,
    shift: Vec3,
    contact_point: &impl Fn(&P::A, Vec3, Vec3) -> Vec3,
) -> Option<(Vec3, Vec3)> {
    let (dir, _) = direction_and_speed(vel);
    let a = a.moved(shift - (a.size() + b.size()) * dir);
    let near = slabs::<P>(&a, b, vel).filter(|near| near.entry > 0.0 && near.exit >= 0.0)?;
    let normal = b.in_world(unit(near.normal)?);
    Some((normal, contact_point(&a, near.entry * vel, normal)))
}

/// A shape where its transformation puts it, which a cast from far away moves nearer, by
/// [`from_nearby`].
pub(super) trait Placed: Sized {
    /// Whether it is a point, which touches where it is.
    const POINT: bool = false;

    /// The shape moved by `shift`.
    fn moved(&self, shift: Vec3) -> Self;

    /// How far it reaches from where it is measured, along the axis of its frame it reaches the
    /// furthest along.
    fn size(&self) -> f32;
}

impl Placed for Vec3 {
    const POINT: bool = true;

    fn moved(&self, shift: Vec3) -> Self {
        *self + shift
    }

    fn size(&self) -> f32 {
        0.0
    }
}

impl Placed for Cuboid {
    fn moved(&self, shift: Vec3) -> Self {
        self.shifted(shift)
    }

    fn size(&self) -> f32 {
        self.half.max_element()
    }
}

impl Placed for Segment {
    fn moved(&self, shift: Vec3) -> Self {
        Self {
            origin: self.origin + shift,
            ..*self
        }
    }

    fn size(&self) -> f32 {
        let [p, q] = self.ends;
        p.abs().max(q.abs()).max_element()
    }
}

/// When `a`, moving at `vel`, overlaps `b`, over all of time.
pub(super) struct Span {
    pub(super) entry: f32,
    pub(super) exit: f32,
    /// Along the contact's normal at `entry`, out of `b`, in `b`'s frame, of any length.
    normal: Vec3,
}

impl Span {
    /// Overlapping for all of time, as no axis has them enter or leave: there is no entry, so no
    /// normal.
    const ALWAYS: Self = Self {
        entry: f32::NEG_INFINITY,
        exit: f32::INFINITY,
        normal: Vec3::ZERO,
    };
}

/// When `a`, moving at `vel`, overlaps box `b`, over all of time: from the latest time it enters
/// the slab across an axis to the soonest it leaves one, or `None` if never.
///
/// Two flat shapes touch for no time, as they pass through each other, and the slabs of two axes
/// square on to both have that moment a rounding apart: where they leave none, [`crossing`] has it.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn slabs<P: Axes>(a: &P::A, b: &P::B, vel: Vec3) -> Option<Span> {
    // At rest is at rest along every axis, however long.
    let vel = if is_at_rest(vel) {
        Vec3::ZERO
    } else {
        b.turned_in(vel)
    };
    let pair = P::new(a, b);
    let mut span = Span::ALWAYS;
    let meet = pair.each_axis(vel, |axis, lo, hi, speed| {
        let (entry, exit) = slab(lo, hi, speed)?;
        if entry > span.entry {
            span.entry = entry;
            // `a` enters through the side of the slab that it moves away from.
            span.normal = if speed > 0.0 { -axis } else { axis };
        }
        span.exit = span.exit.min(exit);
        (span.entry <= span.exit).then_some(())
    });
    if meet.is_none() {
        return crossing(&pair, vel, pair.flat()?);
    }
    Some(span)
}

/// When `a` and `b`, `pair`, both flat to `rounding`, pass through each other, over all of time,
/// with `a` moving at `vel`, in `b`'s frame: the moment they touch, or `None` if they miss each
/// other.
///
/// The moment is that of the first axis square on to both, along which they reach no further than
/// rounding, as far as every other axis has them overlap then, within `rounding`. Two shapes that
/// move along the plane they are both in meet side on, if at all, and cross no such axis.
#[cold]
#[inline(never)]
fn crossing<P: Axes>(pair: &P, vel: Vec3, rounding: f32) -> Option<Span> {
    let (mut first, mut last) = (f32::NEG_INFINITY, f32::INFINITY);
    let mut through = None;
    pair.each_axis(vel, |axis, lo, hi, speed| {
        let length = axis.length();
        let wider = rounding * length;
        let (entry, exit) = slab(lo - wider, hi + wider, speed)?;
        (first, last) = (first.max(entry), last.min(exit));
        let crosses = speed.abs() > ROUNDINGS * vel.length() * length;
        if through.is_none() && crosses && hi - lo <= 2.0 * wider {
            through = Some((0.5 * (lo + hi) / speed, if speed > 0.0 { -axis } else { axis }));
        }
        (first <= last).then_some(())
    })?;
    let (moment, normal) = through?;
    let moment = moment.max(first).min(last);
    Some(Span {
        entry: moment,
        exit: moment,
        normal,
    })
}

/// A few roundings of a number, as a fraction of it.
const ROUNDINGS: f32 = 8.0 * f32::EPSILON;

/// When something moving at `speed` along an axis is within `lo..=hi` of where it starts: from
/// when to when, unbounded both ways if it doesn't move, or `None` if never. A speed too small
/// for its reciprocal to be finite counts as not moving, as in 2D.
#[cfg_attr(not(debug_assertions), inline(always))]
fn slab(lo: f32, hi: f32, speed: f32) -> Option<(f32, f32)> {
    let inv = 1.0 / speed;
    if !inv.is_finite() {
        return (lo <= 0.0 && 0.0 <= hi).then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    let (a, b) = (lo * inv, hi * inv);
    Some(if a <= b { (a, b) } else { (b, a) })
}

/// A point where box `a`, moved by `shift`, touches box `b`, turned a different way, with
/// `normal` the contact's normal, out of `b`: where the face, edge or corner of each that faces
/// the other overlap, on `b`.
///
/// Where either is a corner, it is that corner. Where `b`'s is a face, `a`'s edge or face is
/// clipped to it, in its plane, and it is the middle of what is left, or for a face, the mean of
/// its corners. So too for `b`'s edge against `a`'s face. Two edges meet where they cross, or
/// for edges parallel, in the middle of where they run side by side. A face or an edge is as
/// found within rounding, as for 2D's polygons, so the point is within that of both boxes. Where
/// the two miss each other by more, it is `b`'s point [`nearest`] to `a`.
fn contact_point(a: &Cuboid, b: &Cuboid, shift: Vec3, normal: Vec3) -> Vec3 {
    let moved = Cuboid {
        center: a.center + shift,
        ..*a
    };
    let pair = Pair::new(&moved, b);
    let normal = b.turned_in(normal);
    let on_b = Facing::of(pair.half_b, normal);
    let on_a = Facing::of(pair.half_a, -pair.vector_in_a(normal));
    let p = pair.touching(&on_b, &on_a).clamp(-pair.half_b, pair.half_b);
    let tolerance = TOLERANCE * a.size().max(b.size());
    let p = if pair.a_holds(p, &on_a, normal, tolerance) {
        p
    } else {
        nearest(|dir| pair.support_a(dir), pair.half_b, normal, tolerance).unwrap_or(p)
    };
    b.center + b.in_world(p)
}

/// Where a shape with support function `support_a`, in the frame of the box of half size
/// `half_b`, touches that box across the unit vector `n`, out of it, where the face, edge or
/// corner of each that faces the other miss each other: the box's point nearest to the shape,
/// moved along `n` until it is `tolerance` apart from it, by GJK. `None` if they overlap even so.
///
/// Where an edge lies nearly along the other's face, the slabs across the face and across the
/// edge and one of the face's sides are entered within a rounding of each other, and either can
/// come out the last. Across the face, the edge is then a corner, which can be past the face's
/// side by a rounding over the edge's slope, and the box's point nearest that corner, as it was,
/// was off the shape by up to 0.19, for boxes of about 1 from 10 away and an edge a few times 1e-6
/// rad from the face. The normal is right to that angle, and so is the time. As for polyhedra,
/// in [`polyhedra`](super::polyhedra) (#146).
///
/// It is moved from where it is along `n`, not from where the time put it, as far from the
/// world's origin, that is good to more than the tolerance.
#[cold]
#[inline(never)]
fn nearest(
    support_a: impl Fn(Vec3) -> Vec3,
    half_b: Vec3,
    n: Vec3,
    tolerance: f32,
) -> Option<Vec3> {
    let support_b = |dir: Vec3| half_b.copysign(dir);
    let gap = (support_a(-n) - support_b(n)).dot(n);
    let apart = (tolerance - gap) * n;
    nearest_to_origin(|dir| support_a(dir) + apart, support_b).map(|(_, on_b)| on_b)
}

/// Two shapes, `a` and box `b`, in `b`'s frame, with the axes that could separate them.
///
/// The helpers above take `a` and `b`, and put them in `b`'s frame by [`Axes::new`] where they
/// need them, after `vel`: built first, two turned boxes' `toi` took 148 ns instead of 140, as
/// LLVM ordered the rest of it otherwise.
pub(super) trait Axes {
    /// The shape that is `a`.
    type A: Placed;
    /// The shape that is `b`, in whose frame the axes are.
    type B: Frame + Placed;

    fn new(a: &Self::A, b: &Self::B) -> Self;

    /// Each axis that could separate the shapes, with how far `a` can move along it from where
    /// it is, times its length, and still overlap `b`: from `lo` to `hi`, and how fast it moves
    /// along it at `vel`, in `b`'s frame, times its length too. Each goes to `along` until it
    /// gives `None`, which this then gives too.
    ///
    /// `b`'s faces come first, so that where several axes give as much, the normal chosen is a
    /// face's, of length 1.
    fn each_axis(
        &self,
        vel: Vec3,
        along: impl FnMut(Vec3, f32, f32, f32) -> Option<()>,
    ) -> Option<()>;

    /// A few roundings of how far the two are from each other and reach, if both are flat within
    /// that, as a pane and a card are, and `None` if either has a thickness.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn flat(&self) -> Option<f32> {
        None
    }
}

/// [`Axes::flat`], of two shapes `apart` from each other, that reach `most` together at most, and
/// are `least` thick.
#[cfg_attr(not(debug_assertions), inline(always))]
fn flat_within(apart: Vec3, most: f32, least: f32) -> Option<f32> {
    let rounding = ROUNDINGS * (apart.abs().max_element() + most);
    (least <= rounding).then_some(rounding)
}

/// A shape's frame, in which the separating axis test works: how it turns vectors.
pub(super) trait Frame {
    /// A vector `v` in the world, turned into the frame.
    fn turned_in(&self, v: Vec3) -> Vec3;

    /// A vector `v` in the frame, turned back into the world.
    fn in_world(&self, v: Vec3) -> Vec3;
}

impl Frame for Cuboid {
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn turned_in(&self, v: Vec3) -> Vec3 {
        Cuboid::turned_in(self, v)
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn in_world(&self, v: Vec3) -> Vec3 {
        Cuboid::in_world(self, v)
    }
}

/// Two boxes, `a` and `b`, in `b`'s frame.
struct Pair {
    /// From `b`'s center to `a`'s.
    offset: Vec3,
    /// Where `a` turns X, Y and Z: along its edges.
    axes: [Vec3; 3],
    half_a: Vec3,
    half_b: Vec3,
}

impl Axes for Pair {
    type A = Cuboid;
    type B = Cuboid;

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(a: &Cuboid, b: &Cuboid) -> Self {
        let turn = Mat3::from_quat(product(b.rot.inverse(), a.rot));
        Self {
            offset: b.local(a.center),
            axes: [turn.x_axis, turn.y_axis, turn.z_axis],
            half_a: a.half,
            half_b: b.half,
        }
    }

    /// `b`'s faces come first, then `a`'s, then the edges.
    ///
    /// The numbers are worked out three axes at a time: `a`'s three, and for each of `b`'s
    /// edges, its cross products with `a`'s three. They come from `rows`, `b`'s axes in `a`'s
    /// frame: the `j`th component of `rows[i]` is the `i`th of `a`'s axis `j`.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn each_axis(
        &self,
        vel: Vec3,
        mut along: impl FnMut(Vec3, f32, f32, f32) -> Option<()>,
    ) -> Option<()> {
        let Pair {
            offset,
            axes,
            half_a,
            half_b,
        } = *self;
        let rows = Mat3::from_cols(axes[0], axes[1], axes[2]).transpose();
        let rows = [rows.x_axis, rows.y_axis, rows.z_axis];
        // `reach` is how far the two boxes reach along `axis` together, and `d` how far `a`'s
        // center is along it from `b`'s, both times its length.
        let mut test =
            |axis: Vec3, reach: f32, d: f32, speed: f32| along(axis, -reach - d, reach - d, speed);
        // Along each of `b`'s axes, `a` reaches as far as its own axes take it.
        for i in 0..3 {
            let reach = half_b[i] + half_a.dot(rows[i].abs());
            test(Vec3::AXES[i], reach, offset[i], vel[i])?;
        }
        let [x, y, z] = rows;
        let reach_b = half_b.x * x.abs() + half_b.y * y.abs() + half_b.z * z.abs();
        let d = offset.x * x + offset.y * y + offset.z * z;
        let speed = vel.x * x + vel.y * y + vel.z * z;
        for j in 0..3 {
            test(axes[j], half_a[j] + reach_b[j], d[j], speed[j])?;
        }
        for i in 0..3 {
            // The cross product of `b`'s axis `i` with `a`'s axis `j` is exact, as `b`'s is X, Y
            // or Z: it is `-v[j]` along `b`'s axis `i1` and `u[j]` along `i2`.
            let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
            let (u, v) = (rows[i1], rows[i2]);
            let d = offset[i2] * u - offset[i1] * v;
            let speed = vel[i2] * u - vel[i1] * v;
            let reach_b = half_b[i1] * v.abs() + half_b[i2] * u.abs();
            // Along the cross product, `a`'s axis `j1` reaches `u × v` at `j2`, and its axis
            // `j2` reaches it at `j1`: `u[j] v[j1] - u[j1] v[j]` is the dot product.
            let c = u.cross(v).abs();
            let reach_a = half_a.yzx() * c.zxy() + half_a.zxy() * c.yzx();
            for j in 0..3 {
                let mut axis = Vec3::ZERO;
                (axis[i1], axis[i2]) = (-v[j], u[j]);
                test(axis, reach_b[j] + reach_a[j], d[j], speed[j])?;
            }
        }
        Some(())
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn flat(&self) -> Option<f32> {
        let (a, b) = (self.half_a, self.half_b);
        flat_within(self.offset, a.max_element() + b.max_element(), a.min_element() + b.min_element())
    }
}

impl Pair {
    /// A point of `a`'s frame in `b`'s.
    fn point_of_a(&self, p: Vec3) -> Vec3 {
        self.offset + self.vector_of_a(p)
    }

    /// A vector of `a`'s frame in `b`'s.
    fn vector_of_a(&self, v: Vec3) -> Vec3 {
        self.axes[0] * v.x + self.axes[1] * v.y + self.axes[2] * v.z
    }

    /// A vector of `b`'s frame in `a`'s.
    fn vector_in_a(&self, v: Vec3) -> Vec3 {
        Vec3::from_array(self.axes.map(|axis| axis.dot(v)))
    }

    /// `a`'s point furthest along `dir`, in `b`'s frame.
    fn support_a(&self, dir: Vec3) -> Vec3 {
        self.point_of_a(self.half_a.copysign(self.vector_in_a(dir)))
    }

    /// Whether `a` holds `p`, a point of `b`, within `tolerance`, but for how far it is from
    /// `on_a`, `a`'s face, edge or corner that faces `b`, along the contact's normal `n`: that is a
    /// rounding of where the shapes are, which can be more than the tolerance.
    fn a_holds(&self, p: Vec3, on_a: &Facing, n: Vec3, tolerance: f32) -> bool {
        let p = p + n * (self.point_of_a(on_a.center) - p).dot(n);
        let beyond = self.vector_in_a(p - self.offset).abs() - self.half_a;
        beyond.max_element() <= tolerance
    }

    /// Where `b`'s face, edge or corner `on_b` overlaps `a`'s `on_a`, which touch, as
    /// [`contact_point`] has it: in `b`'s frame.
    fn touching(&self, on_b: &Facing, on_a: &Facing) -> Vec3 {
        let (at_b, at_a) = (on_b.center, self.point_of_a(on_a.center));
        match (on_b.spans, on_a.spans) {
            (Spans::Corner, _) => at_b,
            (_, Spans::Corner) => at_a,
            (Spans::Face(u, w), _) => {
                let fixed = 3 - u - w;
                let limits = [(u, self.half_b[u]), (w, self.half_b[w])];
                let mut p = match on_a.spans {
                    Spans::Edge(j) => {
                        let dir = self.axes[j];
                        at_a + dir * clip_middle(at_a, dir, self.half_a[j], limits)
                    }
                    _ => {
                        let (x, y) = on_a.sides(self.half_a);
                        let (x, y) = (self.vector_of_a(x), self.vector_of_a(y));
                        let corners = [x + y, y - x, -x - y, x - y]
                            .map(|corner| at_a + corner)
                            .map(|corner| Vec2::new(corner[u], corner[w]));
                        let half = Vec2::new(self.half_b[u], self.half_b[w]);
                        let middle =
                            overlap_middle(corners, half).unwrap_or(Vec2::new(at_a[u], at_a[w]));
                        let mut p = Vec3::ZERO;
                        (p[u], p[w]) = (middle.x, middle.y);
                        p
                    }
                };
                // On `b`'s face.
                p[fixed] = at_b[fixed];
                p
            }
            (Spans::Edge(k), Spans::Face(j1, j2)) => {
                // In `a`'s frame, where its face runs along two of its axes.
                let from = self.vector_in_a(at_b - self.offset);
                let dir = self.vector_in_a(Vec3::AXES[k]);
                let limits = [(j1, self.half_a[j1]), (j2, self.half_a[j2])];
                at_b + Vec3::AXES[k] * clip_middle(from, dir, self.half_b[k], limits)
            }
            (Spans::Edge(k), Spans::Edge(j)) => {
                let (dir, reach) = (self.axes[j], self.half_a[j]);
                at_b + Vec3::AXES[k] * edges_meet(k, at_b, self.half_b[k], at_a, dir, reach)
            }
        }
    }
}

/// A segment, `a`, and a box, `b`, in `b`'s frame.
struct SegmentInBox {
    /// From `b`'s center to the segment's middle.
    middle: Vec3,
    /// From the segment's middle to its second end.
    half: Vec3,
    half_b: Vec3,
}

impl Axes for SegmentInBox {
    type A = Segment;
    type B = Cuboid;

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(a: &Segment, b: &Cuboid) -> Self {
        let [p, q] = a.ends;
        Self {
            // From `b`'s center to the segment's origin first, so that it is as precise far from
            // the world's origin as near it.
            middle: b.turned_in(a.origin - b.center + 0.5 * (p + q)),
            half: b.turned_in(0.5 * (q - p)),
            half_b: b.half,
        }
    }

    /// `b`'s faces come first, then the cross products of `b`'s edges with the segment: `b`'s
    /// axis `i` crossed with the segment is `-half[i2]` along `b`'s axis `i1` and `half[i1]`
    /// along `i2`, exactly. The segment reaches nowhere along those, as it is square on to
    /// them.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn each_axis(
        &self,
        vel: Vec3,
        mut along: impl FnMut(Vec3, f32, f32, f32) -> Option<()>,
    ) -> Option<()> {
        let SegmentInBox {
            middle,
            half,
            half_b,
        } = *self;
        // `reach` is how far the two reach along `axis` together, and `d` how far the segment's
        // middle is along it from `b`'s center, both times its length.
        let mut test =
            |axis: Vec3, reach: f32, d: f32, speed: f32| along(axis, -reach - d, reach - d, speed);
        for i in 0..3 {
            test(Vec3::AXES[i], half_b[i] + half[i].abs(), middle[i], vel[i])?;
        }
        for i in 0..3 {
            let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
            let mut axis = Vec3::ZERO;
            (axis[i1], axis[i2]) = (-half[i2], half[i1]);
            let reach = half_b[i1] * half[i2].abs() + half_b[i2] * half[i1].abs();
            test(axis, reach, axis.dot(middle), axis.dot(vel))?;
        }
        Some(())
    }

    /// A segment has no thickness, so as the box is.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn flat(&self) -> Option<f32> {
        let (half, b) = (self.half.abs(), self.half_b);
        flat_within(self.middle, half.max_element() + b.max_element(), b.min_element())
    }
}

/// A point where segment `a`, moved by `shift`, touches box `b`, with `normal` the contact's
/// normal, out of `b`: where the segment's end or the segment itself, if it lies square on to
/// the normal, overlaps the face, edge or corner of `b` that faces it, on `b`, as
/// [`contact_point`] has it for two boxes, or the box's point [`nearest`] to the segment, if
/// those miss each other.
pub(super) fn segment_contact_point(a: &Segment, b: &Cuboid, shift: Vec3, normal: Vec3) -> Vec3 {
    let moved = Segment {
        origin: a.origin + shift,
        ..*a
    };
    let SegmentInBox {
        middle,
        half,
        half_b,
    } = SegmentInBox::new(&moved, b);
    let normal = b.turned_in(normal);
    let (along, reach) = (half.dot(normal), half.length());
    // Square on to the normal within rounding, as a box's face is in [`Facing::of`]: the segment
    // itself faces `b`, as far as it reaches either way from its middle.
    let (at_a, dir, reach) = if reach > 0.0 && 2.0 * along.abs() <= TOLERANCE * reach {
        (middle, half / reach, reach)
    } else {
        // The end nearer `b` along the normal, or the middle of a segment of one point.
        (middle - half * along.signum(), Vec3::ZERO, 0.0)
    };
    let p = if reach > 0.0 {
        let on_b = Facing::of(half_b, normal);
        let at_b = on_b.center;
        match on_b.spans {
            Spans::Corner => at_b,
            Spans::Face(u, w) => {
                let limits = [(u, half_b[u]), (w, half_b[w])];
                let mut p = middle + dir * clip_middle(middle, dir, reach, limits);
                // On `b`'s face.
                let fixed = 3 - u - w;
                p[fixed] = at_b[fixed];
                p
            }
            Spans::Edge(k) => {
                at_b + Vec3::AXES[k] * edges_meet(k, at_b, half_b[k], middle, dir, reach)
            }
        }
    } else {
        at_a
    };
    let p = p.clamp(-half_b, half_b);
    // Whether the segment holds it, but for how far it is from it along the normal, as for a box
    // in [`Pair::a_holds`].
    let off = p - at_a;
    let off = off - normal * off.dot(normal);
    let off = off - dir * off.dot(dir).clamp(-reach, reach);
    let tolerance = TOLERANCE * half.length().max(b.size());
    let p = if off.length_squared() <= tolerance * tolerance {
        p
    } else {
        let support = |dir: Vec3| middle + half * half.dot(dir).signum();
        nearest(support, half_b, normal, tolerance).unwrap_or(p)
    };
    b.center + b.in_world(p)
}

/// As found within rounding, as a fraction of a box's size: as for 2D's polygons.
pub(super) const TOLERANCE: f32 = 1e-5;

/// The face, edge or corner of a box that faces a direction, in the box's frame.
pub(super) struct Facing {
    spans: Spans,
    center: Vec3,
}

/// Which of a box's axes its face, edge or corner runs along.
#[derive(Clone, Copy)]
enum Spans {
    Corner,
    Edge(usize),
    Face(usize, usize),
}

impl Facing {
    /// The face, edge or corner of a box of half size `half` that faces the unit vector `m`, in
    /// its frame.
    ///
    /// It runs along an axis if the box's two faces across that axis are as far along `m`, within
    /// rounding, and the box is thicker than that along it: a flat box's face, which faces `m`, is the
    /// pane that it is, and its edge, a side of that, and not a face of no height, which would hold
    /// every point along it. It never runs along all three: `m` is at least 0.57 along one, and a box
    /// thicker than rounding there has its two faces that much of its thickness apart along `m`.
    pub(super) fn of(half: Vec3, m: Vec3) -> Self {
        let reach = half * m.abs();
        let flat = TOLERANCE * half.max_element();
        let runs = |k: usize| 2.0 * reach[k] <= flat && half[k] > flat;
        let spans = match [0, 1, 2].map(runs) {
            [false, false, false] => Spans::Corner,
            [true, false, false] => Spans::Edge(0),
            [false, true, false] => Spans::Edge(1),
            [false, false, true] => Spans::Edge(2),
            [true, true, _] => Spans::Face(0, 1),
            [true, false, true] => Spans::Face(0, 2),
            [false, true, true] => Spans::Face(1, 2),
        };
        let center =
            Vec3::from_array([0, 1, 2].map(|k| if runs(k) { 0.0 } else { half[k].copysign(m[k]) }));
        Self { spans, center }
    }

    /// Its corners, in the box's frame, of half size `half`: one for a corner, two for an edge,
    /// four for a face, and how many.
    pub(super) fn corners(&self, half: Vec3) -> ([Vec3; 4], usize) {
        let along = |k: usize| Vec3::AXES[k] * half[k];
        let c = self.center;
        match self.spans {
            Spans::Corner => ([c; 4], 1),
            Spans::Edge(k) => ([c - along(k), c + along(k), c, c], 2),
            Spans::Face(u, w) => {
                let (x, y) = (along(u), along(w));
                ([c - x - y, c + x - y, c + x + y, c - x + y], 4)
            }
        }
    }

    /// For a face, the half sides along its two axes, in the box's frame.
    fn sides(&self, half: Vec3) -> (Vec3, Vec3) {
        let Spans::Face(u, w) = self.spans else {
            unreachable!("not a face")
        };
        (Vec3::AXES[u] * half[u], Vec3::AXES[w] * half[w])
    }
}

/// The middle of the part of the segment through `from` along `dir`, `half` either way, whose
/// coordinate `k` is within `limit` of 0, for each `(k, limit)` of `limits`: how far along `dir`
/// it is. Where rounding leaves no part, it is between where the part would start and end, and
/// never past the segment's ends.
fn clip_middle(from: Vec3, dir: Vec3, half: f32, limits: [(usize, f32); 2]) -> f32 {
    let (mut lo, mut hi) = (-half, half);
    for (k, limit) in limits {
        // Square on to the coordinate, the segment is within the limit all along, as they
        // touch.
        if dir[k] != 0.0 {
            let (s, t) = ((-limit - from[k]) / dir[k], (limit - from[k]) / dir[k]);
            lo = lo.max(s.min(t));
            hi = hi.min(s.max(t));
        }
    }
    (0.5 * (lo + hi)).max(-half).min(half)
}

/// The middle of where the convex quadrilateral through `corners` overlaps the rectangle at the
/// origin with half size `half`: the mean of the corners of the overlap, or `None` where
/// rounding leaves none.
///
/// The quadrilateral is clipped by each side of the rectangle in turn, which adds a corner at
/// most.
fn overlap_middle(corners: [Vec2; 4], half: Vec2) -> Option<Vec2> {
    let mut polygon = [Vec2::ZERO; 8];
    polygon[..4].copy_from_slice(&corners);
    let mut len = 4;
    for (k, side) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
        // How far a point is beyond the side.
        let beyond = |p: Vec2| side * p[k] - half[k];
        let mut clipped = [Vec2::ZERO; 8];
        let mut n = 0;
        // A corner more than a convex polygon would have is rounding's, and is dropped.
        let mut keep = |p: Vec2| {
            if n < clipped.len() {
                clipped[n] = p;
                n += 1;
            }
        };
        for i in 0..len {
            let (p, q) = (polygon[i], polygon[(i + 1) % len]);
            let (dp, dq) = (beyond(p), beyond(q));
            if dp <= 0.0 {
                keep(p);
            }
            if (dp < 0.0 && dq > 0.0) || (dp > 0.0 && dq < 0.0) {
                keep(p + (q - p) * (dp / (dp - dq)));
            }
        }
        (polygon, len) = (clipped, n);
        if len == 0 {
            return None;
        }
    }
    Some(polygon[..len].iter().sum::<Vec2>() / len as f32)
}

/// Where `b`'s edge along its axis `k`, through `at_b`, `half` either way, meets `a`'s edge,
/// through `from` along the unit vector `dir`, `reach` either way, both in `b`'s frame: how far
/// along `b`'s edge.
///
/// That is the point of `b`'s edge nearest to `a`'s, which they cross at as they touch, kept to
/// where `a`'s edge runs beside `b`'s: for edges parallel to within rounding, the middle of that.
fn edges_meet(k: usize, at_b: Vec3, half: f32, from: Vec3, dir: Vec3, reach: f32) -> f32 {
    let r = from - at_b;
    let along = dir[k];
    let (lo, hi) = (
        (r[k] - reach * along.abs()).max(-half),
        (r[k] + reach * along.abs()).min(half),
    );
    if lo > hi {
        return 0.5 * (lo + hi);
    }
    // Square on to `b`'s edge, `a`'s runs as far as the sine of the angle between them.
    let (k1, k2) = ((k + 1) % 3, (k + 2) % 3);
    let sine_squared = dir[k1] * dir[k1] + dir[k2] * dir[k2];
    if sine_squared <= 16.0 * f32::EPSILON * f32::EPSILON {
        return 0.5 * (lo + hi);
    }
    // Along `a`'s edge, to the point nearest to `b`'s, from what is square on to `b`'s alone.
    let s = -(r[k1] * dir[k1] + r[k2] * dir[k2]) / sine_squared;
    (r[k] + along * s).clamp(lo, hi)
}
