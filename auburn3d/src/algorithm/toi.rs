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
//! shape's, rounded by that radius: the cast resolves a polytope exactly and steps onto the
//! rounding by Newton's method, and its distances are never shorter than the radius, so
//! rounding errors in the support points don't swamp them. Where it meets the rounding, it
//! settles on the core's nearest point, so the normal and the point where the shapes touch are
//! exact too.
//!
//! A core that is curved, as a game's own ball is, has no radius to round it by, and no face for
//! the last separating plane to lie on: GJK's normal there, from a point just outside where the
//! ray reached the set, is good only to the square root of a rounding over the radius of
//! curvature, and EPA's way out of shapes that overlap only to that of its tolerance. So the
//! normal is brought to where the support points hold the ray's point, and the way out to where
//! the normal where `a` leaves is the way out, each by Newton's method, and the point where the
//! shapes touch is taken from the set's face that holds the cores' point, or from a shape whose
//! face along the normal is one point.
//! A few support points do all of that where the set there is a face, an edge or a point of a
//! curve, by [`Simplex::quick`], and the steps for where a curve meets a face come only after it.
//!
//! Its tolerances are relative to the shapes, so it works the same for tiny and huge ones.

use super::gjk::{GJK_MAX_ITERATIONS, gjk};
use crate::cast::{direction_and_speed, is_at_rest, unit};
use crate::{DVec3, Vec3, Vec3A};

const RAY_CAST_MAX_ITERATIONS: usize = 64;
/// A ray cast hits once it is no further from the entry than this fraction of the set's size,
/// as far as it can tell from the distance to the set and the angle the ray meets it at.
const RELATIVE_TOLERANCE: f32 = 1e-5;
/// Rounding in the coordinates of the set's points and the ray's can outweigh that, so a ray cast
/// also hits within this many units of f32 precision of them. [`Sweep`] measures them from near
/// the set, so that they are about its size, however far the shape starts.
const ROUNDING_TOLERANCE: f32 = 16.0 * f32::EPSILON;
/// A ray cast that is out of steps hits if it is this close, as a fraction of the set's size.
const STALL_TOLERANCE: f32 = 1e-3;
/// How many times the shapes' size a cast's path to where they touch is, from which a [`Sweep`], or a sweep of a capsule's segment,
/// takes its contact again from nearby.
///
/// A rounding of a path that long is 4e-6 of the shapes' size, less than the casts' tolerance. A
/// second look takes as long as the first: at 2 and 4 times the size, a cast from 40 away took up to
/// 1.9 times as long, for the same contact. At 256 times, the randomized suites' `far` tests found
/// nothing wrong at 400 times the cases, at 1024, 7 contacts of 10 million, and at 4096, 412.
pub(crate) const FAR_ROUNDED: f32 = 64.0;

/// How far out from where a ray reached a curved set with no radius [`Reached::hit`] settles on
/// its nearest point, as a fraction of the set's size: far enough out for the way from there to
/// the set to have a direction, near enough that the nearest point is close to where the ray
/// reached it. Of 1e-3, 3e-3, 1e-2 and 1e-1, 1e-2 left the fewest of 3D's contacts wrong.
const STEP_OUT: f32 = 1e-2;
/// How far, in radians, [`Simplex::refresh`] tilts the normal toward a point it finds again.
const TILT: f32 = 1e-4;
/// How far, in radians, the normal where `a` leaves can turn from the way out along which it
/// does, for [`out_along`] to keep the way out that [`Simplex::align`] gives: a tenth of the
/// slack the randomized suites hold a contact to, of the shapes' size.
const OUT_TOLERANCE: f32 = 1e-4;
/// How far apart, as a fraction of the set's size, [`out_along`] takes two ways out to reach as
/// far: a few roundings of the support points that say how far, which are as large as the set
/// however short the way out is. As a fraction of the reach, where the shapes overlap by little,
/// it refused the way out of [`Simplex::quick`] in 3% of the suites' overlaps, for the steps after
/// it to find again.
const REACH_ROUNDING: f32 = 4.0 * f32::EPSILON;
/// The most times [`out_along`] takes the way out to one along which the set reaches less far:
/// the other way round, or down the reach by [`Simplex::lower`].
const LOWER_STEPS: usize = 8;
/// How far [`Simplex::lower`] first tilts the way out, as the tangent of half the tilt, to look
/// for where the reach stops falling, and the most times it then looks four times as far: up
/// to 10.24, 2.9 rad, as down from the far side of a set that is nearly a ball.
const LOWER_PROBE: f32 = 1e-2;
const LOWER_WIDENINGS: usize = 6;
/// How narrow [`Simplex::lower`] leaves the tilts between which the reach stops falling, a tenth
/// of [`TILT`], so that where it stops at a face's normal, the face along the way out is that
/// face, and the most times it narrows them.
const LOWER_WIDTH: f32 = 1e-5;
const LOWER_NARROWINGS: usize = 24;
/// The most Newton steps [`Simplex::quick`] takes.
const QUICK_STEPS: usize = 3;
/// The furthest, in radians, one of them turns the normal: further off, the set's shape where
/// the normal is says little of it where the normal should be.
const QUICK_REACH: f32 = 5e-2;
/// How far, in radians, the normal can still have to turn for [`Simplex::quick`] to stop, a
/// tenth of [`OUT_TOLERANCE`].
const QUICK_TOLERANCE: f32 = 1e-5;
/// The most Newton steps [`Simplex::align`] takes.
const ALIGN_STEPS: usize = 6;
/// How far, in radians, [`Simplex::align`] tilts the normal either way to measure how fast the
/// support point moves.
const PROBE: f32 = 1e-2;
/// How evenly the support point moves either way on a curve, at least.
const SYMMETRY: f32 = 0.5;
/// How many times further than ahead the support point moves back, for [`Simplex::align`] to
/// take it as jumping back across a face, at least: past its near edge by up to a quarter of
/// [`PROBE`], and to its far edge and past by up to as much, the jump is told from the curve's
/// own move.
const JUMP: f32 = 4.0;
/// How many times [`Simplex::align`] halves the tilts that bracket where the support point
/// jumps across a face: from a quarter of [`PROBE`] to within 2e-5 rad of it, well within
/// [`TILT`], so that the face is the one along the normal.
const SIDE_STEPS: usize = 6;

/// How far shapes `a` and `b` are rounded: each is a core, which its support function
/// describes, and the points within its radius of that. A ball is a point rounded by its
/// radius.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Radii {
    pub a: f32,
    pub b: f32,
    /// Whether either core can be curved, as a game's own shape can be, rather than a polytope,
    /// which [`Reached::hit`] and [`out_along`] then find the normal of by GJK's distance: only
    /// where the pair's types say that it can be, by [`Cores::CAN_CURVE`].
    pub curved: bool,
}

impl Radii {
    fn sum(self) -> f32 {
        self.a + self.b
    }
}

/// What the types of a cast's shapes and transformations say of its cores: whether either can
/// be curved, as [`Radii::curved`] says whether either is. The pair's types implement it, as a
/// tuple.
///
/// A contact takes its steps at a curve, in [`Reached::hit`] and [`out_along`], only after an
/// `if` on this constant, so that rustc leaves them out of the code of a pair whose types say
/// that it can't be curved, as it monomorphizes them. Each step is generic over the cores'
/// support functions, so a build has a copy of it for every pair of shapes under every pair of
/// transformations it casts, and only a game's own shape, or a ball or a capsule that its
/// transformation stretches, runs it. As CI builds the randomized suites, unoptimized, with
/// each copy compiled whole, the steps were a fifth of 2D's and a quarter of 3D's. It is a
/// constant of a type parameter, as on stable no other kind reaches [`Reached::hit`]. Not tried:
/// one copy of the steps for every pair, out of line, with the support functions as `&dyn Fn`, a
/// call for each support point of a game's own shape.
pub(crate) trait Cores {
    /// Whether either core can be curved, with no radius to round it by.
    const CAN_CURVE: bool;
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
    vel: Vec3,
) -> Option<(f32, f32)>
where
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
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
    vel: Vec3,
) -> Option<f32>
where
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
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
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
{
    let radius = radii.sum();
    let rounded_b = |dir: Vec3| support_b(dir) + radius * dir.normalize_or_zero();
    gjk(&support_a, rounded_b).is_some()
}

/// How far shape `a`, which overlaps shape `b` now, goes along the unit vector `dir`, the shortest way
/// out, to be out of it: as far as the set reaches along it, as its face across `dir` is there.
///
/// Not by a ray cast back along it. From a corner the shortest way out runs along a face of the set, and by
/// a rounding the ray meets that one, anywhere along it, or nothing: a move, which starts by going out of
/// what it is in, took up to 1 in 100 of the segments and points at a box's corner through the box.
///
/// `support_a` and `support_b` are as for [`rounded_shape_cast`].
pub(crate) fn depth_along<F1, F2>(support_a: F1, support_b: F2, radii: Radii, dir: Vec3) -> f32
where
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
{
    Point::of(support_a, support_b, dir).at.dot(dir) + radii.sum()
}

/// How shape `a`, which overlaps shape `b` now, touches it once it has moved out along the unit
/// vector `dir`, the shortest way out as GJK or EPA found it: the normal, and the point, where the set
/// reaches furthest along the way ([`Sweep::out`]).
///
/// The normal is `dir` itself unless a core is curved. EPA stops once the depth it has found is
/// within its tolerance, which on a curve leaves its normal off by the square root of that over
/// the radius of curvature, and the point where `a` leaves along it off by the depth times that.
/// The shortest way out is the one along which the set reaches least, where the set's normal
/// where `a` leaves is the way out: the set's face along it then holds the point straight out
/// from the origin, as its face along a ray's normal holds the ray's point. So the way out is
/// found as that normal is, from `dir`, with the origin for the ray's point.
///
/// First by [`Simplex::quick`], a few support points, where the set there is a face, an edge
/// or a point of a curve: kept where the set reaches no further along it than along `dir`, with
/// the point by its face. What follows takes GJK's steps to the contact, for each way out that it tries.
///
/// Where that keeps none, the way out goes down how far the set reaches, by
/// [`Simplex::lower`], and `quick` is asked again from there, up to [`LOWER_STEPS`] times. EPA
/// stops at its limit of steps deep in a set that is nearly a ball about the origin, where every
/// way out is nearly as short, on any of them: `quick` goes [`QUICK_REACH`] at most, and what
/// follows goes by how the normal where `a` leaves turns with the way out, by the distance from
/// the origin to the set's middle over its radius for each radian, which near the middle is
/// within that normal's rounding. And before either, where the set reaches less far the other
/// way, which the sweep along `dir` has for nothing, the way out is that one: the reach is
/// level where it is greatest too, on the far side of such a set, and on either face of a flat
/// one, as two capsules' is, and `quick` kept the further.
///
/// Where `quick` keeps none from there either, by [`Simplex::align`], kept only where the set's
/// normal where `a` leaves along it turns from it by [`OUT_TOLERANCE`] at most:
/// `align` is for a normal that is nearly right, and EPA's can be 0.13 rad off, as of two of a
/// game's own capsules deep in each other, from where Newton's step went past the normals of
/// an edge and `align` stopped where it started, with the set reaching 1.3 times the `huge`
/// tests' slack further.
///
/// Otherwise the way out is `dir`, from as far down the reach as `lower` took it.
///
/// `support_a` and `support_b` are as for [`rounded_shape_cast`].
pub(crate) fn out_along<C, F1, F2>(
    support_a: F1,
    support_b: F2,
    radii: Radii,
    dir: Vec3,
) -> RayHit
where
    C: Cores,
    F1: Fn(Vec3) -> Vec3 + Copy,
    F2: Fn(Vec3) -> Vec3 + Copy,
{
    let out = |dir| Sweep::new(support_a, support_b, radii, dir).out::<C>();
    if !(C::CAN_CURVE && radii.curved) {
        return RayHit { normal: dir, ..out(dir) };
    }
    let reach = |dir: Vec3| Point::of(support_a, support_b, dir).at.dot(dir) + radii.sum();
    let (mut dir, mut lowered) = (dir, 0);
    let sweep = loop {
        // The sweep's support function, which measures the set from `start`: one type with the
        // ray casts', so that a build has no second copy of the steps for the way out.
        let sweep = Sweep::new(support_a, support_b, radii, dir);
        let next = {
            let (support, origin, radius) = (sweep.supports(), -sweep.start, radii.sum());
            let (extent, first_reach) = (sweep.hi - sweep.lo, sweep.middle + sweep.hi);
            let rounding = REACH_ROUNDING * extent;
            if lowered < LOWER_STEPS && -(sweep.middle + sweep.lo) < first_reach - rounding {
                // The other way: the sweep has how far the set reaches along both.
                Some(-dir)
            } else {
                if let Some((normal, face)) =
                    Simplex::quick(&support, dir, origin, radius, extent)
                {
                    let reach = face.reach(origin, normal);
                    if reach + radius <= first_reach + rounding {
                        return RayHit {
                            normal,
                            point: face.witness(origin + normal * reach) + normal * radii.b,
                        };
                    }
                }
                (lowered < LOWER_STEPS)
                    .then(|| Simplex::lower(&support, dir, origin, radius, rounding))
                    .flatten()
            }
        };
        let Some(next) = next else {
            break sweep;
        };
        (dir, lowered) = (next, lowered + 1);
    };
    let (support, origin, radius) = (sweep.supports(), -sweep.start, radii.sum());
    let (extent, first_reach) = (sweep.hi - sweep.lo, sweep.middle + sweep.hi);
    let rounding = REACH_ROUNDING * extent;
    // GJK's nearest point from just outside the set along `dir`, as [`Reached::hit`] takes it:
    // on a face, its normal is the face's.
    let mut simplex = Simplex::new(sweep.front);
    let x = origin + dir * first_reach;
    let size = simplex.size(x).max(extent);
    let from = if radius > 0.0 { x } else { x + dir * (STEP_OUT * size) };
    let near = simplex.settle(&support, from);
    let (next, _) = simplex.align(&support, unit(-near).unwrap_or(dir), origin, radius);
    if reach(next) <= first_reach + rounding {
        let hit = out(next);
        if (hit.normal - next).length_squared() <= OUT_TOLERANCE * OUT_TOLERANCE {
            return RayHit { normal: next, ..hit };
        }
    }
    RayHit { normal: dir, ..sweep.out::<C>() }
}

/// How the shapes touch where a ray, or the way out, reaches the Minkowski difference of a cast: see
/// [`Sweep`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct RayHit {
    /// The set's outward normal there, a unit vector: the way to move `a` to part the shapes.
    pub normal: Vec3,
    /// A point where the shapes touch then: a point of `b`.
    pub point: Vec3,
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
    dir: Vec3,
    /// Where the ray casts measure the set from, `middle` along `dir`.
    start: Vec3,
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
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
{
    pub(crate) fn new(support_a: F1, support_b: F2, radii: Radii, dir: Vec3) -> Self {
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
        let (lo, hi) = (back.at.dot(dir) - radius, front.at.dot(dir) + radius);
        Self {
            support_a,
            support_b,
            radii,
            dir,
            start,
            middle,
            back,
            front,
            // A flat set square on to `dir` has the two a rounding apart, either way round, and with
            // the first past the second, the shape went through it.
            lo: lo.min(hi),
            hi: hi.max(lo),
        }
    }

    /// Where `a` first overlaps `b` from now on, touching counts: where it is now, at 0, if they
    /// overlap now, and `None` if they don't from now on. How they touch there is left to
    /// [`touch`](Self::touch): where they overlap now, a cast takes the way out instead.
    ///
    /// The ray starts where the line enters the set's slab, or now, if that is behind: from inside
    /// the set, it hits at once. So a hit from outside casts from one side, and shapes that
    /// overlap now, or that `a` has left behind, need no exit to tell them apart. Cast from where
    /// the line enters the slab, behind, `toi` took as long as `toi_and_exit`.
    pub(crate) fn enter(&self) -> Option<Entry> {
        let reached = self.reach_entry()?;
        Some(Entry {
            distance: self.middle + reached.t,
            reached,
        })
    }

    /// How far along the path to go on from, the set's length short of `entry`, if that is far: more
    /// than [`FAR_ROUNDED`] times that length.
    pub(crate) fn far_ahead(&self, entry: &Entry) -> Option<f32> {
        let extent = self.hi - self.lo;
        (entry.distance > FAR_ROUNDED * extent).then_some(entry.distance - extent)
    }

    /// How the shapes touch where the sweep's ray of entry reached the set, by
    /// [`Reached::touch`].
    pub(crate) fn touch<C: Cores>(&self, entry: Entry) -> RayHit {
        entry.reached.touch::<C>(self.supports(), self.radii, self.dir)
    }

    /// How `a` touches `b` once it has moved out of it along `dir`, the shortest way out: straight out,
    /// where the set reaches furthest, with no ray cast to find where that is, as [`depth_along`] says.
    fn out<C: Cores>(&self) -> RayHit {
        let (x, extent) = (self.hi * self.dir, self.hi - self.lo);
        let mut simplex = Simplex::new(self.front);
        if !(C::CAN_CURVE && self.radii.curved) && !simplex.is_rounded(x, self.radii) {
            // [`Reached::hit`] takes a polytope's simplex as a ray cast leaves it, on the face it met.
            let size = simplex.size(x).max(extent);
            simplex.settle(self.supports(), x + self.dir * (STEP_OUT * size));
        }
        let reached = Reached {
            t: self.hi,
            x,
            extent,
            simplex,
            normal: self.dir,
        };
        reached.touch::<C>(self.supports(), self.radii, -self.dir)
    }

    /// [`enter`](Self::enter)'s distance alone.
    pub(crate) fn entry_distance(&self) -> Option<f32> {
        Some(self.middle + self.reach_entry()?.t)
    }

    /// Where `a` stops overlapping `b`, over all of time: `None` if never, or if rounding makes
    /// the ray cast miss a graze. The ray runs along `-dir`, from `start`.
    pub(crate) fn exit_distance(&self) -> Option<f32> {
        let (dir, extent) = (-self.dir, self.hi - self.lo);
        let (from, to) = (-self.hi, -self.lo);
        let reached = first_along(self.supports(), self.front, self.radii, dir, from, to, extent)?;
        Some(self.middle - reached.t)
    }

    /// Where the ray of [`enter`](Self::enter) reaches the set, from `start`.
    fn reach_entry(&self) -> Option<Reached> {
        let from = self.lo.max(-self.middle);
        if from > self.hi {
            return None;
        }
        let extent = self.hi - self.lo;
        first_along(self.supports(), self.back, self.radii, self.dir, from, self.hi, extent)
    }

    /// The set's support function, from `start`, for every ray cast of the sweep, by its entry
    /// and its exit: one closure, of one type, so that a build has one copy of the ray cast and
    /// of the steps after it for each pair. A closure of each caller's own, as they were, had a
    /// copy of [`first_along`] and of [`Reached::hit`], and of what they call, for each: an eighth
    /// of the randomized suites' builds, by their lines of LLVM IR.
    fn supports(&self) -> impl Fn(Vec3) -> Point {
        move |dir| Point::of(&self.support_a, &self.support_b, dir).from(self.start)
    }
}

/// Where a [`Sweep`]'s ray of entry reached the set, by [`Sweep::enter`], for
/// [`Sweep::touch`]. It has none of the sweep's types, so that a build has one copy of what
/// handles it, not one for each pair.
pub(crate) struct Entry {
    /// How far along the sweep, from where `a` is now: 0 if the shapes overlap now.
    pub(crate) distance: f32,
    reached: Reached,
}

/// The point of the cores' Minkowski difference `b - a` nearest to the origin, as a point of
/// the set and the point of `b`'s core it comes from, or `None` if the set holds the origin.
///
/// `support_a` and `support_b` are as for [`rounded_shape_cast`].
pub(crate) fn nearest_to_origin<F1, F2>(support_a: F1, support_b: F2) -> Option<(Vec3, Vec3)>
where
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
{
    let support = |dir: Vec3| Point::of(&support_a, &support_b, dir);
    let mut simplex = Simplex::new(support(Vec3::X));
    let near = simplex.settle(support, Vec3::ZERO);
    (near != Vec3::ZERO).then(|| (near, simplex.witness(Vec3::ZERO)))
}

/// A point of a Minkowski difference `b - a`, and the point of `b` it comes from.
#[derive(Clone, Copy, Debug)]
struct Point {
    at: Vec3,
    on_b: Vec3,
}

impl Point {
    /// The point measured from `start`.
    fn from(self, start: Vec3) -> Self {
        Self {
            at: self.at - start,
            ..self
        }
    }

    /// The difference's support point along `dir`.
    fn of(support_a: impl Fn(Vec3) -> Vec3, support_b: impl Fn(Vec3) -> Vec3, dir: Vec3) -> Self {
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
/// Where `from` is at most the least `p.dot(dir)` of a point `p` in the rounded set, the plane
/// across `dir` there keeps the ray's point from the set, and is the hit's normal if the ray hits
/// it there. From further on, the set can hold the ray's point at `from`: the ray hits there at
/// once, with no normal to speak of, as the shapes overlap.
fn first_along(
    support: impl Fn(Vec3) -> Point,
    first: Point,
    radii: Radii,
    dir: Vec3,
    from: f32,
    to: f32,
    extent: f32,
) -> Option<Reached> {
    let radius = radii.sum();
    let mut t = from;
    let mut x = t * dir;
    let mut simplex = Simplex::new(first);
    // At first, the plane across `dir` at `from`: see [`Reached::normal`].
    let mut normal = -dir;
    let hit = |simplex: Simplex, t: f32, x: Vec3, normal: Vec3| Reached {
        t,
        x,
        extent,
        simplex,
        normal,
    };
    // From `x` to the point of the simplex nearest to it.
    let (mut near, _) = simplex.nearest(x, false);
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
        let before = t;
        if gap > 0.0 {
            // The plane `gap` along `towards` separates `x` from the set, so the ray either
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
        // A new point found from the same `x` is nearer than the simplex along `near`, so
        // without rounding, the part of the new simplex nearest to `x` has it as a corner.
        // Rounding can make the simplex as it was as near, as when it reaches across the set
        // close to a face that the ray runs nearly along: its way to the set is then off by
        // more than the angle the ray meets the face at, and the steps along it go nowhere.
        //
        // So no step is taken twice: each moves `x`, or takes in a point that the simplex didn't
        // have. One it had is further off along `near` than `radius`, by more than a rounding, so
        // it moves `x`.
        let new = t == before && !simplex.points[..simplex.len].contains(&Vec3A::from(p.at));
        simplex.push(p);
        (near, _) = simplex.nearest(x, new);
    }
    let excess = near.length() - radius;
    let scale = simplex.size(x).max(extent);
    (excess <= STALL_TOLERANCE * scale).then(|| hit(simplex, t, x, normal))
}

/// Where a ray cast reached the set, as [`first_along`] gives it, or a way out, as [`Sweep::out`] does.
struct Reached {
    /// How far along the ray.
    t: f32,
    /// The ray's point there.
    x: Vec3,
    /// The set's length along the ray.
    extent: f32,
    /// The ray cast's simplex there.
    simplex: Simplex,
    /// Without rounding, the last plane found to separate the ray's point from the set holds it
    /// once the ray reaches it, so its normal is the set's there: the plane across the ray at
    /// its start, if it found none.
    normal: Vec3,
}

impl Reached {
    /// The set's size, as the ray cast measures it.
    fn size(&self) -> f32 {
        self.simplex.size(self.x).max(self.extent)
    }

    /// [`hit`](Self::hit), by a few support points where they do: a curved set's normal and point
    /// come first by [`Simplex::quick`], from the last separating plane's normal, where the set
    /// there is a face, an edge or a point of a curve, as the set of a game's own ball or box is
    /// nearly everywhere, and `hit`'s steps are for where it finds none, as where a curve meets
    /// a face. With `hit` alone, a hit from outside took a game's own ball and box 1.6 to 2.2
    /// times as long as with the normal as GJK left it, and with it alone in the tries of a way
    /// out, in [`out_along`], a `cast` of two such balls took up to 862 support points of the pairs
    /// `own3d` draws, where it takes 193.
    fn touch<C: Cores>(
        self,
        support: impl Fn(Vec3) -> Point,
        radii: Radii,
        dir: Vec3,
    ) -> RayHit {
        if C::CAN_CURVE && radii.curved {
            let normal = unit(self.normal).unwrap_or(-dir);
            let (radius, size) = (radii.sum(), self.size());
            let quick = Simplex::quick(&support, normal, self.x, radius, size);
            if let Some((normal, face)) = quick {
                let core = self.x - normal * radius;
                return RayHit {
                    normal,
                    point: face.witness(core) + normal * radii.b,
                };
            }
        }
        self.hit::<C>(support, radii, dir)
    }

    /// Where the ray reached the set, with the set's normal there and the point where the
    /// shapes touch, for a query that answers them: `toi` and `toi_and_exit` take `t` alone.
    /// `support`, `radii` and `dir` are the ray cast's.
    ///
    /// With rounding, the normal is out from the set's nearest point: the ray stops as soon as it
    /// is close enough to the set, which it can be with that point far along a face from where it
    /// should be, so the simplex settles on it first. A set with no radius but for a rounding is no
    /// distance from the ray's point, so a polytope keeps the last separating plane's normal, its
    /// face's, while a curved set has no face for the plane to lie on, and settles from [`STEP_OUT`] of
    /// its size out along it: from there, the nearest point is near where the ray reached the set, and
    /// the normal square on to any direction in which the set is flat. The normal of a curved set is
    /// then brought to where it holds the ray's point, by [`Simplex::align`], as one found by
    /// distances is good only to the square root of their rounding over the radius of curvature,
    /// while the support points move by the radius times the normal's error, so that Newton's
    /// method on them is good to a rounding over the radius. The point where the shapes touch is
    /// the cores' one below the ray's: by the set's face, where `align` found one, by
    /// [`Simplex::face`]; by a shape whose face along the normal is one point, by
    /// [`Simplex::by_shapes`]; and otherwise by GJK's points found again along the normal, by
    /// [`Simplex::refresh`].
    fn hit<C: Cores>(
        mut self,
        support: impl Fn(Vec3) -> Point,
        radii: Radii,
        dir: Vec3,
    ) -> RayHit {
        debug_assert!(C::CAN_CURVE || !radii.curved, "a core that can't be curved is");
        let normal = if self.simplex.is_rounded(self.x, radii) {
            -self.simplex.settle(&support, self.x)
        } else if C::CAN_CURVE && radii.curved {
            let normal = unit(self.normal).unwrap_or(-dir);
            let out = self.x + normal * (STEP_OUT * self.size());
            -self.simplex.settle(&support, out)
        } else {
            self.normal
        };
        let normal = unit(normal).unwrap_or(-dir);
        if C::CAN_CURVE && radii.curved {
            let slack = self.simplex.rounding(self.x, radii.sum());
            let (normal, flat) = self.simplex.align(&support, normal, self.x, radii.sum());
            let size = self.size();
            // The cores' point below the ray's, which the simplex has to hold.
            let core = self.x - normal * radii.sum();
            let on_face =
                flat.is_some_and(|flat| self.simplex.face(&support, normal, flat, core, slack));
            // A shape's own point can stand in for one it already was, as a ball's center does, and
            // leave the other's, GJK's from normals that were off, as far from `core` as they were.
            let held = on_face
                || self.simplex.by_shapes(&support, normal, core, slack)
                    && self.simplex.gap_and_witness(core).0.sqrt() <= slack + TILT * size;
            if !held {
                self.simplex.refresh(&support, normal, core, size);
            }
            return RayHit {
                normal,
                point: self.simplex.witness(core) + normal * radii.b,
            };
        }
        RayHit {
            normal,
            point: self.simplex.witness(self.x) + normal * radii.b,
        }
    }
}

/// How [`Simplex::quick`] turns the normal for a miss, by Newton's method.
#[derive(Clone, Copy)]
enum Turn {
    /// At a point of a curve: by how the miss changes as the normal tilts along `e1` and `e2`,
    /// across the normal, the `rates`, row by row, whose determinant is `det`.
    Point {
        e1: Vec3,
        e2: Vec3,
        rates: [f32; 4],
        det: f32,
    },
    /// On an edge, along which the set is flat: `across` it alone, where the miss changes by
    /// `rate` for each radian.
    Edge { across: Vec3, rate: f32 },
}

impl Turn {
    /// How to tilt the normal for the face to miss by nothing, where it misses by `miss`.
    fn step(self, miss: Vec3) -> Vec3 {
        match self {
            Self::Point {
                e1,
                e2,
                rates: [a, b, c, d],
                det,
            } => {
                let (m1, m2) = (miss.dot(e1), miss.dot(e2));
                e1 * ((b * m2 - d * m1) / det) + e2 * ((c * m1 - a * m2) / det)
            }
            Self::Edge { across, rate } => across * (-miss.dot(across) / rate),
        }
    }
}

/// Up to four points of a convex set, the fewest whose hull holds the point of it nearest to
/// the ray's current point, and the points of `b` they come from.
///
/// They are kept as `Vec3A`s, each written and read in one go, and worked with as `Vec3`s, by
/// [`at`](Self::at) and [`on_b`](Self::on_b): a `Vec3` is written number by number and read two at a
/// time, which waits for both to be written, and took a cast 1.05 times as long.
#[derive(Clone, Copy)]
struct Simplex {
    points: [Vec3A; 4],
    on_b: [Vec3A; 4],
    len: usize,
}

/// The faces of a tetrahedron, each with the corner opposite it last.
const FACES: [[usize; 4]; 4] = [[0, 1, 2, 3], [0, 1, 3, 2], [0, 2, 3, 1], [1, 2, 3, 0]];

impl Simplex {
    fn new(p: Point) -> Self {
        Self {
            points: [p.at.into(); 4],
            on_b: [p.on_b.into(); 4],
            len: 1,
        }
    }

    /// Its point at `i`.
    fn at(&self, i: usize) -> Vec3 {
        self.points[i].into()
    }

    /// The point of `b` that its point at `i` comes from.
    fn on_b(&self, i: usize) -> Vec3 {
        self.on_b[i].into()
    }

    fn push(&mut self, p: Point) {
        // `nearest` keeps at most three points unless the hull holds `x`, which ends the cast.
        debug_assert!(self.len < 4);
        self.points[self.len] = p.at.into();
        self.on_b[self.len] = p.on_b.into();
        self.len += 1;
    }

    /// The point of `b` that the simplex's point nearest to `x` comes from: the same
    /// combination of the points of `b` as that point is of the simplex's points.
    ///
    /// A tetrahedron holds `x` only once the ray has reached the set's boundary, so `x` is as
    /// close to one of its faces, and that face's point nearest to `x` stands in for it. Its
    /// own combination could be far off: two of its points can come from one point of `b` and
    /// lie almost on top of each other.
    fn witness(&self, x: Vec3) -> Vec3 {
        self.gap_and_witness(x).1
    }

    /// [`witness`](Self::witness), after the square of how far its point is from `x`.
    fn gap_and_witness(&self, x: Vec3) -> (f32, Vec3) {
        match self.len {
            1 => ((self.at(0) - x).length_squared(), self.on_b(0)),
            2 => self.on_edge(x, 0, 1),
            3 => self.on_triangle(x, [0, 1, 2]),
            _ => {
                FACES
                    .map(|[i, j, k, _]| self.on_triangle(x, [i, j, k]))
                    .into_iter()
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .expect("a tetrahedron has faces")
            }
        }
    }

    /// Finds every point again, along `normal` tilted away from their middle, by [`fresh`](Self::fresh),
    /// and brings them toward `x` by [`toward`](Self::toward), each tilted by [`TILT`], so that the
    /// simplex is of the set's face along `normal`, if it then holds `x` as well as it did, within
    /// a rounding and the tilt times `size`, the set's. Not brought toward `x`, three points of a
    /// pentagon's corners held it within 3e-7 of its fifth, and a `Round`'s point was left there.
    ///
    /// On a curve, GJK keeps points it found along other normals, each off the face by the
    /// radius times how far its normal was off, while below the face's plane only by that times
    /// the angle, within a rounding. Where the shapes touch is a combination of them along any
    /// way in which the set is flat, which those offsets slant: a ball against an edge 18 long,
    /// with points found along normals 1e-3 rad along it, touched 3.4e-3 along the edge from
    /// where it should. Tilted away from the others, a point comes back at its own end of the
    /// edge, or corner of the face, so long as the tilt is more than the normal is off along
    /// the flat way, by a rounding of the face's corners. Tilted further, the points from a curve
    /// are the radius times the tilt apart, and where the shapes touch was off by as much: up to
    /// 1e-2, 7893 contacts of 546,000 were wrong in the suites, where by 4e-4 at most, 23 were.
    /// Tilted four times as far again where it didn't hold `x`, as it was while a game's own shape
    /// was rounded in the world, by 2e-4 rad at 1e4 from the origin, it changed no answer.
    fn refresh(&mut self, support: impl Fn(Vec3) -> Point, normal: Vec3, x: Vec3, size: f32) {
        let before = self.gap_and_witness(x).0;
        let mut fresh = self.fresh(&support, normal, TILT);
        fresh.toward(&support, normal, x, TILT);
        // Distances, not their squares, which a radius makes the radius times them.
        let slack = self.rounding(x, 0.0) + TILT * size;
        let limit = before.sqrt() + slack;
        if fresh.gap_and_witness(x).0 <= limit * limit {
            *self = fresh;
        }
    }

    /// Takes either shape's point along `normal` for every point of the simplex, keeping the
    /// other's, if the simplex then holds `x` as well as it did, within `slack`, and says
    /// whether it did: right where that shape's face along the normal is one point, as a
    /// curved shape's or a corner's is, and the other's points, which GJK found, span its face.
    ///
    /// So a shape's own point is taken only where its face along the normal is one point: where
    /// its support point, along the normal tilted by a sixteenth of [`PROBE`] and four times that
    /// either way along two ways across it, moves four times as far for four times the tilt, as on
    /// a curve, or not at all, as at a corner, each within `slack`, where across a face it jumps as
    /// far for both. Otherwise, from far away, a box's corner held `x` 1e-4 better than a `Round`
    /// touching the box's face, and the point was 5.9e-2 from where they touched.
    ///
    /// Tried and worse: taking that shape's own point wherever its face alone is one point,
    /// without asking whether the simplex then holds `x`, as the other's points from GJK need not
    /// span where they touch. The point is then off by the radius times the normal's error, 1e-2
    /// rad from far away, where GJK's points of a face are exact.
    fn by_shapes(
        &mut self,
        support: impl Fn(Vec3) -> Point,
        normal: Vec3,
        x: Vec3,
        slack: f32,
    ) -> bool {
        let p = support(normal);
        // `a`'s point is `on_b - at`, and `b`'s `on_b`.
        let parts = |q: Point| [q.on_b - q.at, q.on_b];
        let center = parts(p);
        let (u, v) = normal.any_orthonormal_pair();
        let mut one = [true; 2];
        for way in [u, -u, v, -v] {
            let far = parts(support(normal + way * (0.25 * PROBE)));
            let near = parts(support(normal + way * (0.0625 * PROBE)));
            for k in 0..2 {
                let (far, near) = (far[k].distance(center[k]), near[k].distance(center[k]));
                // On a curve, `far` is four times `near`, each within `slack`.
                one[k] &= far <= 8.0 * near + 9.0 * slack && 2.0 * near <= far + 3.0 * slack;
            }
        }
        let before = self.gap_and_witness(x).0;
        let (mut by_a, mut by_b) = (*self, *self);
        for i in 0..self.len {
            by_a.points[i] = (self.on_b(i) - p.on_b + p.at).into();
            by_b.points[i] = (self.at(i) + p.on_b - self.on_b(i)).into();
            by_b.on_b[i] = p.on_b.into();
        }
        let gap = |one: bool, by: &Simplex| one.then(|| by.gap_and_witness(x).0);
        let (gap_a, gap_b) = (gap(one[0], &by_a), gap(one[1], &by_b));
        let limit = before.sqrt() + slack;
        let limit = limit * limit;
        let pick = match (gap_a, gap_b) {
            (Some(gap_a), Some(gap_b)) if gap_b < gap_a => (gap_b, by_b),
            (Some(gap_a), _) => (gap_a, by_a),
            (None, Some(gap_b)) => (gap_b, by_b),
            (None, None) => return false,
        };
        if pick.0 <= limit {
            *self = pick.1;
            return true;
        }
        false
    }

    /// The simplex's points found again along `normal`, each tilted by `tilt` away from their
    /// middle, across the normal: tilted away from the ray's point, two points nearly below it,
    /// which can lie any way from it, both came back at one end of a capsule's side, and the
    /// point was left 5.4e-3 from where a `Round` touched it. So did they each tilted toward its
    /// own support direction, or toward where it lies, alone.
    fn fresh(&self, support: impl Fn(Vec3) -> Point, normal: Vec3, tilt: f32) -> Self {
        let mut fresh = *self;
        let middle = self.points[..self.len].iter().map(|&p| Vec3::from(p)).sum::<Vec3>() / self.len as f32;
        for i in 0..self.len {
            let side = self.at(i) - middle;
            let side = side - normal * side.dot(normal);
            let p = support(unit(side).map_or(normal, |side| normal + side * tilt));
            fresh.points[i] = p.at.into();
            fresh.on_b[i] = p.on_b.into();
        }
        fresh
    }

    /// How far, across `normal`, the face of the set along it misses the cores' point below `x`,
    /// `radius` back along `normal`, and how far it is out along `normal` from there: the face as
    /// the simplex's points, found again along `normal` and brought toward the point by
    /// [`toward`](Self::toward), have it, and no miss where it holds the point within a rounding.
    /// Measured from `x`, a normal tilted along a flat way missed by `radius` times the tilt, and
    /// Newton's method on the miss drifted along it: from far away, a `Round`'s point was left
    /// 4.5e-2 along a capsule's side. By the points found again alone, a part of a polyhedron's
    /// face missed by 8750, where its edge, past which a `Round` touched, was 17 from the point,
    /// and the method took the face for flat both ways. No part of the miss is left out for being
    /// along a flat way: left out, a way the support point jumped across a face, 39° from the edge
    /// that a `Round` touched past, hid the miss along that edge, from far away.
    fn miss(
        &self,
        support: impl Fn(Vec3) -> Point,
        normal: Vec3,
        x: Vec3,
        radius: f32,
    ) -> (Vec3, f32) {
        let mut fresh = self.fresh(&support, normal, TILT);
        let core = x - normal * radius;
        let near = fresh.toward(&support, normal, core, TILT);
        let out = near.dot(normal);
        let miss = near - normal * out;
        // Held, as far as rounding lets it tell, the face holds the point.
        let held = miss.length() <= fresh.rounding(core, 0.0);
        (if held { Vec3::ZERO } else { miss }, out)
    }

    /// Brings the simplex, of points of the set's face along `normal`, to the part of that face
    /// nearest to `x` across `normal`, and gives the vector from `x` to its point nearest to `x`:
    /// GJK in the face's plane, with its support points along `normal` tilted by `tilt` toward
    /// `x`, so that the face is the set's, not the part of it that the simplex's points span. On
    /// a curve, the face is a point, and the first tilt comes back `tilt` round the curve, past
    /// which the next comes back the same.
    fn toward(
        &mut self,
        support: impl Fn(Vec3) -> Point,
        normal: Vec3,
        x: Vec3,
        tilt: f32,
    ) -> Vec3 {
        // `x` moved along `normal` into the face's plane, so that the nearest point is across it.
        let level = (self.at(0) - x).dot(normal);
        let x_on = x + normal * level;
        let rounding = self.rounding(x_on, 0.0);
        let (mut near, _) = self.nearest(x_on, false);
        for _ in 0..GJK_MAX_ITERATIONS {
            let across = near - normal * near.dot(normal);
            let length = across.length();
            if length <= rounding {
                break;
            }
            let way = -across / length;
            let p = support(normal + way * tilt);
            let known = self.points[..self.len].contains(&Vec3A::from(p.at));
            // No further toward `x` than the nearest point, as far as rounding lets it tell.
            if known || (p.at - (x_on + near)).dot(way) <= rounding {
                break;
            }
            self.push(p);
            (near, _) = self.nearest(x_on, true);
        }
        near + x_on - x
    }

    /// The set's normal at `x`, on the set rounded by `radius`, from `normal`, with the points of
    /// its face along it, which hold the cores' point below `x`: where the set there is a face,
    /// an edge or a point of a curve, which a few support points tell, and `None` where it is
    /// none of them as far as those tell, as where a curve meets a face, which is
    /// [`align`](Self::align)'s. `size` is the set's.
    ///
    /// The face along `normal`, from its support point toward the cores' point by
    /// [`toward`](Self::toward), holds that point already on a polytope's face, and `normal` is
    /// the set's. Where the face is one point, it is a curve's, and Newton's method brings the
    /// support point to the cores' point, by how it moves as the normal tilts by [`PROBE`] each
    /// way across it, measured once; where it is two, an edge's, flat along it, the method goes
    /// across the edge alone, on how far the face misses. The normal is kept once its face is
    /// within a rounding and [`RELATIVE_TOLERANCE`] of `size` of the cores' point, and it has
    /// [`QUICK_TOLERANCE`] left to turn at most, by how far the miss came for the last step: by
    /// the probes' rate, one that crossed a face's end, which takes the set for flatter than it
    /// is, would stop the method short. So what it keeps holds the cores' point as `align`'s
    /// does, and what it can't bring there is left to `align`.
    fn quick(
        support: impl Fn(Vec3) -> Point,
        normal: Vec3,
        x: Vec3,
        radius: f32,
        size: f32,
    ) -> Option<(Vec3, Self)> {
        // The set's face along `normal`, how far it misses the cores' point across the normal,
        // and how far out along it the face is from there.
        let face_of = |normal: Vec3| {
            let core = x - normal * radius;
            let mut face = Self::new(support(normal));
            let near = face.toward(&support, normal, core, TILT);
            let out = near.dot(normal);
            (face, near - normal * out, out)
        };
        let (face, mut miss, out) = face_of(normal);
        if miss.length() <= face.rounding(x - normal * radius, 0.0) {
            return Some((normal, face));
        }
        let top = face.at(0);
        // How the support point moves as the normal tilts along `e`, for each radian: the miss
        // changes by that, less how far the cores' point is below the face, as in `align`.
        let moved = |e: Vec3| (support(normal + e * PROBE).at - top) / PROBE;
        let below = radius - out;
        let turn = match face.len {
            1 => {
                let (e1, e2) = normal.any_orthonormal_pair();
                let (by_e1, by_e2) = (moved(e1), moved(e2));
                let (a, c) = (by_e1.dot(e1) + below, by_e1.dot(e2));
                let (b, d) = (by_e2.dot(e1), by_e2.dot(e2) + below);
                let det = a * d - b * c;
                // Toward the cores' point, the miss shrinks either way across the normal.
                let shrinks = det > f32::EPSILON * (a * a + b * b + c * c + d * d) && a + d > 0.0;
                if !shrinks {
                    return None;
                }
                Turn::Point {
                    e1,
                    e2,
                    rates: [a, b, c, d],
                    det,
                }
            }
            2 => {
                let along = face.at(1) - top;
                let along = unit(along - normal * along.dot(normal))?;
                let across = normal.cross(along);
                let rate = moved(across).dot(across) + below;
                let shrinks = rate > 0.0;
                if !shrinks {
                    return None;
                }
                Turn::Edge { across, rate }
            }
            _ => return None,
        };
        let mut normal = normal;
        for _ in 0..QUICK_STEPS {
            let by = turn.step(miss);
            let near = by.length() <= QUICK_REACH;
            if !near {
                return None;
            }
            let next = unit(normal + by)?;
            let (face, next_miss) = match turn {
                Turn::Point { .. } => {
                    let p = support(next);
                    let from = p.at - (x - next * radius);
                    (Self::new(p), from - next * from.dot(next))
                }
                Turn::Edge { .. } => {
                    let (face, miss, _) = face_of(next);
                    (face, miss)
                }
            };
            let (before, length) = (miss.length(), next_miss.length());
            let nearer = length < before;
            if !nearer {
                return None;
            }
            let left = by.length() * length / (before - length);
            (normal, miss) = (next, next_miss);
            let slack = face.rounding(x, radius) + RELATIVE_TOLERANCE * size;
            if length <= slack && left <= QUICK_TOLERANCE {
                return Some((normal, face));
            }
        }
        None
    }

    /// A way out along which the set reaches less far from `origin` than along `normal`, by more
    /// than `rounding`, if there is one down the way across `normal` in which the reach falls
    /// fastest: where it stops falling along that way. `None` where the set's face along
    /// `normal` holds the point straight out from `origin`, as [`quick`](Self::quick) takes it,
    /// with `radius` for the rounding alone: looking either way across it from there found nothing
    /// that the other way round, which [`out_along`] asks first, doesn't.
    ///
    /// How far the set reaches along a way out is how far out along it its support point is,
    /// exact to a rounding, and as the way out tilts, it falls by how far across it the set's
    /// face is from the point straight out from `origin`, the miss that `quick` goes by, for
    /// each radian. So it falls fastest toward that point, and along that way, it stops falling
    /// where the support point is no longer behind the way out: first looked for
    /// [`LOWER_PROBE`] along, then four times as far while the reach still falls, and then
    /// between the last two of those, by a secant on how far behind it is, with the end that it
    /// keeps twice counted for half as much (the Illinois method), so that both ends close in
    /// where the support point jumps, across a face, as they do on a curve.
    ///
    /// Where the face's part nearest that point is an edge, the reach has a crease there: every
    /// way out square on to the edge has it for its face, and off those, the reach rises by the
    /// edge's length for each radian. So the search goes along the crease, with the way out and
    /// the way it tilts both squared to the edge first: left within [`TILT`] of it, as `normal`
    /// can be, the support point along each tilt was one end of the edge or the other, by
    /// rounding.
    ///
    /// It needs no ray cast, and no slope of the normal where `a` leaves, which near the middle
    /// of a set that is nearly a ball is within that normal's rounding: Newton's method on that
    /// turn left a game's own ball, 51,610 deep in its own capsule with its center 96 from the
    /// capsule's core, on a way out along which the set reached 122 further, from EPA's, 1.9 rad
    /// off.
    fn lower(
        support: impl Fn(Vec3) -> Point,
        normal: Vec3,
        origin: Vec3,
        radius: f32,
        rounding: f32,
    ) -> Option<Vec3> {
        let top = support(normal);
        let reach = (top.at - origin).dot(normal);
        let mut face = Self::new(top);
        let near = face.toward(&support, normal, origin, TILT);
        let miss = near - normal * near.dot(normal);
        let slope = miss.length();
        if slope <= face.rounding(origin - normal * radius, 0.0) {
            return None;
        }
        let way = -miss / slope;
        let (from, way) = if face.len == 2 {
            // The unit vector along the edge, by its two ends again, tilted along it either
            // way: `toward` tilts toward the point, across the edge too, and round a curved
            // edge the point it finds is the radius times the tilt across from the other, so
            // that their line was 1.7e-4 rad off an edge 0.6 radii long, and a search along
            // the crease left it.
            let along = face.at(1) - face.at(0);
            let along = unit(along - normal * along.dot(normal))? * TILT;
            let along = unit(support(normal + along).at - support(normal - along).at)?;
            let from = unit(normal - along * normal.dot(along))?;
            (from, unit(way - along * way.dot(along))?)
        } else {
            (normal, way)
        };
        // Square on to the way out once more, at its own length: `miss` is what is left of a
        // vector as long as the reach, so its rounding along the way out is a rounding of the
        // reach, which is not small beside a short miss, and the reach times it was taken for
        // the reach rising.
        let way = unit(way - from * way.dot(from))?;
        // The way out tilted from `from` along `way`, by twice the angle whose tangent is `t`:
        // how far the set reaches along it, how far ahead of it the support point is, which is
        // how the reach changes with `t` but for a positive factor, and the way out.
        let at = |t: f32| {
            let dir = unit(from * (1.0 - t * t) + way * (2.0 * t))?;
            let p = support(dir).at - origin;
            Some((p.dot(dir), p.dot(way * (1.0 - t * t) - from * (2.0 * t)), dir))
        };
        // The tilts between which the reach stops falling: behind the way out at `lo`, and no
        // longer at `hi`, once one is found, with the reach and the way out there.
        let (mut lo, mut behind) = (0.0, -slope);
        let mut hi = None;
        let mut lowest = (reach, None);
        let mut t = LOWER_PROBE;
        for _ in 0..LOWER_WIDENINGS {
            let (reached, ahead, dir) = at(t)?;
            let lower = reached < lowest.0;
            if lower {
                lowest = (reached, Some(dir));
            }
            if ahead >= 0.0 {
                hi = Some((t, ahead, reached, dir));
                break;
            }
            // Past a rise, where it falls again, is another way out.
            if !lower {
                break;
            }
            (lo, behind) = (t, ahead);
            t *= 4.0;
        }
        if let Some((mut hi, mut ahead, mut hi_reached, mut hi_dir)) = hi {
            let mut kept_hi = None;
            for _ in 0..LOWER_NARROWINGS {
                let width = hi - lo;
                if width <= LOWER_WIDTH || ahead <= 0.0 {
                    break;
                }
                let t = lo + width * (behind / (behind - ahead));
                let t = t.clamp(lo + 0.01 * width, hi - 0.01 * width);
                let (reached, slope, dir) = at(t)?;
                if reached < lowest.0 {
                    lowest = (reached, Some(dir));
                }
                if slope < 0.0 {
                    (lo, behind) = (t, slope);
                    if kept_hi == Some(true) {
                        ahead *= 0.5;
                    }
                    kept_hi = Some(true);
                } else {
                    (hi, ahead, hi_reached, hi_dir) = (t, slope, reached, dir);
                    if kept_hi == Some(false) {
                        behind *= 0.5;
                    }
                    kept_hi = Some(false);
                }
            }
            // Where it stops falling, unless the reach there is not the lowest found, within a
            // rounding, as where it rises and falls between the two.
            if hi_reached <= lowest.0 + rounding {
                lowest = (hi_reached, Some(hi_dir));
            }
        }
        let (lowest, dir) = lowest;
        dir.filter(|_| lowest < reach - rounding)
    }

    /// The set's normal at `x`, on the set rounded by `radius`, by Newton's method on where its
    /// support points are, from `normal`, and a way along which the set is flat there, if `x`
    /// is on a face of it, as far as the method can tell.
    ///
    /// It goes on once the miss is within the slack that its caller holds the point to: from far
    /// away, its steps below that still mattered.
    fn align(
        &self,
        support: impl Fn(Vec3) -> Point,
        normal: Vec3,
        x: Vec3,
        radius: f32,
    ) -> (Vec3, Option<Vec3>) {
        let mut normal = normal;
        // The first way along which the set was found flat, as the support point jumped across
        // its face.
        let mut first_flat = None;
        let (mut miss, mut out) = self.miss(&support, normal, x, radius);
        let mut steps = 0;
        while steps < ALIGN_STEPS {
            let length = miss.length();
            if length.is_nan() || length <= 0.0 {
                break;
            }
            let m = miss / length;
            let probe = |tilt: f32| support(normal + m * tilt).at;
            let center = probe(0.0);
            let [ahead, back, near_ahead, near_back] =
                [PROBE, -PROBE, 0.25 * PROBE, -0.25 * PROBE].map(probe);
            let moved = |p: Vec3| (p - center).dot(m);
            // On a curve, the support point moves about as far either way, and four times as
            // far for four times the tilt: where it jumps, across a face, the miss is along a
            // flat way, whose length is the jump with no tilt. Where it jumps ahead, and `x` is
            // behind where it was, as the miss points from `x` to the face, the face goes on
            // away from `x`, which is on the curve behind its end, as a capsule's beside its
            // side, as far as the probe found it curved: without the second test, as a face's
            // corners tie along its normal, 294 contacts of 2.1 million were wrong, where there
            // were 4, and without the cap, a normal turned along `vel`.
            let even = |far: f32, near: f32| near > 0.0 && 2.0 * near <= far && far <= 8.0 * near;
            let (ahead_by, back_by) = (moved(ahead), -moved(back));
            let (near_ahead_by, near_back_by) = (moved(near_ahead), -moved(near_back));
            let ahead_even = even(ahead_by, near_ahead_by);
            let back_even = even(back_by, near_back_by);
            // How fast the miss changes on a curve whose core's support point moves at
            // `core_rate`: less the depth, as `x` is that far below the face.
            let rate = |core_rate: f32| Some(core_rate + radius - out).filter(|&rate| rate > 0.0);
            // The normal tilted toward `x` by `tilt`, if the miss is smaller there.
            let tilted = |tilt: Option<f32>| {
                let next = unit(normal - m * tilt.filter(|&tilt| tilt > 0.0)?)?;
                let (next_miss, next_out) = self.miss(&support, next, x, radius);
                (next_miss.length() < length).then_some((next, next_miss, next_out))
            };
            let curve = if back_even
                && ahead_even
                && ahead_by.min(back_by) >= SYMMETRY * ahead_by.max(back_by)
            {
                Some(rate((ahead_by + back_by) / (2.0 * PROBE)).map(|rate| length / rate))
            } else if back_even && ahead_by > back_by && (x - center).dot(m) <= 0.0 {
                Some(rate(back_by / PROBE).map(|rate| (length / rate).min(PROBE)))
            } else {
                None
            };
            if let Some(tilt) = curve {
                let Some(next) = tilted(tilt) else {
                    break;
                };
                (normal, miss, out) = next;
                steps += 1;
                continue;
            }
            // Curved either way as far as the near probes, where only the far one back jumps,
            // across a face, as far as they found it curved: in 2D, a `Round` from 1e4 across
            // touched a `Pill` 25 from its end, 4.8e-4 rad round it.
            let near_curve = ahead_even
                && near_ahead_by.min(near_back_by) >= SYMMETRY * near_ahead_by.max(near_back_by);
            let near_rate = rate((near_ahead_by + near_back_by) / (0.5 * PROBE));
            let near_tilt = near_rate.map(|rate| (length / rate).min(0.25 * PROBE));
            if near_curve && let Some(next) = tilted(near_tilt) {
                (normal, miss, out) = next;
                steps += 1;
                continue;
            }
            // Where it jumps back, toward `x`, across a face to the curve past the face's far
            // edge, which moves on from there as fast as from `near_back` to `back`, Newton's
            // step on that curve, from where the near probe landed, takes `x` onto it if `x` is
            // past the edge: from far away, a `Round`'s normal was left on a box's face, 6e-3
            // rad from where it touched the edge beyond, and its point 4.3e-2 from there. The
            // support point ahead can jump too, past the near probe, across another face.
            let jumps_back = !back_even && near_back_by >= JUMP * near_ahead_by && near_back_by < back_by;
            let landing = near_back_by + (radius - out) * 0.25 * PROBE;
            let far = rate((back_by - near_back_by) / (0.75 * PROBE));
            let far_tilt =
                far.map(|far| (0.25 * PROBE + ((center - x).dot(m) - landing) / far).min(PROBE));
            if jumps_back && let Some(next) = tilted(far_tilt) {
                (normal, miss, out) = next;
                steps += 1;
                continue;
            }
            let halfway = 0.5 * (near_ahead_by + near_back_by);
            let jumped = |tilt: f32| -moved(probe(-tilt)) > halfway;
            // Where it jumps back, but not yet at Newton's step on the curve ahead, `x` is on that
            // curve, short of the face: in 2D, a `Pill`'s end touched a `Round` 2.2e-3 rad round
            // from its side, which the probe back reached, and the point was left 2.3e-3 off.
            let short = rate(ahead_by / PROBE)
                .map(|rate| (length / rate).min(0.25 * PROBE))
                .filter(|&tilt| !jumped(tilt));
            if jumps_back && let Some(next) = tilted(short) {
                (normal, miss, out) = next;
                steps += 1;
                continue;
            }
            let (far, near) = (ahead - back, near_ahead - near_back);
            let Some(flat) = unit(near - (far - near) / 3.0) else {
                break;
            };
            let again = first_flat.is_some();
            let first = *first_flat.get_or_insert(flat);
            if jumps_back {
                // Otherwise `x` is on the face, and the normal is brought onto it, where the
                // support point jumps, bisected between the tilts that leave it at the face's
                // near edge and take it to the far one: from far away, GJK's normal was 4e-4
                // rad off a box's face, which tilted by `TILT` didn't find, and a `Round`'s
                // point 4.5e-2 from where it touched. Where no tilt back keeps it, the normal is
                // the face's already, within the last bracket: moved by half of it, 2e-5 rad, a
                // `Pill`'s way out of a segment went 4e-4 rad off, 3e-3 deeper.
                let (mut kept, mut jumps) = (0.0, 0.25 * PROBE);
                for _ in 0..SIDE_STEPS {
                    let mid = 0.5 * (kept + jumps);
                    if jumped(mid) {
                        jumps = mid;
                    } else {
                        kept = mid;
                    }
                }
                if kept > 0.0
                    && let Some(next) = unit(normal - m * (0.5 * (kept + jumps)))
                {
                    let (next_miss, next_out) = self.miss(&support, next, x, radius);
                    if next_miss.length() <= length {
                        (normal, miss, out) = (next, next_miss, next_out);
                        // Once on the face, the miss is measured from it, and Newton's method
                        // goes on: from far away, GJK's normal was 7e-4 rad off a face, so that
                        // the support points along it tilted by `TILT` were one corner, the way
                        // the support point jumped from there went across the face, 39° from the
                        // edge that a `Round` touched past, and its point was left 4e-2 off.
                        if !again {
                            continue;
                        }
                    }
                }
            }
            // Found flat twice, or where the normal stays, as the probes would find it again.
            // Aligning again from the normal tilted toward `x`, where the set is flat both ways but
            // the face misses it, was worse: at an edge, it found the same flat way twice, and
            // pulled a right normal onto the face beside.
            return (normal, Some(first));
        }
        (normal, None)
    }

    /// Takes the set's face along `normal`, its support points along it tilted by [`TILT`]
    /// either way along `flat`, a way along which it is flat, and the way across both, and then
    /// toward `x` by [`toward`](Self::toward), if it holds `x` as well as the simplex did, within
    /// `slack`, and says whether it did: GJK's points can be three of a box's face's corners where
    /// a ball touches it within the fourth's half, which then hold `x` by none of them, and the
    /// four tilts, two of a pentagon's five corners, where a `Round` touched it 3.3e-7 from them.
    fn face(
        &mut self,
        support: impl Fn(Vec3) -> Point,
        normal: Vec3,
        flat: Vec3,
        x: Vec3,
        slack: f32,
    ) -> bool {
        let Some(u) = unit(flat - normal * flat.dot(normal)) else {
            return false;
        };
        let v = normal.cross(u);
        // Along both ways at once, so that no corner ties with the next.
        let mut face = Simplex::new(support(normal + (u + v) * TILT));
        for tilt in [u - v, -u - v, -u + v] {
            face.push(support(normal + tilt * TILT));
        }
        face.toward(&support, normal, x, TILT);
        let limit = self.gap_and_witness(x).0.sqrt() + slack;
        let kept = face.gap_and_witness(x).0 <= limit * limit;
        if kept {
            *self = face;
        }
        kept
    }

    /// The point nearest to `x` on the edge between the simplex's points `i` and `j`: the
    /// square of how far it is from `x`, and the point of `b` it comes from.
    fn on_edge(&self, x: Vec3, i: usize, j: usize) -> (f32, Vec3) {
        let [p, q, x] = [self.at(i), self.at(j), x].map(|p| p.as_dvec3());
        let (edge, length_squared) = (q - p, (q - p).length_squared());
        let s = if length_squared > 0.0 {
            ((x - p).dot(edge) / length_squared).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let gap = (p + edge * s - x).length_squared();
        (gap as f32, self.on_b(i) + (self.on_b(j) - self.on_b(i)) * s as f32)
    }

    /// [`on_edge`](Self::on_edge) for the triangle of the simplex's points at `corners`.
    fn on_triangle(&self, x: Vec3, corners: [usize; 3]) -> (f32, Vec3) {
        let [i, j, k] = corners;
        let [a, b, c] = corners.map(|i| self.at(i).as_dvec3());
        let normal = face_normal(a, b, c);
        let normal_squared = normal.length_squared();
        let (ab, ac, ax) = (b - a, c - a, x.as_dvec3() - a);
        // Seen along the normal, the weights of `b` and `c` are the areas of the triangles that
        // `x` makes with the other corners, over the whole, and `a`'s what is left, so that they
        // sum to 1. Each corner's area seen from `x` was a difference of products of how far the
        // corners are from `x`, which cancel where the triangle is small and `x` is off it: one
        // 5e-4 across, 0.08 away, had weights that summed to 0.999, and put the point 2e-3 from
        // the corner of `b` that all three came from.
        let v = ax.cross(ac).dot(normal);
        let w = ab.cross(ax).dot(normal);
        let u = normal_squared - v - w;
        // A sliver's plane is a rounding's, so the weights seen along its normal put a point of
        // it anywhere along it: of two corners 5e-7 apart and one 3.2 away, 2.9e-3 from where
        // the edges have the point nearest to `x`. Each candidate is a point of the triangle,
        // so the nearest of them is right.
        let edges = [(i, j), (j, k), (k, i)]
            .map(|(p, q)| self.on_edge(x, p, q))
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("a triangle has edges");
        if normal_squared > 0.0 && u >= 0.0 && v >= 0.0 && w >= 0.0 {
            let [v, w] = [v, w].map(|m| m / normal_squared);
            let gap = (ab * v + ac * w - ax).length_squared() as f32;
            let [v, w] = [v, w].map(|m| m as f32);
            let on_b = self.on_b(i);
            let on_b = on_b + (self.on_b(j) - on_b) * v + (self.on_b(k) - on_b) * w;
            if gap <= edges.0 {
                return (gap, on_b);
            }
        }
        edges
    }

    /// Brings the simplex to the set's point nearest to `x` by GJK, and gives the vector from
    /// `x` to it: zero if the set holds `x`. It stops once no point of the set is nearer, as
    /// far as rounding lets it tell: for a polytope, once the support point it finds is one it
    /// has. It looks at every face of the simplex after each new point, where the ray cast leaves
    /// out the one across from it: where rounding has that face the nearer, it stops there, with
    /// the better answer (`backlog/performance.md`).
    ///
    /// Whether it is nearer is asked in `f64`, as the point is found ([`nearest`](Self::nearest)). A
    /// step towards a point far off along the set can gain less than an `f32` shows, where the next
    /// gains it all: by `f32`, a capsule of a game's own on a box's edge was 1.5 skins off it, and a
    /// move didn't take it out to its skin.
    fn settle(&mut self, support: impl Fn(Vec3) -> Point, x: Vec3) -> Vec3 {
        let (mut near, mut squared) = self.nearest(x, false);
        for _ in 0..GJK_MAX_ITERATIONS {
            if near == Vec3::ZERO {
                break;
            }
            let p = support(-near);
            let known = self.points[..self.len].contains(&Vec3A::from(p.at));
            // No point of the set is nearer than its support point along `near` lets it be.
            let far = (p.at.as_dvec3() - x.as_dvec3()).dot(near.as_dvec3());
            if known || far >= near.as_dvec3().length_squared() {
                break;
            }
            self.push(p);
            let before = squared;
            (near, squared) = self.nearest(x, false);
            if squared >= before {
                break;
            }
        }
        near
    }

    /// How far out along `normal` the simplex's points are from `origin`, at most.
    fn reach(&self, origin: Vec3, normal: Vec3) -> f32 {
        let points = self.points[..self.len].iter();
        let out = points.map(|&p| (Vec3::from(p) - origin).dot(normal));
        out.fold(f32::NEG_INFINITY, f32::max)
    }

    /// How far the simplex's points are from `x`, at most.
    #[inline]
    fn size(&self, x: Vec3) -> f32 {
        let points = &self.points[..self.len];
        let squared = points.iter().map(|&p| Vec3::from(p).distance_squared(x));
        squared.fold(0.0, f32::max).sqrt()
    }

    /// How far from `x` rounding alone can put the simplex's nearest point: a few units of f32
    /// precision in its coordinates, in `x`'s and in `radius`.
    #[inline]
    fn rounding(&self, x: Vec3, radius: f32) -> f32 {
        let points = &self.points[..self.len];
        let squared = points.iter().map(|&p| Vec3::from(p).length_squared());
        let squared = squared.fold(x.length_squared(), f32::max);
        ROUNDING_TOLERANCE * squared.sqrt().max(radius)
    }

    /// Whether `radii` put the cores further apart where they touch, with the ray's point at `x`, than two
    /// units of f32 precision in the coordinates of the simplex's points, so that the way between the two
    /// says which way it goes. By one unit, no shape too thin to have a skin went through another either, and
    /// by a half, 1 in 200 did. By [`rounding`](Self::rounding), 16 of them, a mover's skin at a shape 100
    /// times its size was no radius, and its contact 50 times further off.
    fn is_rounded(&self, x: Vec3, radii: Radii) -> bool {
        radii.sum() > 0.125 * self.rounding(x, 0.0)
    }

    /// The vector from `x` to the point of the simplex's hull nearest to it, and the square of its
    /// length. Drops the points not needed to hold that point, unless the hull holds `x`, where it
    /// returns zero.
    ///
    /// With `new`, the last point pushed is nearer than the simplex was, and the face across
    /// from it, which the simplex was, isn't taken: only the parts of the faces that have it as a
    /// corner, and the inside of a triangle.
    ///
    /// It is found in `f64`, which takes as long, within a few percent: by `f32`, against a large set,
    /// it is off by more than a small radius. A move's box, grown by the skin, 1/256 of its size, hit
    /// one 150 times larger by a normal whose plane cut 178 skins into the two. The vector is an `f32`
    /// one even so: three `f64`s go through memory, which took a ball's way out of a polyhedron 1.04
    /// times as long.
    #[inline]
    fn nearest(&mut self, x: Vec3, new: bool) -> (Vec3, f64) {
        self.nearest_to(x.x, x.y, x.z, new)
    }

    /// [`nearest`](Self::nearest), which LLVM leaves a call: it takes `x` as three numbers, as those go in
    /// registers, where a `Vec3` went through memory and took a cast 1.07 times as long.
    fn nearest_to(&mut self, x: f32, y: f32, z: f32, new: bool) -> (Vec3, f64) {
        let x = Vec3::new(x, y, z);
        let q = self.points.map(|p| Vec3::from(p).as_dvec3() - x.as_dvec3());
        let (near, part) = match self.len {
            1 => return (q[0].as_vec3(), q[0].length_squared()),
            2 => nearest_on_edge(&q, 0, 1),
            3 => nearest_on_triangle(&q, [0, 1, 2], new),
            _ => {
                let tolerance = RELATIVE_TOLERANCE * self.size(x);
                if contains_origin(&q, f64::from(tolerance.max(self.rounding(x, 0.0)))) {
                    return (Vec3::ZERO, 0.0);
                }
                // The first face is the one across from the last corner.
                FACES[usize::from(new)..]
                    .iter()
                    .map(|&[i, j, k, _]| nearest_on_triangle(&q, [i, j, k], false))
                    .min_by(|a, b| a.0.length_squared().total_cmp(&b.0.length_squared()))
                    .expect("a tetrahedron has faces")
            }
        };
        self.keep(part);
        (near.as_vec3(), near.length_squared())
    }

    /// Keeps the points of `part` alone.
    fn keep(&mut self, part: Part) {
        let points = part.corners.map(|i| self.points[i]);
        let on_b = part.corners.map(|i| self.on_b[i]);
        self.points[..3].copy_from_slice(&points);
        self.on_b[..3].copy_from_slice(&on_b);
        self.len = part.len;
    }
}

/// A corner, an edge or a face of a simplex: where its points are in the simplex, the last of them as
/// often as it takes to fill the three places, and how many it has.
///
/// The simplex keeps the points of the nearest part once it is known which that is: copied for each part
/// looked at, they took a cast 1.1 times as long.
#[derive(Clone, Copy)]
struct Part {
    corners: [usize; 3],
    len: usize,
}

/// The point nearest to the origin on the triangle of `q`'s points at `corners`, the
/// simplex's points seen from `x`, and the fewest of those points that hold it. With
/// `skip_first`, it leaves out the edge between the first two corners.
fn nearest_on_triangle(q: &[DVec3; 4], corners: [usize; 3], skip_first: bool) -> (DVec3, Part) {
    let [i, j, k] = corners;
    let normal = face_normal(q[i], q[j], q[k]);
    let normal_squared = normal.length_squared();
    // Seen along the normal, the origin is inside if its weights of the second corner and of the
    // third, and what they leave of the whole for the first, are none less than 0.
    let (ab, ac) = (q[j] - q[i], q[k] - q[i]);
    let v = ac.cross(q[i]).dot(normal);
    let w = q[i].cross(ab).dot(normal);
    let inside = normal_squared > 0.0 && v >= 0.0 && w >= 0.0 && v + w <= normal_squared;
    if inside {
        // Across the face, which keeps it accurate when the face is large.
        let near = normal * (normal.dot(q[i]) / normal_squared);
        return (near, Part { corners, len: 3 });
    }
    [(i, j), (j, k), (k, i)][usize::from(skip_first)..]
        .iter()
        .map(|&(a, b)| nearest_on_edge(q, a, b))
        .min_by(|a, b| a.0.length_squared().total_cmp(&b.0.length_squared()))
        .expect("a triangle has edges")
}

/// The point nearest to the origin on the edge from `q[i]` to `q[j]`, the simplex's points
/// seen from `x`, and that edge's points, or the one corner if the point is there.
fn nearest_on_edge(q: &[DVec3; 4], i: usize, j: usize) -> (DVec3, Part) {
    let (a, b) = (q[i], q[j]);
    let edge = b - a;
    let corner = |i| Part {
        corners: [i; 3],
        len: 1,
    };
    if edge.dot(-a) <= 0.0 {
        (a, corner(i))
    } else if edge.dot(-b) >= 0.0 {
        (b, corner(j))
    } else {
        // Across the edge, which keeps it accurate when the edge is long.
        let near = edge.cross(a.cross(edge)) / edge.length_squared();
        (near, Part { corners: [i, j, j], len: 2 })
    }
}

/// Whether the tetrahedron `q` holds the origin, touching counts: the origin is on the same
/// side of each face as the corner opposite it, or on the face.
///
/// Each corner has to stand more than `tolerance` off the face opposite it. A flatter
/// tetrahedron is one that rounding can turn inside out, and a point inside it is within
/// `tolerance` of a face anyway, so its faces decide.
fn contains_origin(q: &[DVec3; 4], tolerance: f64) -> bool {
    FACES.iter().all(|&[i, j, k, l]| {
        let normal = face_normal(q[i], q[j], q[k]);
        let corner = normal.dot(q[l] - q[i]);
        let origin = normal.dot(-q[i]);
        corner.abs() > tolerance * normal.length()
            && (origin == 0.0 || (origin > 0.0) == (corner > 0.0))
    })
}

/// The normal of the triangle `a`, `b`, `c`, in `f64`, as GJK's support points pile up near the
/// touch, and on a capsule's side come from both of its ends, so the simplex has slivers, of two
/// points 0.02 apart and one 2 away: by `f32`, across its two long edges, nearly parallel, it put
/// the ray's point 1.5e-4 inside a face that it was 2.3e-4 outside of.
fn face_normal(a: DVec3, b: DVec3, c: DVec3) -> DVec3 {
    (b - a).cross(c - a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Quat;
    use crate::prelude::*;

    fn near_span(got: Option<(f32, f32)>, want: (f32, f32)) -> bool {
        got.is_some_and(|(a, b)| (a - want.0).abs() < 1e-3 && (b - want.1).abs() < 1e-3)
    }

    /// The cast of two shapes that aren't rounded.
    fn shape_cast<F1, F2>(a: F1, b: F2, vel: Vec3) -> Option<(f32, f32)>
    where
        F1: Fn(Vec3) -> Vec3,
        F2: Fn(Vec3) -> Vec3,
    {
        rounded_shape_cast(a, b, Radii { a: 0.0, b: 0.0, curved: true }, vel)
    }

    fn ball(center: Vec3, radius: f32) -> impl Fn(Vec3) -> Vec3 {
        move |dir: Vec3| center + dir.normalize_or_zero() * radius
    }

    fn cube(center: Vec3, half: f32) -> impl Fn(Vec3) -> Vec3 {
        move |dir: Vec3| {
            center
                + Vec3::new(
                    half.copysign(dir.x),
                    half.copysign(dir.y),
                    half.copysign(dir.z),
                )
        }
    }

    fn near(got: Option<(f32, f32)>, want: (f32, f32)) -> bool {
        got.is_some_and(|(a, b)| (a - want.0).abs() < 1e-4 && (b - want.1).abs() < 1e-4)
    }

    #[test]
    fn balls_meet_and_part() {
        let a = ball(Vec3::ZERO, 1.0);
        let b = ball(Vec3::new(3.0, 0.0, 0.0), 1.0);
        let got = shape_cast(a, b, Vec3::X);
        assert!(near(got, (1.0, 5.0)), "{got:?}");
    }

    #[test]
    fn balls_miss() {
        let a = ball(Vec3::ZERO, 1.0);
        let b = ball(Vec3::new(3.0, 0.0, 3.0), 1.0);
        assert_eq!(shape_cast(a, b, Vec3::X), None);
    }

    /// The entry, which was 1.5 ago, is now, and the exit still to come.
    #[test]
    fn overlap_now_started_in_the_past() {
        let a = ball(Vec3::ZERO, 1.0);
        let b = ball(Vec3::new(0.5, 0.0, 0.0), 1.0);
        let got = shape_cast(&a, &b, Vec3::X);
        assert!(near(got, (0.0, 2.5)), "{got:?}");
        assert_eq!(got.map(|(entry, _)| entry), Some(0.0));
        let toi = rounded_shape_toi(a, b, Radii { a: 0.0, b: 0.0, curved: true }, Vec3::X);
        assert_eq!(toi, Some(0.0));
    }

    fn segment(p: Vec3, q: Vec3) -> impl Fn(Vec3) -> Vec3 {
        move |dir: Vec3| if dir.dot(q - p) > 0.0 { q } else { p }
    }

    /// A ball moving along x, against a segment at 45° to its path, which its path crosses at
    /// `x`: the segment reaches back past where the ball is now, so the ray of the entry starts
    /// now, in the set's slab, and not where the line enters the slab.
    fn slanted(x: f32) -> (Option<(f32, f32)>, Option<f32>) {
        let segment = segment(Vec3::new(x - 8.0, 8.0, 0.0), Vec3::new(x + 2.0, -2.0, 0.0));
        let radii = Radii { a: 1.0, b: 0.0, curved: true };
        let span = rounded_shape_cast(|_| Vec3::ZERO, &segment, radii, Vec3::X);
        let toi = rounded_shape_toi(|_| Vec3::ZERO, &segment, radii, Vec3::X);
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
        let (a, b) = (ball(Vec3::ZERO, 1.0), ball(Vec3::new(-3.0, 0.0, 0.0), 1.0));
        assert_eq!(shape_cast(&a, &b, Vec3::X), None);
        let none = Radii { a: 0.0, b: 0.0, curved: true };
        assert_eq!(rounded_shape_toi(&a, &b, none, Vec3::X), None);
        assert_eq!(slanted(-2.0), (None, None));
        // Overlapping now, in the middle of the segment's slab.
        let (span, toi) = slanted(0.5);
        assert_eq!(toi, Some(0.0));
        assert!(near(span, (0.0, 0.5 + 2.0f32.sqrt())), "{span:?}");
    }

    #[test]
    fn far_beyond_time_one() {
        let a = cube(Vec3::ZERO, 1.0);
        let b = cube(Vec3::new(10.0, 0.0, 0.0), 1.0);
        let got = shape_cast(a, b, Vec3::X);
        assert!(near(got, (8.0, 12.0)), "{got:?}");
    }

    #[test]
    fn ball_meets_corner() {
        // The ball's center runs along the x axis and meets the cube's corner (2, 0.5, 0.5)
        // after traveling 2 - √0.5, and leaves its corner (4, 0.5, 0.5) after 4 + √0.5.
        let a = ball(Vec3::ZERO, 1.0);
        let b = cube(Vec3::new(3.0, 1.5, 1.5), 1.0);
        let got = shape_cast(a, b, Vec3::new(2.0, 0.0, 0.0));
        let s = 0.5f32.sqrt();
        assert!(near(got, ((2.0 - s) / 2.0, (4.0 + s) / 2.0)), "{got:?}");
    }

    #[test]
    fn ball_meets_edge() {
        // The cube's edge from (2, 0.5, -1) to (2, 0.5, 1) is half a unit off the path.
        let a = ball(Vec3::ZERO, 1.0);
        let b = cube(Vec3::new(3.0, 1.5, 0.0), 1.0);
        let got = shape_cast(a, b, Vec3::X);
        let s = 0.75f32.sqrt();
        assert!(near(got, (2.0 - s, 4.0 + s)), "{got:?}");
    }

    /// From far away, a ball meets a cube's rounded corner (far + 2, o, o) as it does nearby, in
    /// [`ball_meets_corner`], within a few roundings of how far it came. The ray cast measured
    /// the set from where the path starts, so its coordinates were about how far, and it stopped
    /// as soon as it was within 16 roundings of them of the rounded corner, which it nears step
    /// by step: up to 9.5 times this slack early, over the cosine of the angle it meets it at.
    #[test]
    fn ball_meets_corner_from_far_away() {
        for far in [10.0f32, 1e3, 1e4, 1e5] {
            for o in [0.25f32, 0.5, 0.625, 0.6875] {
                let b = cube(Vec3::new(far + 3.0, o + 1.0, o + 1.0), 1.0);
                let radii = Radii { a: 1.0, b: 0.0, curved: true };
                let (entry, exit) = rounded_shape_cast(|_| Vec3::ZERO, b, radii, Vec3::X).unwrap();
                let (far, o) = (f64::from(far), f64::from(o));
                let s = (1.0 - 2.0 * o * o).sqrt();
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
            let (a, b) = (ball(Vec3::ZERO, 1.0), ball(Vec3::new(far, 0.5, 0.0), 1.0));
            let (entry, exit) = shape_cast(a, b, Vec3::X).unwrap();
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
            let a = ball(Vec3::ZERO, k);
            let b = cube(Vec3::new(3.0, 1.5, 1.5) * k, k);
            let (entry, exit) = shape_cast(a, b, Vec3::new(2.0, 0.0, 0.0) * k).unwrap();
            let s = 0.5f32.sqrt();
            let want = ((2.0 - s) / 2.0, (4.0 + s) / 2.0);
            assert!(
                (entry - want.0).abs() < 1e-4 && (exit - want.1).abs() < 1e-4,
                "{k}: ({entry}, {exit}), want {want:?}"
            );
        }
    }

    #[test]
    fn at_rest() {
        let a = ball(Vec3::ZERO, 1.0);
        let b = ball(Vec3::new(1.5, 0.0, 0.0), 1.0);
        let c = ball(Vec3::new(3.0, 0.0, 0.0), 1.0);
        let for_ever = Some((0.0, f32::INFINITY));
        assert_eq!(shape_cast(&a, &b, Vec3::ZERO), for_ever);
        assert_eq!(shape_cast(&a, &c, Vec3::ZERO), None);
        let none = Radii { a: 0.0, b: 0.0, curved: true };
        assert_eq!(rounded_shape_toi(&a, b, none, Vec3::ZERO), Some(0.0));
        assert_eq!(rounded_shape_toi(&a, c, none, Vec3::ZERO), None);
    }

    // The cases below came up in the randomized tests (`tests/randomized`) at 200 times the
    // cases, each with a ray cast that got it wrong.

    /// Once the ray reaches a face of the boxes' Minkowski difference, the simplex lies flat on
    /// that face, and rounding can turn the flat tetrahedron inside out around a point outside.
    #[test]
    fn box_box_cast_on_a_face() {
        let ta = Transform3d {
            translation: Vec3::new(-0.759_668_1, -2.809_233_2, 0.105_212_21),
            rotation: Quat::from_xyzw(0.645_306_7, -0.057_835_672, -0.252_602_28, 0.718_628),
            scale: 1.104_294_5,
        };
        let tb = Transform3d {
            translation: Vec3::new(-1.808_111_8, -1.845_061_5, -2.029_615_4),
            rotation: Quat::from_xyzw(-0.844_821_93, 0.016_985_75, -0.479_130_48, -0.237_531_96),
            scale: 2.795_428_3,
        };
        let a = Box3d::new(Vec3::new(1.731_739_8, 0.532_804_37, 1.587_559));
        let b = Box3d::new(Vec3::new(0.231_591_61, 0.520_357_55, 0.760_913_5));
        let r = a
            .at(&ta)
            .toi_and_exit(&b.at(&tb), Vec3::new(-9.778_374, 0.0, 0.0));
        assert!(near_span(r, (0.111_37, 0.572_12)), "{r:?}");
    }

    /// A ball's support points, a box corner plus a radius, are far from where the ray meets a
    /// rounded edge, and rounding in them swamps the steps the ray cast has left to take: it
    /// stalls short of the shapes and misses, unless the ball is its center and a radius.
    #[test]
    fn ball_box_cast_at_a_rounded_edge() {
        let ta = Transform3d {
            translation: Vec3::new(-1.845_870_5, 1.825_297_4, 0.437_979_7),
            rotation: Quat::from_xyzw(-0.324_404_98, 0.793_659_15, -0.060_177_423, -0.511_121_4),
            scale: 1.0,
        };
        let tb = Transform3d {
            translation: Vec3::new(-1.551_081_4, 1.880_300_5, 0.315_365_8),
            rotation: Quat::from_xyzw(0.651_709_4, -0.395_632_9, 0.567_148_27, -0.311_596_16),
            scale: 1.0,
        };
        let ball = Ball::new(0.415_914_83);
        let cube = Box3d::new(Vec3::new(1.914_785_3, 1.989_441_6, 1.134_578_6));
        let vel = Vec3::new(-0.195_181_73, 0.286_369_83, -0.076_545);
        let r = ball.at(&ta).toi_and_exit(&cube.at(&tb), vel);
        assert!(near_span(r, (0.0, 6.464_48)), "{r:?}");
        let r = Box3d::new(Vec3::new(0.721_902_67, 0.442_961_36, 1.599_202_3))
            .at(&Vec3::new(2.931_282_5, 0.518_697, -0.862_559_1))
            .toi_and_exit(
                &Ball::new(0.894_420_7).at(&Vec3::new(1.098_608, 1.099_615_1, 2.884_670_3)),
                Vec3::new(-2.001_304_6, 0.453_286_05, 5.826_924_3),
            );
        assert!(near_span(r, (0.254_95, 1.071_04)), "{r:?}");
    }

    /// A ray that meets a face at a shallow angle passes close to the box well before it enters
    /// it: being close isn't having arrived, which here is 0.02 further on.
    #[test]
    fn point_box_cast_at_a_shallow_angle() {
        let cube = Box3d::new(Vec3::new(1.326_207_3, 1.880_736_4, 0.657_051_6));
        let r = Point
            .at(&Vec3::new(-1.725_609_2, -2.397_362_2, -1.670_809_1))
            .toi_and_exit(
                &cube.at(&Vec3::new(2.451_517, 0.313_199_04, -1.009_139_3)),
                Vec3::new(6.647_353, 4.299_819, 0.010_704_815),
            );
        assert!(
            r.is_some_and(|(entry, _)| (entry - 0.431_416).abs() < 1e-4),
            "{r:?}"
        );
    }

    /// The ray cast stalled short of a box that a point's path misses by 0.0029, and took it for
    /// a graze: what it reached was within its stall tolerance, 1e-3 of the box's size. It gave
    /// up on the first step that got no nearer, which rounding can make of one that does.
    /// Points against boxes have an exact cast, so this calls the ray cast itself.
    #[test]
    fn point_box_near_miss() {
        let point = Vec3::new(-1.862_306_4, -0.682_187_1, -2.044_123_6);
        let cube = Box3d::new(Vec3::new(1.544_802_1, 1.467_456_8, 0.235_662_82));
        let tr = Transform3d {
            translation: Vec3::new(-0.554_347_5, -0.480_599_4, 2.060_349_5),
            rotation: Quat::from_xyzw(-0.538_917_66, -0.264_933_65, 0.402_150_93, 0.691_124_14),
            scale: 1.0,
        };
        let vel = Vec3::new(4.149_126_5, 0.483_361_07, 10.507_398);
        let got = shape_cast(|_| point, |dir| cube.at(&tr).support(dir), vel);
        assert_eq!(got, None);
        // The exact cast gets it right, either way along the line.
        assert_eq!(Point.at(&point).toi_and_exit(&cube.at(&tr), vel), None);
        assert_eq!(Point.at(&point).toi_and_exit(&cube.at(&tr), -vel), None);
    }

    /// A sliver's plane is a rounding's: the point nearest to `x` comes from its edges, not from
    /// weights seen along its normal, which put it 2.9e-3 from there.
    #[test]
    fn sliver_takes_its_edges() {
        let corners = [
            Vec3::new(0.878_054_86, -2.051_990_7, -5.558_261),
            Vec3::new(-2.339_655_2, -2.021_919, -5.392_253_4),
            Vec3::new(-2.339_655_2, -2.021_918_5, -5.392_254),
        ];
        let on_b = [
            Vec3::new(1.494_286_8, -2.295_956_4, -1.883_911_4),
            Vec3::new(-1.722_746_8, -2.265_890_8, -1.717_938_7),
            Vec3::new(-1.722_746_8, -2.265_890_8, -1.717_938_7),
        ];
        let x = Vec3::new(-0.302_692_23, -2.040_955_8, -5.497_344);
        let mut s = Simplex::new(super::Point { at: corners[0], on_b: on_b[0] });
        for i in 1..3 {
            s.push(super::Point { at: corners[i], on_b: on_b[i] });
        }
        let edges = [(0, 1), (1, 2), (2, 0)]
            .map(|(i, j)| s.on_edge(x, i, j))
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        let (gap, witness) = s.on_triangle(x, [0, 1, 2]);
        assert!(gap <= edges.0);
        assert!(witness.distance(edges.1) < 1e-5, "{witness} against {}", edges.1);
    }

    #[test]
    fn tetrahedron_holds_its_inside() {
        let q = [DVec3::X, DVec3::Y, DVec3::Z, DVec3::ZERO].map(|p| p - DVec3::splat(0.1));
        assert!(contains_origin(&q, 0.0));
        let mirrored = [q[1], q[0], q[2], q[3]];
        assert!(contains_origin(&mirrored, 0.0));
        let outside = q.map(|p| p - DVec3::splat(0.5));
        assert!(!contains_origin(&outside, 0.0));
    }
}
