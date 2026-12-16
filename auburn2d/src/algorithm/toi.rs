//! Casts between any two convex shapes, given their support functions.
//!
//! A shape `a` moving at `vel` overlaps a shape `b` at time `t` when `t * vel` is in the
//! Minkowski difference `b - a`: the offsets by which `a` would have to move to touch `b`.
//! That set is convex, so the times form one interval, where the line through the origin along
//! `vel` crosses it. [`Sweep`] finds its ends with a GJK ray cast (G. van den Bergen, "Ray
//! Casting against General Convex Objects with Application to Continuous Collision Detection",
//! 2004), one from each side: the entry from now on, which a ray cast from inside the set finds
//! at once, and the exit only for a query that answers it.
//!
//! The pairs with a ball cast it as its center and its radius. The set is then the other
//! shape's, rounded by that radius: the cast resolves a polygon exactly and steps onto the
//! rounding, and its distances are never shorter than the radius, so rounding errors in the
//! support points don't swamp them. Where it meets the rounding, it settles on the polygon's
//! nearest point, so the normal and the point where the shapes touch are exact too.
//!
//! A core that is curved, as a game's own ball is, has no radius to round it by, and no side for
//! the last separating line to lie on: the normal is the one at the set's point nearest to a
//! point just outside where the ray reached it, by GJK, and the way out of shapes that overlap
//! is taken on to the normal where it leaves the set, as EPA's is good only to the square root
//! of its tolerance over the radius of curvature.
//!
//! Its tolerances are relative to the shapes, so it works the same for tiny and huge ones.

use super::gjk::{GJK_MAX_ITERATIONS, gjk};
use crate::Vec2;
use crate::cast::{direction_and_speed, is_at_rest, unit};

const RAY_CAST_MAX_ITERATIONS: usize = 64;
/// A ray cast hits once it is no further from the entry than this fraction of the set's size,
/// as far as it can tell from the distance to the set and the angle the ray meets it at.
const RELATIVE_TOLERANCE: f32 = 1e-5;
/// Rounding in the coordinates of the set's points and the ray's can outweigh that, so a ray cast
/// also hits within this many units of f32 precision of them. [`Sweep`] measures them from near
/// the set, so that they are about its size, however far the shape starts.
const ROUNDING_TOLERANCE: f32 = 16.0 * f32::EPSILON;
/// A ray cast that rounding keeps from getting any closer hits if it is this close, as a
/// fraction of the set's size.
const STALL_TOLERANCE: f32 = 1e-3;
/// How far out from where a ray reached a curved set with no radius [`Reached::hit`] settles on
/// its nearest point, as a fraction of the set's size: far enough out for the way from there to
/// the set to have a direction, near enough that the nearest point is close to where the ray
/// reached it. Of 1e-3, 3e-3, 1e-2 and 1e-1, 1e-2 left the fewest of 3D's contacts wrong.
const STEP_OUT: f32 = 1e-2;
/// The most times [`out_along`] takes a curved set's way out on to the normal where it leaves:
/// each takes the normal's error by the depth over the radius of curvature, or with the secant,
/// by its square.
const OUT_STEPS: usize = 4;
/// How far, in radians, [`Simplex::refresh`] first tilts the normal toward a point it finds
/// again, and the furthest it does.
const TILT: f32 = 1e-4;
const MAX_TILT: f32 = 4e-4;
/// How far, in radians, the normal where `a` leaves can turn from the way out along which it
/// does, for [`out_along`] to stop: a few roundings of a unit vector.
const OUT_TOLERANCE: f32 = 4.0 * f32::EPSILON;
/// The most turns [`out_along`]'s secant steps, where the turn shrinks slowly, as `a` deep in a
/// ball moves out by less than the ball's radius times the turn.
const OUT_SECANT: f32 = 16.0;

/// How far shapes `a` and `b` are rounded: each is a core, which its support function
/// describes, and the points within its radius of that. A ball is a point rounded by its
/// radius.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Radii {
    pub a: f32,
    pub b: f32,
    /// Whether either core can be curved, as a game's own shape can be, rather than a polygon,
    /// which [`Reached::hit`] and [`out_along`] then find the normal of by GJK's distance.
    pub curved: bool,
}

impl Radii {
    fn sum(self) -> f32 {
        self.a + self.b
    }
}

/// When shape `a`, moving at `vel`, overlaps shape `b` from now on (touching counts): from when
/// to when, from 0 if they overlap now, or `None` if they don't from now on.
///
/// Each shape is a core rounded by its radius in `radii`. `support_a` and `support_b` are the
/// cores' support functions at time 0, in the same frame as `vel`. At rest, shapes that
/// overlap now do so for ever, from 0 to ∞.
pub(crate) fn rounded_shape_cast<F1, F2>(
    support_a: F1,
    support_b: F2,
    radii: Radii,
    vel: Vec2,
) -> Option<(f32, f32)>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    if is_at_rest(vel) {
        return overlaps_now(support_a, support_b, radii).then_some((0.0, f32::INFINITY));
    }
    let (dir, speed) = direction_and_speed(vel);
    let sweep = Sweep::new(support_a, support_b, radii, dir);
    let entry = sweep.entry_distance()?;
    // Rounding can make the other side miss a graze, which enters and exits at once.
    let exit = sweep.exit_distance().map_or(entry, |exit| exit.max(entry));
    Some((entry / speed, exit / speed))
}

/// When shape `a`, moving at `vel`, first touches shape `b` from now on, as
/// [`rounded_shape_cast`] has it, with no exit: 0 if they overlap now, or `None` if they don't
/// from now on.
pub(crate) fn rounded_shape_toi<F1, F2>(
    support_a: F1,
    support_b: F2,
    radii: Radii,
    vel: Vec2,
) -> Option<f32>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    if is_at_rest(vel) {
        return overlaps_now(support_a, support_b, radii).then_some(0.0);
    }
    let (dir, speed) = direction_and_speed(vel);
    let entry = Sweep::new(support_a, support_b, radii, dir).entry_distance()?;
    Some(entry / speed)
}

/// Whether shapes `a` and `b` overlap now, touching counts. `support_a` and `support_b` are as
/// for [`rounded_shape_cast`].
pub(crate) fn overlaps_now<F1, F2>(support_a: F1, support_b: F2, radii: Radii) -> bool
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    let radius = radii.sum();
    let rounded_b = |dir: Vec2| support_b(dir) + radius * dir.normalize_or_zero();
    gjk(&support_a, rounded_b).is_some()
}

/// Where shape `a`, moving along the unit vector `dir`, stops overlapping shape `b`, which it
/// overlaps now, in units of distance along `dir`: the exit alone, as the normal of shapes that
/// only touch takes it. `None` only if the line misses the set, by rounding.
///
/// `support_a` and `support_b` are as for [`rounded_shape_cast`].
pub(crate) fn exit_along<F1, F2>(
    support_a: F1,
    support_b: F2,
    radii: Radii,
    dir: Vec2,
) -> Option<RayHit>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    let sweep = Sweep::new(support_a, support_b, radii, dir);
    // Rounding can make the ray cast miss a graze, which enters and exits at once, and where
    // the shapes overlap now, that is now.
    sweep.exit().or_else(|| sweep.entry())
}

/// [`exit_along`]'s distance alone, as the depth of a way out takes it.
pub(crate) fn exit_distance_along<F1, F2>(
    support_a: F1,
    support_b: F2,
    radii: Radii,
    dir: Vec2,
) -> Option<f32>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    let sweep = Sweep::new(support_a, support_b, radii, dir);
    sweep.exit_distance().or_else(|| sweep.entry_distance())
}

/// How shape `a`, which overlaps shape `b` now, touches it once it has moved out along the unit
/// vector `dir`, the shortest way out as GJK or EPA found it: the normal, and the point. `None`
/// only if the line misses the set, by rounding.
///
/// The normal is `dir` itself unless a core is curved. EPA stops once the depth it has found is
/// within its tolerance, which on a curve leaves its normal off by the square root of that over
/// the radius of curvature, and the point where `a` leaves along it off by the depth times that.
/// The shortest way out is the one along which `a` leaves where the set's normal is the way
/// out, so the way out is taken on to the normal where it leaves, which takes its error by the
/// depth over the radius of curvature each time, up to [`OUT_STEPS`] times. The normal is the
/// one where it leaves, so that the plane across it cuts nothing.
///
/// `support_a` and `support_b` are as for [`rounded_shape_cast`].
pub(crate) fn out_along<F1, F2>(
    support_a: F1,
    support_b: F2,
    radii: Radii,
    dir: Vec2,
) -> Option<RayHit>
where
    F1: Fn(Vec2) -> Vec2 + Copy,
    F2: Fn(Vec2) -> Vec2 + Copy,
{
    let out = |dir| exit_along(support_a, support_b, radii, dir);
    let (mut dir, mut hit) = (dir, out(dir)?);
    let steps = if radii.curved { OUT_STEPS } else { 0 };
    // The way out whose normal where `a` leaves turned least from it, and by how much: past a
    // few steps, the turn is the rounding of that normal, which no step takes any further.
    let mut best = (f32::INFINITY, dir, hit);
    // The last step, and the turn before it.
    let mut last: Option<(Vec2, Vec2)> = None;
    for i in 0..=steps {
        let turn = hit.normal - dir;
        let turned = turn.length_squared();
        if turned < best.0 {
            best = (turned, dir, hit);
        }
        if i == steps || turned <= OUT_TOLERANCE * OUT_TOLERANCE {
            break;
        }
        // The turn shrinks by about the same part each step, so where it did along the last
        // step, by a secant along it, the way out is where it would be none: as far as
        // [`OUT_SECANT`] turns, where a turn is not the rounding of the normal.
        let step = last.map_or(turn, |(step, before): (Vec2, Vec2)| {
            let slope = (turn - before).dot(step) / step.length_squared();
            let along = turn.dot(before) >= 0.5 * (turned * before.length_squared()).sqrt();
            if along && slope * -OUT_SECANT >= 1.0 { turn / -slope } else { turn }
        });
        last = Some((step, turn));
        let Some(next) = unit(dir + step).and_then(|next| Some((next, out(next)?))) else {
            break;
        };
        (dir, hit) = next;
    }
    let (_, dir, hit) = best;
    Some(RayHit {
        normal: dir,
        ..hit
    })
}

/// Where a ray reaches the Minkowski difference of a cast: see [`Sweep`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct RayHit {
    /// How far along the ray.
    pub t: f32,
    /// The set's outward normal there, a unit vector: the way to move `a` to part the shapes.
    pub normal: Vec2,
    /// A point where the shapes touch then: a point of `b`.
    pub point: Vec2,
}

/// The line that shape `a`, moving along the unit vector `dir`, takes through the cores'
/// Minkowski difference `b - a`, the set of the moves that put it onto shape `b`: a ray cast
/// along it from either side finds where `a` starts and stops overlapping `b`, in units of
/// distance along `dir` from where it is now.
///
/// `support_a` and `support_b` are as for [`rounded_shape_cast`].
pub(crate) struct Sweep<F1, F2> {
    support_a: F1,
    support_b: F2,
    radii: Radii,
    dir: Vec2,
    /// Where the ray casts measure the set from, `middle` along `dir`.
    start: Vec2,
    middle: f32,
    /// The set's support points along `-dir` and `dir`, from `start`.
    back: Point,
    front: Point,
    /// Along `dir`, the rounded set spans [`lo`, `hi`] from `start`, so the line can only be in it
    /// there.
    lo: f32,
    hi: f32,
}

impl<F1, F2> Sweep<F1, F2>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    pub(crate) fn new(support_a: F1, support_b: F2, radii: Radii, dir: Vec2) -> Self {
        let back = Point::of(&support_a, &support_b, -dir);
        let front = Point::of(&support_a, &support_b, dir);
        // The ray casts measure the set from `start`, the middle of where the line along `dir` is
        // in the set's slab across it, and take their times from there, so that their coordinates
        // are about the set's size, however far the shape starts. Measured from the shape, as they
        // were, they were about how far, and the ray cast stopped once within 16 roundings of them
        // of the set, that over the cosine of the angle the path meets it at along the path: from
        // 1e5 away, a segment's cast against a capsule came 1.35 early, in 2D. A point less
        // `start` rounds by a rounding of the difference, so each is as precise as the support
        // function gave it.
        let middle = 0.5 * (back.at.dot(dir) + front.at.dot(dir));
        let start = middle * dir;
        let (back, front) = (back.from(start), front.from(start));
        let radius = radii.sum();
        Self {
            support_a,
            support_b,
            radii,
            dir,
            start,
            middle,
            back,
            front,
            lo: back.at.dot(dir) - radius,
            hi: front.at.dot(dir) + radius,
        }
    }

    /// Where `a` first overlaps `b` from now on, touching counts: where it is now, at 0, if they
    /// overlap now, and `None` if they don't from now on.
    ///
    /// The ray starts where the line enters the set's slab, or now, if that is behind: from inside
    /// the set, it hits at once. So a hit from outside casts from one side, and shapes that
    /// overlap now, or that `a` has left behind, need no exit to tell them apart. Cast from where
    /// the line enters the slab, behind, `toi` took as long as `toi_and_exit`.
    pub(crate) fn entry(&self) -> Option<RayHit> {
        let hit = self.reach_entry()?.hit(|dir| self.support(dir), self.radii, self.dir);
        Some(self.along(hit))
    }

    /// [`entry`](Self::entry)'s distance alone, with no contact.
    pub(crate) fn entry_distance(&self) -> Option<f32> {
        Some(self.middle + self.reach_entry()?.t)
    }

    /// Where `a` stops overlapping `b`, over all of time: `None` if never, or if rounding makes
    /// the ray cast miss a graze.
    pub(crate) fn exit(&self) -> Option<RayHit> {
        let hit = self.reach_exit()?.hit(|dir| self.support(dir), self.radii, -self.dir);
        Some(self.along(RayHit { t: -hit.t, ..hit }))
    }

    /// [`exit`](Self::exit)'s distance alone, with no contact.
    pub(crate) fn exit_distance(&self) -> Option<f32> {
        Some(self.middle - self.reach_exit()?.t)
    }

    /// Where the ray of [`entry`](Self::entry) reaches the set, from `start`.
    fn reach_entry(&self) -> Option<Reached> {
        let from = self.lo.max(-self.middle);
        if from > self.hi {
            return None;
        }
        let support = |dir: Vec2| self.support(dir);
        let extent = self.hi - self.lo;
        first_along(support, self.back, self.radii, self.dir, from, self.hi, extent)
    }

    /// Where the ray of [`exit`](Self::exit), along `-dir`, reaches the set, from `start`.
    fn reach_exit(&self) -> Option<Reached> {
        let support = |dir: Vec2| self.support(dir);
        let (dir, extent) = (-self.dir, self.hi - self.lo);
        first_along(support, self.front, self.radii, dir, -self.hi, -self.lo, extent)
    }

    /// The set's support point along `dir`, from `start`.
    fn support(&self, dir: Vec2) -> Point {
        Point::of(&self.support_a, &self.support_b, dir).from(self.start)
    }

    /// `hit`, which is from `start`, from where `a` is now.
    fn along(&self, hit: RayHit) -> RayHit {
        RayHit {
            t: self.middle + hit.t,
            ..hit
        }
    }
}

/// The point of the cores' Minkowski difference `b - a` nearest to the origin, as a point of
/// the set and the point of `b`'s core it comes from, or `None` if the set holds the origin.
///
/// `support_a` and `support_b` are as for [`rounded_shape_cast`].
pub(crate) fn nearest_to_origin<F1, F2>(support_a: F1, support_b: F2) -> Option<(Vec2, Vec2)>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    let support = |dir: Vec2| Point::of(&support_a, &support_b, dir);
    let mut simplex = Simplex::new(support(Vec2::X));
    let near = simplex.settle(support, Vec2::ZERO);
    (near != Vec2::ZERO).then(|| (near, simplex.witness(Vec2::ZERO)))
}

/// A point of a Minkowski difference `b - a`, and the point of `b` it comes from.
#[derive(Clone, Copy, Debug)]
struct Point {
    at: Vec2,
    on_b: Vec2,
}

impl Point {
    /// The point measured from `start`.
    fn from(self, start: Vec2) -> Self {
        Self {
            at: self.at - start,
            ..self
        }
    }

    /// The difference's support point along `dir`.
    fn of(support_a: impl Fn(Vec2) -> Vec2, support_b: impl Fn(Vec2) -> Vec2, dir: Vec2) -> Self {
        let on_b = support_b(dir);
        Self {
            at: on_b - support_a(-dir),
            on_b,
        }
    }
}

/// Where the ray `t * dir` first comes within `radius` of the convex set that `support`
/// describes, for `t` in [`from`, `to`], or `None` if it doesn't: how far along it, and what it
/// knows of the set there, from which [`Reached::hit`] finds how the shapes touch. `dir` is a unit vector.
/// `extent` is the rounded set's length along `dir`, and `first` the set's support point along
/// `-dir`.
///
/// Where `from` is at most the least `p.dot(dir)` of a point `p` in the rounded set, the line
/// across `dir` there keeps the ray's point from the set, and is the hit's normal if the ray hits
/// it there. From further on, the set can hold the ray's point at `from`: the ray hits there at
/// once, with no normal to speak of, as the shapes overlap.
fn first_along(
    support: impl Fn(Vec2) -> Point,
    first: Point,
    radii: Radii,
    dir: Vec2,
    from: f32,
    to: f32,
    extent: f32,
) -> Option<Reached> {
    let radius = radii.sum();
    let mut t = from;
    let mut x = t * dir;
    let mut simplex = Simplex::new(first);
    // At first, the line across `dir` at `from`: see [`Reached::normal`].
    let mut normal = -dir;
    let hit = |simplex: Simplex, t: f32, x: Vec2, normal: Vec2| Reached {
        t,
        x,
        extent,
        simplex,
        normal,
    };
    // From `x` to the point of the simplex nearest to it.
    let mut near = simplex.nearest(x, false);
    for _ in 0..RAY_CAST_MAX_ITERATIONS {
        let distance = near.length();
        // `x` is at most this far outside the rounded set, along `near`.
        let excess = distance - radius;
        let scale = simplex.size(x).max(extent);
        if excess <= simplex.rounding(x, radius) {
            return Some(hit(simplex, t, x, normal));
        }
        let towards = near / distance;
        // Met at an angle, a ray still has `excess / approach` to go to reach the set.
        let approach = dir.dot(towards);
        if excess <= RELATIVE_TOLERANCE * scale * approach {
            return Some(hit(simplex, t, x, normal));
        }
        let p = support(-near);
        // All of the rounded set is at least this far along `towards` from `x`.
        let gap = (p.at - x).dot(towards) - radius;
        let before = (t, distance);
        if gap > 0.0 {
            // The line `gap` along `towards` separates `x` from the set, so the ray either
            // misses or crosses it before reaching the set.
            if approach <= 0.0 {
                return None;
            }
            t += gap / approach;
            if t > to {
                return None;
            }
            x = t * dir;
            normal = -near;
        }
        let known = simplex.points[..simplex.len].contains(&p.at);
        let previous = (simplex.len, simplex.points);
        simplex.push(p);
        // A new point found from the same `x` is nearer than the simplex along `near`, so
        // without rounding, the part of the new simplex nearest to `x` has it as a corner.
        // Rounding can make the simplex as it was as near, as when it reaches across the set
        // close to a side that the ray runs nearly along: its way to the set is then off by
        // more than the angle the ray meets the side at, and the steps along it go nowhere.
        near = simplex.nearest(x, t == before.0 && !known);
        // Without rounding, each step either moves `x` or brings the simplex closer to it.
        // With it, a step can leave the simplex no closer with a new point in it, and the next
        // step, from there, gets on. One that adds a point it had, or leaves it as it was,
        // would be taken again and again.
        let same =
            simplex.len == previous.0 && simplex.points[..simplex.len] == previous.1[..previous.0];
        if t == before.0 && near.length() >= before.1 && (known || same) {
            break;
        }
    }
    let excess = near.length() - radius;
    let scale = simplex.size(x).max(extent);
    (excess <= STALL_TOLERANCE * scale).then(|| hit(simplex, t, x, normal))
}

/// Where a ray cast reached the set, as [`first_along`] gives it.
struct Reached {
    /// How far along the ray.
    t: f32,
    /// The ray's point there.
    x: Vec2,
    /// The set's length along the ray.
    extent: f32,
    /// The ray cast's simplex there.
    simplex: Simplex,
    /// Without rounding, the last line found to separate the ray's point from the set holds it
    /// once the ray reaches it, so its normal is the set's there: the line across the ray at
    /// its start, if it found none.
    normal: Vec2,
}

impl Reached {
    /// The set's size, as the ray cast measures it.
    fn size(&self) -> f32 {
        self.simplex.size(self.x).max(self.extent)
    }

    /// Where the ray reached the set, with the set's normal there and the point where the
    /// shapes touch, for a query that answers them: `toi` and `toi_and_exit` take `t` alone.
    /// `support`, `radii` and `dir` are the ray cast's.
    ///
    /// With rounding, the normal is out from the set's nearest point: the ray stops as soon as
    /// it is close enough to the set, which it can be with that point far along a side from
    /// where it should be, so the simplex settles on it first. A set with no radius is no
    /// distance from the ray's point, so a polygon keeps the last separating line's normal, its
    /// side's, while a curved set has no side for the line to lie on, and settles from
    /// [`STEP_OUT`] of its size out along it: from there, the nearest point is near where the
    /// ray reached the set, and the normal square on to any side it reached. The point where
    /// the shapes touch is the one the ray reached.
    fn hit(mut self, support: impl Fn(Vec2) -> Point, radii: Radii, dir: Vec2) -> RayHit {
        let normal = if radii.sum() > 0.0 {
            -self.simplex.settle(&support, self.x)
        } else if radii.curved {
            let normal = unit(self.normal).unwrap_or(-dir);
            let out = self.x + normal * (STEP_OUT * self.size());
            let near = self.simplex.settle(&support, out);
            if near == Vec2::ZERO { normal } else { -near }
        } else {
            self.normal
        };
        let normal = unit(normal).unwrap_or(-dir);
        if radii.curved {
            self.simplex.refresh(&support, normal, self.x);
        }
        RayHit {
            t: self.t,
            normal,
            point: self.simplex.witness(self.x) + normal * radii.b,
        }
    }
}

/// Up to three points of a convex set, the fewest whose hull holds the point of it nearest to
/// the ray's current point, and the points of `b` they come from.
#[derive(Clone, Copy)]
struct Simplex {
    points: [Vec2; 3],
    on_b: [Vec2; 3],
    len: usize,
}

impl Simplex {
    fn new(p: Point) -> Self {
        Self {
            points: [p.at; 3],
            on_b: [p.on_b; 3],
            len: 1,
        }
    }

    fn push(&mut self, p: Point) {
        // `nearest` keeps at most two points unless the hull holds `x`, which ends the cast.
        debug_assert!(self.len < 3);
        self.points[self.len] = p.at;
        self.on_b[self.len] = p.on_b;
        self.len += 1;
    }

    /// The point of `b` that the simplex's point nearest to `x` comes from: the same
    /// combination of the points of `b` as that point is of the simplex's points.
    ///
    /// A triangle holds `x` only once the ray has reached the set's boundary, so `x` is as
    /// close to one of its edges, and that edge's point nearest to `x` stands in for it. Its
    /// own combination could be far off: two of its points can come from one point of `b` and
    /// lie almost on top of each other.
    fn witness(&self, x: Vec2) -> Vec2 {
        self.gap_and_witness(x).1
    }

    /// [`witness`](Self::witness), after the square of how far its point is from `x`.
    fn gap_and_witness(&self, x: Vec2) -> (f32, Vec2) {
        let edge = |i: usize, j: usize| {
            let (p, q) = (self.points[i], self.points[j]);
            let (edge, length_squared) = (q - p, (q - p).length_squared());
            let s = if length_squared > 0.0 {
                ((x - p).dot(edge) / length_squared).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let gap = (p + edge * s - x).length_squared();
            (gap, self.on_b[i] + (self.on_b[j] - self.on_b[i]) * s)
        };
        match self.len {
            1 => ((self.points[0] - x).length_squared(), self.on_b[0]),
            2 => edge(0, 1),
            _ => [edge(0, 1), edge(1, 2), edge(2, 0)]
                .into_iter()
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .expect("a triangle has edges"),
        }
    }
    /// Finds every point again, along `normal` tilted toward where it lies across it from `x`,
    /// so that the simplex is of the set's face along `normal`, if it then holds `x` as well as
    /// it did, within a rounding: by [`TILT`] first, and four times as far each time it doesn't,
    /// up to [`MAX_TILT`].
    ///
    /// On a curve, GJK keeps points it found along other normals, each off the side by the
    /// radius times how far its normal was off, while below the side's line only by that times
    /// the angle, within a rounding, and where the shapes touch along a side is a combination of
    /// them. Tilted toward where it lies, a point comes back at its own end of the side, so long
    /// as the tilt is more than the normal is off, and further, the points from a curve are the
    /// radius times the tilt apart, and where the shapes touch off by as much, as in 3D.
    fn refresh(&mut self, support: impl Fn(Vec2) -> Point, normal: Vec2, x: Vec2) {
        let before = self.gap_and_witness(x).0;
        let rounding = self.rounding(x, 0.0);
        let mut tilt = TILT;
        while tilt <= MAX_TILT {
            let mut fresh = *self;
            for i in 0..self.len {
                let side = self.points[i] - x;
                let side = side - normal * side.dot(normal);
                let p = support(unit(side).map_or(normal, |side| normal + side * tilt));
                fresh.points[i] = p.at;
                fresh.on_b[i] = p.on_b;
            }
            if fresh.gap_and_witness(x).0 <= before + rounding * rounding {
                *self = fresh;
                return;
            }
            tilt *= 4.0;
        }
    }


    /// Brings the simplex to the set's point nearest to `x` by GJK, and gives the vector from
    /// `x` to it: zero if the set holds `x`. It stops once no point of the set is nearer, as
    /// far as rounding lets it tell: for a polygon, once the support point it finds is one it
    /// has.
    fn settle(&mut self, support: impl Fn(Vec2) -> Point, x: Vec2) -> Vec2 {
        let mut near = self.nearest(x, false);
        for _ in 0..GJK_MAX_ITERATIONS {
            if near == Vec2::ZERO {
                break;
            }
            let p = support(-near);
            let known = self.points[..self.len].contains(&p.at);
            // No point of the set is nearer than its support point along `near` lets it be.
            if known || (p.at - x).dot(near) >= near.length_squared() {
                break;
            }
            self.push(p);
            let before = near.length_squared();
            near = self.nearest(x, false);
            if near.length_squared() >= before {
                break;
            }
        }
        near
    }

    /// How far the simplex's points are from `x`, at most.
    fn size(&self, x: Vec2) -> f32 {
        let points = &self.points[..self.len];
        points.iter().map(|&p| p.distance(x)).fold(0.0, f32::max)
    }

    /// How far from `x` rounding alone can put the simplex's nearest point: a few units of f32
    /// precision in its coordinates, in `x`'s and in `radius`.
    fn rounding(&self, x: Vec2, radius: f32) -> f32 {
        let points = &self.points[..self.len];
        let magnitude = points.iter().map(|p| p.length());
        let magnitude = magnitude.fold(x.length().max(radius), f32::max);
        ROUNDING_TOLERANCE * magnitude
    }

    /// The vector from `x` to the point of the simplex's hull nearest to it. Drops the points
    /// not needed to hold that point, unless the hull holds `x`, where it returns zero.
    ///
    /// With `new`, the last point pushed is nearer than the simplex was, and the edge across
    /// from it, which the simplex was, isn't taken: only the edges that have it as a corner.
    fn nearest(&mut self, x: Vec2, new: bool) -> Vec2 {
        let q = self.points.map(|p| p - x);
        match self.len {
            1 => q[0],
            2 => self.nearest_on_edge(q, 0, 1),
            _ => {
                let area = (q[1] - q[0]).perp_dot(q[2] - q[0]);
                let inside = area != 0.0
                    && [(0, 1), (1, 2), (2, 0)].iter().all(|&(i, j)| {
                        let side = (q[j] - q[i]).perp_dot(-q[i]);
                        side == 0.0 || (side > 0.0) == (area > 0.0)
                    });
                if inside {
                    return Vec2::ZERO;
                }
                // The first edge is the one across from the last corner.
                let edges = [(0, 1), (1, 2), (2, 0)][usize::from(new)..].iter().map(|&(i, j)| {
                    let mut edge = Simplex {
                        points: self.points,
                        on_b: self.on_b,
                        len: 2,
                    };
                    let near = edge.nearest_on_edge(q, i, j);
                    (near, edge)
                });
                let (near, edge) = edges
                    .min_by(|a, b| a.0.length_squared().total_cmp(&b.0.length_squared()))
                    .expect("a triangle has edges");
                *self = edge;
                near
            }
        }
    }

    /// The point nearest to the origin on the edge from `q[i]` to `q[j]`, the simplex's points
    /// seen from `x`. Keeps only that edge's points, or the one vertex if the point is there.
    fn nearest_on_edge(&mut self, q: [Vec2; 3], i: usize, j: usize) -> Vec2 {
        let (a, b) = (q[i], q[j]);
        let edge = b - a;
        let (pa, pb) = (self.points[i], self.points[j]);
        let (wa, wb) = (self.on_b[i], self.on_b[j]);
        if edge.dot(-a) <= 0.0 {
            *self = Simplex::new(Point { at: pa, on_b: wa });
            a
        } else if edge.dot(-b) >= 0.0 {
            *self = Simplex::new(Point { at: pb, on_b: wb });
            b
        } else {
            // Across the edge, which keeps it accurate when the edge is long.
            self.points[..2].copy_from_slice(&[pa, pb]);
            self.on_b[..2].copy_from_slice(&[wa, wb]);
            self.len = 2;
            let normal = edge.perp();
            normal * (normal.dot(a) / normal.length_squared())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cast of two shapes that aren't rounded.
    fn shape_cast<F1, F2>(a: F1, b: F2, vel: Vec2) -> Option<(f32, f32)>
    where
        F1: Fn(Vec2) -> Vec2,
        F2: Fn(Vec2) -> Vec2,
    {
        rounded_shape_cast(a, b, Radii { a: 0.0, b: 0.0, curved: true }, vel)
    }

    fn ball(center: Vec2, radius: f32) -> impl Fn(Vec2) -> Vec2 {
        move |dir: Vec2| center + dir.normalize_or_zero() * radius
    }

    fn square(center: Vec2, half: f32) -> impl Fn(Vec2) -> Vec2 {
        move |dir: Vec2| center + Vec2::new(half.copysign(dir.x), half.copysign(dir.y))
    }

    fn near(got: Option<(f32, f32)>, want: (f32, f32)) -> bool {
        got.is_some_and(|(a, b)| (a - want.0).abs() < 1e-4 && (b - want.1).abs() < 1e-4)
    }

    #[test]
    fn balls_meet_and_part() {
        let a = ball(Vec2::ZERO, 1.0);
        let b = ball(Vec2::new(3.0, 0.0), 1.0);
        let got = shape_cast(a, b, Vec2::X);
        assert!(near(got, (1.0, 5.0)), "{got:?}");
    }

    #[test]
    fn balls_miss() {
        let a = ball(Vec2::ZERO, 1.0);
        let b = ball(Vec2::new(3.0, 3.0), 1.0);
        assert_eq!(shape_cast(a, b, Vec2::X), None);
    }

    /// The entry, which was 1.5 ago, is now, and the exit still to come.
    #[test]
    fn overlap_now_started_in_the_past() {
        let a = ball(Vec2::ZERO, 1.0);
        let b = ball(Vec2::new(0.5, 0.0), 1.0);
        let got = shape_cast(&a, &b, Vec2::X);
        assert!(near(got, (0.0, 2.5)), "{got:?}");
        assert_eq!(got.map(|(entry, _)| entry), Some(0.0));
        let toi = rounded_shape_toi(a, b, Radii { a: 0.0, b: 0.0, curved: true }, Vec2::X);
        assert_eq!(toi, Some(0.0));
    }

    fn segment(p: Vec2, q: Vec2) -> impl Fn(Vec2) -> Vec2 {
        move |dir: Vec2| if dir.dot(q - p) > 0.0 { q } else { p }
    }

    /// A ball moving along x, against a segment at 45° to its path, which its path crosses at
    /// `x`: the segment reaches back past where the ball is now, so the ray of the entry starts
    /// now, in the set's slab, and not where the line enters the slab.
    fn slanted(x: f32) -> (Option<(f32, f32)>, Option<f32>) {
        let segment = segment(Vec2::new(x - 8.0, 8.0), Vec2::new(x + 2.0, -2.0));
        let radii = Radii { a: 1.0, b: 0.0, curved: true };
        let span = rounded_shape_cast(|_| Vec2::ZERO, &segment, radii, Vec2::X);
        let toi = rounded_shape_toi(|_| Vec2::ZERO, &segment, radii, Vec2::X);
        assert_eq!(span.map(|(entry, _)| entry), toi, "{span:?}");
        (span, toi)
    }

    /// Ahead, the ball enters where its center comes within 1 of the segment's line, √2 short of
    /// where it crosses it.
    #[test]
    fn enters_from_within_its_slab() {
        let s = 2.0f32.sqrt();
        let (span, _) = slanted(3.0);
        assert!(near(span, (3.0 - s, 3.0 + s)), "{span:?}");
    }

    /// A shape that has gone past another never touches it again, though it is still in the
    /// set's slab, which the line enters 11 ago and leaves 1 ahead.
    #[test]
    fn left_behind() {
        let (a, b) = (ball(Vec2::ZERO, 1.0), ball(Vec2::new(-3.0, 0.0), 1.0));
        assert_eq!(shape_cast(&a, &b, Vec2::X), None);
        let none = Radii { a: 0.0, b: 0.0, curved: true };
        assert_eq!(rounded_shape_toi(&a, &b, none, Vec2::X), None);
        assert_eq!(slanted(-2.0), (None, None));
        // Overlapping now, in the middle of the segment's slab.
        let (span, toi) = slanted(0.5);
        assert_eq!(toi, Some(0.0));
        assert!(near(span, (0.0, 0.5 + 2.0f32.sqrt())), "{span:?}");
    }

    #[test]
    fn far_beyond_time_one() {
        let a = ball(Vec2::ZERO, 1.0);
        let b = square(Vec2::new(10.0, 0.0), 1.0);
        let got = shape_cast(a, b, Vec2::X);
        assert!(near(got, (8.0, 12.0)), "{got:?}");
    }

    #[test]
    fn ball_meets_corner() {
        // The ball meets the square's corner (2, 0.5) after traveling 2 - √0.75, and leaves
        // its corner (4, 0.5) after traveling 4 + √0.75.
        let a = ball(Vec2::ZERO, 1.0);
        let b = square(Vec2::new(3.0, 1.5), 1.0);
        let got = shape_cast(a, b, Vec2::new(2.0, 0.0));
        let s = 0.75f32.sqrt();
        assert!(near(got, ((2.0 - s) / 2.0, (4.0 + s) / 2.0)), "{got:?}");
    }

    /// From far away, a ball meets a square's rounded corner (far + 2, o) as it does nearby, in
    /// [`ball_meets_corner`], within a few roundings of how far it came. The ray cast measured
    /// the set from where the path starts, so its coordinates were about how far, and it stopped
    /// as soon as it was within 16 roundings of them of the rounded corner, which it nears step
    /// by step: up to 4.6 times this slack early, over the cosine of the angle it meets it at.
    #[test]
    fn ball_meets_corner_from_far_away() {
        for far in [10.0f32, 1e3, 1e4, 1e5] {
            for o in [0.25f32, 0.5, 0.625, 0.6875] {
                let b = square(Vec2::new(far + 3.0, o + 1.0), 1.0);
                let radii = Radii { a: 1.0, b: 0.0, curved: true };
                let (entry, exit) = rounded_shape_cast(|_| Vec2::ZERO, b, radii, Vec2::X).unwrap();
                let (far, o) = (f64::from(far), f64::from(o));
                let s = (1.0 - o * o).sqrt();
                let slack = 1e-4 + 4.0 * f64::from(f32::EPSILON) * far;
                let off = |got: f32, want: f64| (f64::from(got) - want).abs() / slack;
                let (entry_off, exit_off) = (off(entry, far + 2.0 - s), off(exit, far + 4.0 + s));
                assert!(
                    entry_off <= 1.0 && exit_off <= 1.0,
                    "{far}, {o}: ({entry}, {exit}), off by {entry_off} and {exit_off} of the slack"
                );
            }
        }
    }

    /// A curved shape, through its support function alone, hits from far away as well, though
    /// each of its support points is a new one, rounded where it is: the ray cast stops on the hull
    /// of those it has found.
    #[test]
    fn balls_meet_from_far_away() {
        let s = 3.75f64.sqrt();
        for far in [10.0f32, 1e3, 1e5] {
            let (a, b) = (ball(Vec2::ZERO, 1.0), ball(Vec2::new(far, 0.5), 1.0));
            let (entry, exit) = shape_cast(a, b, Vec2::X).unwrap();
            let far = f64::from(far);
            let slack = 1e-4 + 4.0 * f64::from(f32::EPSILON) * far;
            let off = |got: f32, want: f64| (f64::from(got) - want).abs() / slack;
            let (entry_off, exit_off) = (off(entry, far - s), off(exit, far + s));
            assert!(
                entry_off <= 1.0 && exit_off <= 1.0,
                "{far}: ({entry}, {exit}), off by {entry_off} and {exit_off} of the slack"
            );
        }
    }

    #[test]
    fn same_at_any_scale() {
        for k in [1e-4, 1.0, 1e4] {
            let a = ball(Vec2::ZERO, k);
            let b = square(Vec2::new(3.0, 1.5) * k, k);
            let (entry, exit) = shape_cast(a, b, Vec2::new(2.0, 0.0) * k).unwrap();
            let s = 0.75f32.sqrt();
            let want = ((2.0 - s) / 2.0, (4.0 + s) / 2.0);
            assert!(
                (entry - want.0).abs() < 1e-4 && (exit - want.1).abs() < 1e-4,
                "{k}: ({entry}, {exit}), want {want:?}"
            );
        }
    }

    #[test]
    fn at_rest() {
        let a = ball(Vec2::ZERO, 1.0);
        let b = ball(Vec2::new(1.5, 0.0), 1.0);
        let c = ball(Vec2::new(3.0, 0.0), 1.0);
        let for_ever = Some((0.0, f32::INFINITY));
        assert_eq!(shape_cast(&a, &b, Vec2::ZERO), for_ever);
        assert_eq!(shape_cast(&a, &c, Vec2::ZERO), None);
        let none = Radii { a: 0.0, b: 0.0, curved: true };
        assert_eq!(rounded_shape_toi(&a, b, none, Vec2::ZERO), Some(0.0));
        assert_eq!(rounded_shape_toi(&a, c, none, Vec2::ZERO), None);
    }
}
