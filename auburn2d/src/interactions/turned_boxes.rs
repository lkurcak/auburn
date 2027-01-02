//! Two boxes turned different ways, by the separating axis test: whether they overlap, the
//! shortest move that parts them, the casts, and where they touch, as 3D has them for its
//! turned boxes.
//!
//! Two convex shapes overlap while their spans overlap along every axis that could separate
//! them: for two boxes, the normals of the sides of each, two each. Along each of them, `a`
//! overlaps `b` while its center is no further from `b`'s than the two boxes reach together. So
//! `a` overlaps `b` while its center is in two boxes that don't turn: in `b`'s frame, one of
//! half size their reach along `b`'s axes, and in `a`'s frame, one of half size their reach
//! along `a`'s. Each is then the test of a point and a box that doesn't turn, as for two boxes
//! turned the same way: the point in the box, the way out through its nearest side, and the
//! slab test of a ray through it, read from now on.
//!
//! It works from `b`'s frame, where `b`'s axes are X and Y and `a`'s are `a`'s rotation after
//! the inverse of `b`'s, and takes `a`'s frame from there by that rotation, as 3D's works in
//! `b`'s. 2D has no cross products of edges to round, so this is as exact as the polygons'
//! test, in the world from `b`'s center, which polygons keep: in `b`'s frame, a polygon's
//! vertices would turn on every call.
//!
//! Each query takes them first, by [`of`], after an `if` on [`can_be`], which rustc settles for
//! each pair of types, so that no other pair's code has the test, and the matches on the pair's
//! forms leave them out. Out of line, the boxes reached the test through memory, read back with
//! loads wider than the stores that put them there, which stalled: `collides` took 16.8 ns
//! instead of 3.9 (#72). So every test here is `#[inline(always)]`. Reached from those matches,
//! as they were until #84, the span that `toi_and_exit` takes, and the contact point, stayed
//! calls: inlined there, the span changed the loops of 2D ball–ball and point–ball `toi`, which
//! never run it, by a branch. Inlined since, they leave the other pairs' loops as they were, and
//! two turned boxes' `cast` takes 34.7 ns instead of 38.7, and `toi_and_exit` 16.2, as before.

use crate::Rotation2d;
use crate::Vec2;
use crate::cast::{CastHit, direction_and_speed, is_at_rest};
use crate::collider::Collider;
use crate::interactions::cast::{
    FACING_TOLERANCE, Form, ROUNDINGS, Rect, Touch, is_far, later, slab_times, unbounded,
};
use crate::interactions::generic::nearest_side;
use crate::shape::Shape;
use crate::transformation::Transformation2d;
use std::hint::select_unpredictable;

/// Whether shapes `S1` and `S2`, under `T1` and `T2`, can be two boxes turned different ways:
/// whether both can be boxes and one of the transformations can turn its shape.
///
/// Each query takes such boxes first, by [`of`], after an `if` on this, in an inline `const`,
/// so that rustc leaves the test out of every other pair's code before LLVM sees it, as 3D's
/// queries do since #83.
pub(super) const fn can_be<S1, S2, T1, T2>() -> bool
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    S1::BOX.0 && S2::BOX.0 && (T1::TURNS.0 || T2::TURNS.0)
}

/// The boxes of forms `a` and `b`, if they are two boxes turned different ways, which each query
/// takes first, if [`can_be`] says they can be. The matches on the pair's forms leave them out.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn of<'f>(a: &'f Form<'_>, b: &'f Form<'_>) -> Option<(&'f Rect, &'f Rect)> {
    match (a, b) {
        (Form::Rect(a), Form::Rect(b)) if a.rot != b.rot => Some((a, b)),
        _ => None,
    }
}

/// Whether box `a` overlaps box `b`, turned a different way (touching counts).
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn overlap(a: &Rect, b: &Rect) -> bool {
    let pair = Pair::new(a, b);
    // Both frames at once, with no branch for either.
    (pair.offset_b.abs().cmple(pair.reach_b) & pair.offset_a.abs().cmple(pair.reach_a)).all()
}

/// How to part box `a` from box `b`, turned a different way, by the shortest move, if it
/// overlaps it (touching counts): the unit normal out of `b`, and how far.
///
/// `a` overlaps `b` if its center is no less than 0 deep in both boxes of [`Pair`], through
/// the side of either it is the least deep through, which is the way out: so this tests the
/// least depth, once, as the boxes turned the same way do.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn way_out(a: &Rect, b: &Rect) -> Option<(Vec2, f32)> {
    let pair = Pair::new(a, b);
    let (normal, depth) = pair.way_out();
    (depth >= 0.0).then(|| (b.in_world(normal), depth))
}

/// How to part box `a` from box `b`, turned a different way, which it overlaps, by the shortest
/// move: along the axis on which their spans overlap the least, the first of `b`'s and then
/// `a`'s that overlap as little. The unit normal out of `b`, and how far.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn penetration(a: &Rect, b: &Rect) -> (Vec2, f32) {
    let (normal, depth) = Pair::new(a, b).way_out();
    (b.in_world(normal), depth)
}

/// How box `a`, moving at `vel`, first touches box `b`, turned a different way, from now on:
/// when, and the normal of the side of the slab that it enters last, out of `b`, or that it
/// overlaps `b` already. `None` if never.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn touch(a: &Rect, b: &Rect, vel: Vec2) -> Option<Touch> {
    let pair = Pair::new(a, b);
    let (vel_b, vel_a) = pair.velocities(b, vel);
    let slabs = Slabs::of(&pair, slack(a, b), vel_b, vel_a);
    let (entry, exit) = slabs.entry_and_exit();
    if entry > exit {
        return None;
    }
    // The time is never NaN or -0, as `entry_and_exit` has it for the boxes turned the same way.
    if entry <= 0.0 {
        return Some(Touch::Overlapping);
    }
    // Out of the side of the slab it enters last, against its velocity along that slab's axis,
    // the first of `b`'s and then `a`'s where it enters several at once. Which slab that is is
    // a toss-up, so it is picked by selects between 1 and 0, as `nearest_side` picks a side.
    let side = |near: Vec2, vel: Vec2| {
        let along_x = select_unpredictable(near.x >= near.y, 1.0, 0.0);
        -Vec2::ONE.copysign(vel) * Vec2::new(along_x, 1.0 - along_x)
    };
    let along_b = select_unpredictable(latest(slabs.near_b) >= latest(slabs.near_a), 1.0, 0.0);
    let side_b = side(slabs.near_b, vel_b);
    let side_a = pair.turn * side(slabs.near_a, vel_a);
    // `+ 0.0` makes -0 +0, as in `nearest_side`.
    let normal = side_b * along_b + side_a * (1.0 - along_b) + 0.0;
    Some(Touch::At {
        time: entry,
        normal: b.in_world(normal),
    })
}

/// [`Collider::cast`](crate::collider::Collider::cast) for box `a`, moving at `vel`, against box
/// `b`, turned a different way: when they first touch from now on, as [`touch`] has it, and
/// where. If they overlap now, they part by the shortest move instead. `colliders` are the
/// boxes', for [`hit_from_far`], which takes the boxes that are far apart.
///
/// They are far apart by where they are now, not by how far `a` has come where they touch, as
/// the polygons' test has it: the path is that to within their size, and two turned boxes'
/// `cast` took 1.07 times as long by the path, and takes 1.01 by this. It is asked only once
/// they touch: asked first, boxes that are far apart, most of a level to a game that casts
/// against all of it, took 1.7 times as long to miss.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn hit<S1, S2, T1, T2>(
    a: &Rect,
    b: &Rect,
    colliders: (&Collider<'_, S1, T1>, &Collider<'_, S2, T2>),
    vel: Vec2,
) -> Option<CastHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    Some(match touch(a, b, vel)? {
        Touch::At { time, normal } => {
            if is_far(a.center - b.center, size(a, b)) {
                return Some(hit_from_far(*colliders.0, *colliders.1, vel, time, normal));
            }
            CastHit {
                time,
                normal,
                point: contact_point(a, b, time * vel, normal),
            }
        }
        Touch::Overlapping => {
            let (normal, depth) = penetration(a, b);
            CastHit {
                time: 0.0,
                normal,
                point: contact_point(a, b, depth * normal, normal),
            }
        }
    })
}

/// The size of boxes `a` and `b` together: no less than how far they reach from their centers
/// along x or along y.
#[cfg_attr(not(debug_assertions), inline(always))]
fn size(a: &Rect, b: &Rect) -> f32 {
    let half = a.half + b.half;
    half.x + half.y
}

/// [`hit`] for two boxes turned different ways that touch at `time`, from far away: the
/// contact's unit normal, out of `b`, and where they touch, by the same test from where `a` is
/// their size short of that, and by `normal`, the far test's, only if it doesn't first touch
/// `b` from there, by rounding. As the polygons' test has it, past the same
/// [`FAR`](crate::interactions::cast::FAR): from 1e5 away, the point of two boxes was 1.4
/// outside the one at rest, and past 0.1 on every one of 2000 nudges of the other.
///
/// It takes the colliders, by value, and finds the boxes again: what a call takes by reference
/// is in memory on every pass, though none of the benchmark's pairs comes here. Handed the
/// boxes, two turned boxes' `cast` took 1.10 times as long, and handed the colliders by
/// reference, boxes 40 apart took 1.16 times as long to miss, not 1.09. It gives the whole hit:
/// with the contact alone, for a hit already made, `cast` took 1.20 times as long.
#[cold]
#[inline(never)]
fn hit_from_far<S1, S2, T1, T2>(
    a: Collider<'_, S1, T1>,
    b: Collider<'_, S2, T2>,
    vel: Vec2,
    time: f32,
    normal: Vec2,
) -> CastHit
where
    S1: Shape,
    S2: Shape,
    T1: Transformation2d,
    T2: Transformation2d,
{
    let (x, y) = (Form::of(&a), Form::of(&b));
    let Some((a, b)) = of(&x, &y) else {
        unreachable!("two boxes turned different ways, as `hit` found them")
    };
    let (dir, _) = direction_and_speed(vel);
    let shift = time * vel;
    let near = a.shifted(shift - size(a, b) * dir);
    let (normal, point) = match touch(&near, b, vel) {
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

/// When box `a`, moving at `vel`, first touches box `b`, turned a different way, from now on, as
/// [`touch`] finds it, without the contact's normal. `None` if never.
///
/// Whether they do is about even, for boxes at random, and so it is picked by a select, here and
/// in [`entry_and_exit`]: by [`touch`], with a branch, `toi` took 1.46 times as long.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn entry(a: &Rect, b: &Rect, vel: Vec2) -> Option<f32> {
    let (entry, exit) = times(a, b, vel);
    select_unpredictable(entry <= exit, Some(entry), None)
}

/// When box `a`, moving at `vel`, first touches box `b`, turned a different way, from now on,
/// as [`touch`] finds it, and when it last does: ∞ if it never leaves, as at rest. `None` if
/// never.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn entry_and_exit(a: &Rect, b: &Rect, vel: Vec2) -> Option<(f32, f32)> {
    let (entry, exit) = times(a, b, vel);
    select_unpredictable(entry <= exit, Some((entry, unbounded(exit))), None)
}

/// The entry and the exit of [`Slabs::entry_and_exit`], for box `a`, moving at `vel`, and box `b`.
#[cfg_attr(not(debug_assertions), inline(always))]
fn times(a: &Rect, b: &Rect, vel: Vec2) -> (f32, f32) {
    let pair = Pair::new(a, b);
    let (vel_b, vel_a) = pair.velocities(b, vel);
    Slabs::of(&pair, slack(a, b), vel_b, vel_a).entry_and_exit()
}

/// How much further than they reach two boxes, `a` and `b`, turned different ways, touch each
/// other in a cast: 0, but for two of no width, which are taken to be a few roundings of how far
/// they are from each other and reach thick, together.
///
/// Two such boxes touch for no time as they pass through each other, and the slabs along two
/// parallel sides, each in a frame of its own, have that moment a rounding apart: they left no time
/// to touch on 60% of the boxes that flew straight at a wall of no width.
///
/// The slabs take it with no branch, and it comes from the boxes in the world, no later than what
/// they are made of: a branch where two boxes miss, to cast such boxes again, took `toi` from
/// 19 ns to 26 and `toi_and_exit` from 13 to 22, though none of the benchmark's boxes took it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn slack(a: &Rect, b: &Rect) -> f32 {
    let far = ((a.center - b.center).abs() + a.half + b.half).element_sum();
    let width = a.half.min_element() + b.half.min_element();
    greater(ROUNDINGS * far - width, 0.0)
}

/// A point where box `a`, moved by `shift`, touches box `b`, turned a different way, with
/// `normal` the contact's normal, out of `b`: where the side or corner of each that faces the
/// other overlap, along the contact, the middle of it, on `b`'s side, as for the polygons.
///
/// Where a side of one lies nearly along a side of the other, `a` enters the slabs across both
/// within a rounding of each other, and either can come out the last. The box whose side isn't
/// the normal's then faces it by a corner, and where that is past the end of the other's side, the
/// two miss each other, by up to a rounding over the angle between the sides: for boxes of about
/// 1 from 10 away, by 0.37, and the middle of the two, as it was, is off the box whose side it is
/// by half that. They touch at that side's end, as by the slab along the side the other box
/// reaches as far as that, and is within a rounding of the side there. So the point is kept to
/// the longer of the two, where the polygons, whose sides can be as short as they like, ask GJK.
/// Two corners, as a capsule's end and a box's where rounding turns the way out, keep the
/// middle. It is a branch, as hardly any two miss: by selects, two turned boxes' `cast` took
/// 1.11 times as long.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn contact_point(a: &Rect, b: &Rect, shift: Vec2, normal: Vec2) -> Vec2 {
    let to_b = b.rot.inverse();
    let (m, offset) = (to_b * normal, to_b * (a.center + shift - b.center));
    let across = m.perp();
    let turn = to_b * a.rot;
    let (b_lo, b_hi, level) = facing(Rotation2d::IDENTITY, b.half, m, across);
    let (a_lo, a_hi, _) = facing(turn, a.half, -m, across);
    let offset = offset.dot(across);
    let (a_lo, a_hi) = (a_lo + offset, a_hi + offset);
    let (lo, hi) = (greater(b_lo, a_lo), lesser(b_hi, a_hi));
    let mut along = 0.5 * (lo + hi);
    if lo > hi {
        let (a_length, b_length) = (a_hi - a_lo, b_hi - b_lo);
        if a_length > b_length {
            along = greater(a_lo, lesser(a_hi, along));
        } else if b_length > 0.0 {
            along = greater(b_lo, lesser(b_hi, along));
        }
    }
    b.center + b.in_world(m * level + across * along)
}

/// The side or corner of a box turned by `turn`, with half size `half`, that faces the unit
/// vector `m`, measured from its center: where it spans along `across`, and how far along `m`
/// it is.
///
/// It runs along one of the box's axes if the corners at either end of it are as far along `m`,
/// within rounding, as the polygons' sides do, so that a side square on to `m` counts whole.
/// Any point of the side or corner, as found, is within that of the box.
///
/// The corner at the other end of a side is weighed in by 1 or 0, with no branch, and the span
/// taken by [`lesser`] and [`greater`]: with a branch for each side and `f32::min` and `max`,
/// `cast` took 45 ns instead of 39.
#[cfg_attr(not(debug_assertions), inline(always))]
fn facing(turn: Rotation2d, half: Vec2, m: Vec2, across: Vec2) -> (f32, f32, f32) {
    let axes = [turn * Vec2::X, turn * Vec2::Y];
    // How far each axis takes the corner furthest along `m`, along `m` and across it.
    let along = Vec2::new(axes[0].dot(m), axes[1].dot(m));
    let reach = half * along.abs();
    let level = reach.x + reach.y;
    let to_corner = half * Vec2::ONE.copysign(along);
    let corner = to_corner.x * axes[0].dot(across) + to_corner.y * axes[1].dot(across);
    // The corner at the other end of the side along each axis, where it runs along that axis.
    let flat = FACING_TOLERANCE * half.max_element();
    let runs = Vec2::select(
        (2.0 * reach).cmple(Vec2::splat(flat)),
        Vec2::ONE,
        Vec2::ZERO,
    );
    let other = |k: usize| corner - runs[k] * 2.0 * to_corner[k] * axes[k].dot(across);
    let (x, y) = (other(0), other(1));
    let lo = lesser(corner, lesser(x, y));
    let hi = greater(corner, greater(x, y));
    (lo, hi, level)
}

/// Two boxes, `a` and `b`, as two boxes that don't turn, each in a frame of its own: the boxes
/// that `a`'s center is in while `a` overlaps `b`, along `b`'s axes and along `a`'s.
struct Pair {
    /// `a`'s rotation after the inverse of `b`'s: where it turns X and Y, along `a`'s axes, in
    /// `b`'s frame.
    turn: Rotation2d,
    /// From `b`'s center to `a`'s, in `b`'s frame and in `a`'s.
    offset_b: Vec2,
    offset_a: Vec2,
    /// How far the two boxes reach together, from their centers, along `b`'s axes and along
    /// `a`'s.
    reach_b: Vec2,
    reach_a: Vec2,
}

impl Pair {
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(a: &Rect, b: &Rect) -> Self {
        let to_b = b.rot.inverse();
        let turn = to_b * a.rot;
        let offset_b = to_b * (a.center - b.center);
        // Along `b`'s X, `a`'s X runs at the cosine of the angle between them, and its Y at the
        // sine, so a box of half size `half` turned by `turn` reaches as far along X as this
        // gives, and along Y as far with the two swapped. So too for `b` along `a`'s axes.
        let (cos, sin) = turn.to_cos_sin();
        let (cos, sin) = (cos.abs(), sin.abs());
        let reach =
            |half: Vec2| Vec2::new(cos * half.x + sin * half.y, sin * half.x + cos * half.y);
        Self {
            turn,
            offset_b,
            offset_a: turn.inverse() * offset_b,
            reach_b: b.half + reach(a.half),
            reach_a: a.half + reach(b.half),
        }
    }

    /// `vel`, in `b`'s frame and in `a`'s.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn velocities(&self, b: &Rect, vel: Vec2) -> (Vec2, Vec2) {
        // Turning a velocity at rest could make one of its components count as moving.
        let vel = if is_at_rest(vel) { Vec2::ZERO } else { vel };
        let vel_b = b.rot.inverse() * vel;
        (vel_b, self.turn.inverse() * vel_b)
    }

    /// The way out for `a`: through the nearest side of either box, in `b`'s frame, and how far,
    /// less than 0 if `a` doesn't overlap `b`.
    ///
    /// Which box's side that is is a toss-up for boxes at random, so it is picked without a
    /// branch, by a select between 1 and 0, as [`nearest_side`] picks the side.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn way_out(&self) -> (Vec2, f32) {
        let depth_b = self.reach_b - self.offset_b.abs();
        let depth_a = self.reach_a - self.offset_a.abs();
        let (least_b, least_a) = (depth_b.min_element(), depth_a.min_element());
        let side_b = nearest_side(self.offset_b, depth_b);
        let side_a = self.turn * nearest_side(self.offset_a, depth_a);
        let along_b = select_unpredictable(least_b <= least_a, 1.0, 0.0);
        let normal = side_b * along_b + side_a * (1.0 - along_b);
        (normal, lesser(least_a, least_b))
    }
}

/// When `a`'s center, moving at `vel`, is between the two sides of each slab of the boxes of
/// [`Pair`], from now on: from when to when, along each axis, `f32::MAX` where no side bounds it,
/// as for a point and a box that doesn't turn.
struct Slabs {
    near_b: Vec2,
    far_b: Vec2,
    near_a: Vec2,
    far_a: Vec2,
}

impl Slabs {
    /// With `vel_b` and `vel_a` the velocity in `b`'s frame and in `a`'s, and the boxes reaching
    /// further by their [`slack`].
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn of(pair: &Pair, slack: f32, vel_b: Vec2, vel_a: Vec2) -> Self {
        let (near_b, far_b) = slab_times(pair.offset_b, pair.reach_b + slack, vel_b);
        let (near_a, far_a) = slab_times(pair.offset_a, pair.reach_a + slack, vel_a);
        Self {
            near_b,
            far_b,
            near_a,
            far_a,
        }
    }

    /// The latest time `a`'s center enters a slab, from now on, and the soonest it leaves one:
    /// it is in both boxes in between, if the entry is no later than the exit.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn entry_and_exit(&self) -> (f32, f32) {
        let entry = later(latest(self.near_b), latest(self.near_a));
        let exit = lesser(soonest(self.far_b), soonest(self.far_a));
        (entry, exit)
    }
}

/// The later of two times, neither of them NaN, with no fixup for NaN, which `f32::max` has.
#[cfg_attr(not(debug_assertions), inline(always))]
fn latest(t: Vec2) -> f32 {
    later(t.x, t.y)
}

/// The sooner of two times, neither of them NaN, as [`latest`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn soonest(t: Vec2) -> f32 {
    lesser(t.x, t.y)
}

/// The lesser of `s` and `t`, neither of them NaN: `t` if they are equal. It is one `minss` on
/// x86, where `f32::min` adds a fixup for NaN, and a select between them with `<=` became a
/// branch.
#[cfg_attr(not(debug_assertions), inline(always))]
fn lesser(s: f32, t: f32) -> f32 {
    if s < t { s } else { t }
}

/// The greater of `s` and `t`, neither of them NaN, in one `maxss`, as [`lesser`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn greater(s: f32, t: f32) -> f32 {
    if s > t { s } else { t }
}
