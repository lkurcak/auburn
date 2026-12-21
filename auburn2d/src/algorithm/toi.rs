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
//! the last separating line to lie on: GJK's normal there, from a point just outside where the
//! ray reached the set, is good only to the square root of a rounding over the radius of
//! curvature, and EPA's way out of shapes that overlap only to that of its tolerance. So the
//! normal is brought to where the support points hold the ray's point, and the way out to where
//! the normal where `a` leaves is the way out, each by Newton's method, and the point where the
//! shapes touch is taken from the set's side that holds the cores' point, or from a shape whose
//! side along the normal is one point.
//! A few support points do all of that where the set is a side or a point of a curve there, by
//! [`Simplex::quick`], and the steps for where a curve meets a side come only after it.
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
/// The most Newton steps [`out_along`] takes toward a curved set's way out.
const OUT_STEPS: usize = 6;
/// How far, in radians, [`out_along`] tilts the way out, at least, to measure how the turn of
/// the normal where `a` leaves changes.
const OUT_PROBE: f32 = 3e-3;
/// The most times [`out_along`] halves a step along which the set reaches no less far.
const OUT_HALVINGS: usize = 8;
/// How far, in radians, [`Simplex::refresh`] first tilts the normal toward a point it finds
/// again, and the furthest it does.
const TILT: f32 = 1e-4;
const MAX_TILT: f32 = 4e-4;
/// How far, in radians, the normal where `a` leaves can turn from the way out along which it
/// does, for [`out_along`] to stop: a tenth of the slack the randomized suites hold a contact
/// to, of the shapes' size, as 3D's notes say. At a few roundings of a unit vector, as it was,
/// two of a game's own balls took 43 tries of a way out in 3D, where they take 11.
const OUT_TOLERANCE: f32 = 1e-4;
/// How far apart, as a fraction of it, [`out_along`] takes two ways out to reach as far: a few
/// roundings of the reach.
const REACH_ROUNDING: f32 = 4.0 * f32::EPSILON;
/// The most times [`out_along`] takes the way out to one along which the set reaches less far:
/// the other way round, or down the reach by [`Simplex::lower`].
const LOWER_STEPS: usize = 8;
/// How far [`Simplex::lower`] first tilts the way out, as the tangent of half the tilt, to look
/// for where the reach stops falling, and the most times it then looks four times as far, as
/// in 3D.
const LOWER_PROBE: f32 = 1e-2;
const LOWER_WIDENINGS: usize = 6;
/// How narrow [`Simplex::lower`] leaves the tilts between which the reach stops falling, a tenth
/// of [`TILT`], so that where it stops at a side's normal, the side along the way out is that
/// side, and the most times it narrows them.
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
/// take it as jumping back across a side, at least: past its near end by up to a quarter of
/// [`PROBE`], and to its far end and past by up to as much, the jump is told from the curve's
/// own move.
const JUMP: f32 = 4.0;
/// How many times [`Simplex::align`] halves the tilts that bracket a side's normal: from a
/// quarter of [`PROBE`] to within 2e-5 rad of it, well within [`TILT`], so that the side is
/// the face along it.
const SIDE_STEPS: usize = 6;

/// How far shapes `a` and `b` are rounded: each is a core, which its support function
/// describes, and the points within its radius of that. A ball is a point rounded by its
/// radius.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Radii {
    pub a: f32,
    pub b: f32,
    /// Whether either core can be curved, as a game's own shape can be, rather than a polygon,
    /// which [`Reached::hit`] and [`out_along`] then find the normal of by GJK's distance: only
    /// where the pair's types say that it can be, by [`Cores::CAN_CURVE`].
    pub curved: bool,
    /// How far rounding can put a support point of either core from where it should be,
    /// beyond a rounding of the cast's own coordinates: a support function that works in world
    /// space, far from the origin, rounds its points there.
    pub rounding: f32,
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
/// each copy compiled whole, the steps were a fifth of 2D's and a quarter of 3D's.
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
pub(crate) fn exit_along<C, F1, F2>(
    support_a: F1,
    support_b: F2,
    radii: Radii,
    dir: Vec2,
) -> Option<RayHit>
where
    C: Cores,
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    let sweep = Sweep::new(support_a, support_b, radii, dir);
    // Rounding can make the ray cast miss a graze, which enters and exits at once, and where
    // the shapes overlap now, that is now.
    sweep.exit::<C>().or_else(|| sweep.entry::<C>())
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
/// The shortest way out is the one along which the set reaches least, where the set's normal
/// where `a` leaves is the way out: the set's side along it then holds the point straight out
/// from the origin, as its side along a ray's normal holds the ray's point. So the way out is
/// found as that normal is, from `dir`, with the origin for the ray's point.
///
/// First by [`Simplex::quick`], a few support points, where the set there is a side or a point
/// of a curve: kept where the set reaches no further along it than along `dir`, with the point
/// by its side. Each try of a way out below is a ray cast and the contact where it ends, and a
/// game's own ball took 3 to 11 of them for each `cast` of shapes that overlap.
///
/// Where that keeps none, the way out goes down how far the set reaches, by
/// [`Simplex::lower`], and `quick` is asked again from there, up to [`LOWER_STEPS`] times, and
/// before either, where the set reaches less far the other way, which the sweep along `dir` has
/// for nothing, the way out is that one, as in 3D, whose suite needs them: deep in a set that
/// is nearly a ball about the origin, every way out is nearly as short, and what follows goes
/// by how the normal where `a` leaves turns with the way out, which near the set's middle is
/// within that normal's rounding. 2D's suite passes without them, at 1000 times the cases of
/// its `deep` tests too, and has them so that the two crates take one method.
///
/// Where `quick` keeps none from there either, by [`Simplex::align`], kept only where the set's
/// normal where `a` leaves along it, by a ray cast, turns from it by [`OUT_TOLERANCE`] at most:
/// `align` is for a normal that is nearly right, and EPA's can be far enough off for Newton's
/// step to go past the normals of a corner, as in 3D.
///
/// Otherwise the way out is moved from there, up to [`OUT_STEPS`] times, by Newton's method on
/// how far the normal where `a` leaves turns from it, until it turns by [`OUT_TOLERANCE`] at
/// most, and kept only where the set reaches less far along it, or as far within a rounding
/// and the normal turns less. Each of those tries takes the normal where `a` leaves by the
/// steps at a curve alone, as [`Reached::touch`] says. The normal is the way out, and the point
/// where `a` leaves along it.
///
/// `support_a` and `support_b` are as for [`rounded_shape_cast`].
pub(crate) fn out_along<C, F1, F2>(
    support_a: F1,
    support_b: F2,
    radii: Radii,
    dir: Vec2,
) -> Option<RayHit>
where
    C: Cores,
    F1: Fn(Vec2) -> Vec2 + Copy,
    F2: Fn(Vec2) -> Vec2 + Copy,
{
    let out = |dir| exit_along::<C, _, _>(support_a, support_b, radii, dir);
    if !(C::CAN_CURVE && radii.curved) {
        return Some(RayHit { normal: dir, ..out(dir)? });
    }
    let reach = |dir: Vec2| Point::of(support_a, support_b, dir).at.dot(dir) + radii.sum();
    let turned = |dir: Vec2, hit: RayHit| (hit.normal - dir).length_squared();
    let (mut dir, mut lowered) = (dir, 0);
    let sweep = loop {
        // The sweep's support function, which measures the set from `start`: one type with the
        // ray casts', so that a build has no second copy of the steps for the way out.
        let sweep = Sweep::new(support_a, support_b, radii, dir);
        let next = {
            let (support, origin, radius) = (sweep.supports(), -sweep.start, radii.sum());
            let (extent, first_reach) = (sweep.hi - sweep.lo, sweep.middle + sweep.hi);
            let rounding = REACH_ROUNDING * first_reach.abs() + radii.rounding;
            if lowered < LOWER_STEPS && -(sweep.middle + sweep.lo) < first_reach - rounding {
                // The other way: the sweep has how far the set reaches along both.
                Some(-dir)
            } else {
                if let Some((normal, face)) =
                    Simplex::quick(&support, dir, origin, radius, extent, radii.rounding)
                {
                    let reach = face.reach(origin, normal);
                    if reach + radius <= first_reach + rounding {
                        return Some(RayHit {
                            t: reach + radius,
                            normal,
                            point: face.witness(origin + normal * reach) + normal * radii.b,
                        });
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
    let rounding = REACH_ROUNDING * first_reach.abs() + radii.rounding;
    // GJK's nearest point from just outside the set along `dir`, as [`Reached::hit`] takes it:
    // on a side, its normal is the side's.
    let mut simplex = Simplex::new(sweep.front);
    let x = origin + dir * first_reach;
    let size = simplex.size(x).max(extent);
    let from = if radius > 0.0 { x } else { x + dir * (STEP_OUT * size) };
    let near = simplex.settle(&support, from);
    let next = simplex.align(&support, unit(-near).unwrap_or(dir), origin, radius);
    if reach(next) <= first_reach + rounding
        && let Some(hit) = out(next)
        && turned(next, hit) <= OUT_TOLERANCE * OUT_TOLERANCE
    {
        return Some(RayHit { normal: next, ..hit });
    }
    let hit = sweep.exit::<C>().or_else(|| sweep.entry::<C>())?;
    // The best way out yet, how far the set reaches along it, and how far its normal where `a`
    // leaves turned from it: the shortest way out is the one along which the set reaches least,
    // as far as that is told apart from a rounding, and past that, the one whose normal turned
    // least, as that turn is then the rounding of the normal. The reach is the support's, exact
    // to a rounding, where `a`'s exit is good only to the ray cast's tolerance, and past the
    // normals of a curve's end, `a` still leaves on the curve, and only the reach grows, as 3D's
    // notes say.
    let mut best = (reach(dir), turned(dir, hit), dir, hit);
    let better = |reach: f32, turned: f32, best: &(f32, f32, Vec2, RayHit)| {
        let rounding = REACH_ROUNDING * best.0.abs() + radii.rounding;
        reach < best.0 - rounding || (reach <= best.0 + rounding && turned < best.1)
    };
    for _ in 0..OUT_STEPS {
        let (_, turned_by, dir, hit) = best;
        if turned_by <= OUT_TOLERANCE * OUT_TOLERANCE {
            break;
        }
        // Newton's method on the turn, across the way out: it changes by the depth over the
        // radius of curvature, so a step by the turn alone takes as many as the radius over
        // the depth.
        let turn = hit.normal - dir;
        let across = dir.perp();
        let h = turn.length().max(OUT_PROBE);
        let slope = unit(dir + across * h)
            .and_then(|next| Some((out(next)?.normal - next - turn).dot(across) / h));
        // Toward the way out, the turn shrinks, so its slope is negative: otherwise Newton's
        // step goes nowhere, and the turn itself is the step.
        let newton = slope
            .filter(|&slope| slope < -f32::EPSILON)
            .map(|slope| across * (-turn.dot(across) / slope));
        // Newton's step, and then the turn itself, each halved up to [`OUT_HALVINGS`] times
        // while the set reaches no less far along it, as from a capsule's end onto its side.
        let mut moved = false;
        'steps: for step in newton.into_iter().chain([turn]) {
            let mut k = 1.0;
            for _ in 0..OUT_HALVINGS {
                if let Some(next) = unit(dir + step * k)
                    && let Some(hit) = out(next)
                {
                    let (reached, turned_by) = (reach(next), turned(next, hit));
                    if better(reached, turned_by, &best) {
                        best = (reached, turned_by, next, hit);
                        moved = true;
                        break 'steps;
                    }
                }
                k *= 0.5;
            }
        }
        if !moved {
            break;
        }
    }
    let (_, _, dir, hit) = best;
    Some(RayHit { normal: dir, ..hit })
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
    pub(crate) fn entry<C: Cores>(&self) -> Option<RayHit> {
        let hit = self.reach_entry()?.hit::<C>(self.supports(), self.radii, self.dir);
        Some(self.along(hit))
    }

    /// Where [`entry`](Self::entry)'s ray reached the set, with how the shapes touch there left
    /// to [`touch`](Self::touch): where they overlap now, a cast takes the way out instead.
    pub(crate) fn enter(&self) -> Option<Entry> {
        let reached = self.reach_entry()?;
        Some(Entry {
            distance: self.middle + reached.t,
            reached,
        })
    }

    /// How the shapes touch where the sweep's ray of entry reached the set, by
    /// [`Reached::touch`].
    pub(crate) fn touch<C: Cores>(&self, entry: Entry) -> RayHit {
        let hit = entry.reached.touch::<C>(self.supports(), self.radii, self.dir);
        self.along(hit)
    }

    /// [`entry`](Self::entry)'s distance alone, with no contact.
    pub(crate) fn entry_distance(&self) -> Option<f32> {
        Some(self.middle + self.reach_entry()?.t)
    }

    /// Where `a` stops overlapping `b`, over all of time: `None` if never, or if rounding makes
    /// the ray cast miss a graze.
    pub(crate) fn exit<C: Cores>(&self) -> Option<RayHit> {
        let hit = self.reach_exit()?.hit::<C>(self.supports(), self.radii, -self.dir);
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
        let extent = self.hi - self.lo;
        first_along(self.supports(), self.back, self.radii, self.dir, from, self.hi, extent)
    }

    /// Where the ray of [`exit`](Self::exit), along `-dir`, reaches the set, from `start`.
    fn reach_exit(&self) -> Option<Reached> {
        let (dir, extent) = (-self.dir, self.hi - self.lo);
        first_along(self.supports(), self.front, self.radii, dir, -self.hi, -self.lo, extent)
    }

    /// The set's support function, from `start`, for every ray cast of the sweep, by its entry
    /// and its exit: one closure, of one type, so that a build has one copy of the ray cast and
    /// of the steps after it for each pair. A closure of each caller's own, as they were, had a
    /// copy of [`first_along`] and of [`Reached::hit`], and of what they call, for each: an eighth
    /// of the randomized suites' builds, by their lines of LLVM IR.
    fn supports(&self) -> impl Fn(Vec2) -> Point {
        move |dir| Point::of(&self.support_a, &self.support_b, dir).from(self.start)
    }

    /// `hit`, which is from `start`, from where `a` is now.
    fn along(&self, hit: RayHit) -> RayHit {
        RayHit {
            t: self.middle + hit.t,
            ..hit
        }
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

    /// [`hit`](Self::hit), for a cast's hit from outside: a curved set's normal and point come
    /// first by [`Simplex::quick`], from the last separating line's normal, where the set there
    /// is a side or a point of a curve, as the set of a game's own ball or box is nearly
    /// everywhere, and `hit`'s steps are for where it finds none, as where a curve meets a side.
    ///
    /// Not for the tries of a way out, in [`out_along`], which keep `hit`'s steps alone, so
    /// that where `quick` and `align` find no way out, Newton's method on the turn finds the one
    /// it found without them, to the bit: near the middle of a set that is nearly a ball,
    /// whether it finds a slope goes by rounding, as in 3D, where the way out goes down the
    /// reach before that method starts now.
    fn touch<C: Cores>(
        self,
        support: impl Fn(Vec2) -> Point,
        radii: Radii,
        dir: Vec2,
    ) -> RayHit {
        if C::CAN_CURVE && radii.curved {
            let normal = unit(self.normal).unwrap_or(-dir);
            let (radius, size) = (radii.sum(), self.size());
            let quick = Simplex::quick(&support, normal, self.x, radius, size, radii.rounding);
            if let Some((normal, face)) = quick {
                let core = self.x - normal * radius;
                return RayHit {
                    t: self.t,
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
    /// is close enough to the set, which it can be with that point far along a side from where it
    /// should be, so the simplex settles on it first. A set with no radius is no distance from the
    /// ray's point, so a polygon keeps the last separating line's normal, its side's, while a
    /// curved set has no side for the line to lie on, and settles from [`STEP_OUT`] of its size out
    /// along it: from there, the nearest point is near where the ray reached the set, and the
    /// normal square on to any side it reached. The normal of a curved set is then brought to where
    /// it holds the ray's point, by [`Simplex::align`], as one found by distances is good only to
    /// the square root of their rounding over the radius of curvature, while the support points
    /// move by the radius times the normal's error, so that Newton's method on them is good to a
    /// rounding over the radius. The point where the shapes touch is the cores' one below the
    /// ray's, by the set's side along the normal, the support points along it tilted either way,
    /// where it holds the ray's point, by [`Simplex::face`]: GJK's points can all come from one end
    /// of the side, as a box's corner where a ball touches its side beside it. Otherwise, by a
    /// shape whose face along the normal is one point, by [`Simplex::by_shapes`], and otherwise by
    /// GJK's points found again along the normal, by [`Simplex::refresh`].
    fn hit<C: Cores>(
        mut self,
        support: impl Fn(Vec2) -> Point,
        radii: Radii,
        dir: Vec2,
    ) -> RayHit {
        debug_assert!(C::CAN_CURVE || !radii.curved, "a core that can't be curved is");
        let normal = if radii.sum() > 0.0 {
            -self.simplex.settle(&support, self.x)
        } else if C::CAN_CURVE && radii.curved {
            let normal = unit(self.normal).unwrap_or(-dir);
            let out = self.x + normal * (STEP_OUT * self.size());
            let near = self.simplex.settle(&support, out);
            if near == Vec2::ZERO { normal } else { -near }
        } else {
            self.normal
        };
        let normal = unit(normal).unwrap_or(-dir);
        if C::CAN_CURVE && radii.curved {
            let slack = self.simplex.rounding(self.x, radii.sum()) + radii.rounding;
            let normal = self.simplex.align(&support, normal, self.x, radii.sum());
            let size = self.size();
            // The cores' point below the ray's, which the simplex has to hold.
            let core = self.x - normal * radii.sum();
            let on_face = self.simplex.face(&support, normal, core, slack);
            if !on_face
                && !self.simplex.by_shapes(&support, normal, core, slack)
            {
                self.simplex.refresh(&support, normal, core, size);
            }
            return RayHit {
                t: self.t,
                normal,
                point: self.simplex.witness(core) + normal * radii.b,
            };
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
    /// Finds every point again, along `normal` tilted away from their middle, by [`fresh`](Self::fresh),
    /// so that the simplex is of the set's face along `normal`, if it then holds `x` as well as
    /// it did, within a rounding and the tilt times `size`, the set's: by [`TILT`] first, and
    /// four times as far each time it doesn't, up to [`MAX_TILT`].
    ///
    /// On a curve, GJK keeps points it found along other normals, each off the side by the
    /// radius times how far its normal was off, while below the side's line only by that times
    /// the angle, within a rounding, and where the shapes touch along a side is a combination of
    /// them. Tilted away from the others, a point comes back at its own end of the side, so long
    /// as the tilt is more than the normal is off, and further, the points from a curve are the
    /// radius times the tilt apart, and where the shapes touch off by as much, as in 3D.
    fn refresh(&mut self, support: impl Fn(Vec2) -> Point, normal: Vec2, x: Vec2, size: f32) {
        let before = self.gap_and_witness(x).0;
        let rounding = self.rounding(x, 0.0);
        let mut tilt = TILT;
        while tilt <= MAX_TILT {
            let fresh = self.fresh(&support, normal, tilt);
            // Distances, not their squares, which a radius makes the radius times them.
            let slack = rounding + tilt * size;
            if fresh.gap_and_witness(x).0 <= (before.sqrt() + slack).powi(2) {
                *self = fresh;
                return;
            }
            tilt *= 4.0;
        }
    }

    /// Takes the set's face along `normal`, its support points along it tilted by [`TILT`]
    /// either way, if it holds `x` as well as the simplex did, within `slack`, and says whether
    /// it did: GJK's points can all come from one end of a side, as a box's corner where a ball
    /// touches its side beside it, which then hold `x` only by the curve's points.
    fn face(&mut self, support: impl Fn(Vec2) -> Point, normal: Vec2, x: Vec2, slack: f32) -> bool {
        let across = normal.perp() * TILT;
        let mut face = Simplex::new(support(normal - across));
        face.push(support(normal + across));
        let kept = face.gap_and_witness(x).0 <= (self.gap_and_witness(x).0.sqrt() + slack).powi(2);
        if kept {
            *self = face;
        }
        kept
    }

    /// Takes either shape's point along `normal` for every point of the simplex, keeping the
    /// other's, if the simplex then holds `x` as well as it did, within `slack`, and says
    /// whether it did: right where that shape's face along the normal is one point, as a
    /// curved shape's or a corner's is, and the other's points, which GJK found, span its side.
    /// So a shape's own point is taken only where its face along the normal is one point, by the
    /// support point tilted either way, as in 3D.
    fn by_shapes(
        &mut self,
        support: impl Fn(Vec2) -> Point,
        normal: Vec2,
        x: Vec2,
        slack: f32,
    ) -> bool {
        let p = support(normal);
        // `a`'s point is `on_b - at`, and `b`'s `on_b`.
        let parts = |q: Point| [q.on_b - q.at, q.on_b];
        let center = parts(p);
        let mut one = [true; 2];
        for way in [normal.perp(), -normal.perp()] {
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
            by_a.points[i] = self.on_b[i] - p.on_b + p.at;
            by_b.points[i] = self.points[i] + p.on_b - self.on_b[i];
            by_b.on_b[i] = p.on_b;
        }
        let gap = |one: bool, by: &Simplex| one.then(|| by.gap_and_witness(x).0);
        let (gap_a, gap_b) = (gap(one[0], &by_a), gap(one[1], &by_b));
        let (gap, by) = match (gap_a, gap_b) {
            (Some(gap_a), Some(gap_b)) if gap_b < gap_a => (gap_b, by_b),
            (Some(gap_a), _) => (gap_a, by_a),
            (None, Some(gap_b)) => (gap_b, by_b),
            (None, None) => return false,
        };
        let kept = gap <= (before.sqrt() + slack).powi(2);
        if kept {
            *self = by;
        }
        kept
    }

    /// The simplex's points found again along `normal`, each tilted by `tilt` away from their
    /// middle, across the normal: tilted away from the ray's point, two points on one side of it
    /// both came back at one end of the side, as in 3D.
    fn fresh(&self, support: impl Fn(Vec2) -> Point, normal: Vec2, tilt: f32) -> Self {
        let mut fresh = *self;
        let middle = self.points[..self.len].iter().copied().sum::<Vec2>() / self.len as f32;
        for i in 0..self.len {
            let side = self.points[i] - middle;
            let side = side - normal * side.dot(normal);
            let p = support(unit(side).map_or(normal, |side| normal + side * tilt));
            fresh.points[i] = p.at;
            fresh.on_b[i] = p.on_b;
        }
        fresh
    }

    /// How far, across `normal`, the face of the set along it misses the cores' point below `x`,
    /// `radius` back along `normal`, toward `normal.perp()`, and how far it is out along `normal`
    /// from there: the face as the simplex's points, found again along `normal`, have it.
    /// Measured from `x`, a normal tilted along a side missed by `radius` times the tilt, as in
    /// 3D.
    fn miss(
        &self,
        support: impl Fn(Vec2) -> Point,
        normal: Vec2,
        x: Vec2,
        radius: f32,
    ) -> (f32, f32) {
        let mut fresh = self.fresh(&support, normal, TILT);
        let core = x - normal * radius;
        let near = fresh.nearest(core, false);
        (near.dot(normal.perp()), near.dot(normal))
    }

    /// The set's normal at `x`, on the set rounded by `radius`, from `normal`, with the points of
    /// its face along it, which hold the cores' point below `x`: where the set there is a side
    /// or a point of a curve, which a few support points tell, and `None` where it is neither as
    /// far as those tell, as where a curve meets a side, which is [`align`](Self::align)'s.
    /// `size` is the set's, and `rounding` its support functions'.
    ///
    /// The side along `normal`, from its support point to the one along it tilted by [`TILT`]
    /// toward the cores' point, holds that point already on a polygon's side, and `normal` is
    /// the set's. Otherwise the support point is a curve's, and Newton's method brings it to the
    /// cores' point, by how it moves as the normal tilts by [`PROBE`] toward that point,
    /// measured once. The normal is kept once its support point is within a rounding and
    /// [`RELATIVE_TOLERANCE`] of `size` of the cores' point, and it has [`QUICK_TOLERANCE`] left
    /// to turn at most, by how far the miss came for the last step, as in 3D.
    fn quick(
        support: impl Fn(Vec2) -> Point,
        normal: Vec2,
        x: Vec2,
        radius: f32,
        size: f32,
        rounding: f32,
    ) -> Option<(Vec2, Self)> {
        // How far the support point `p` along `normal` misses the cores' point across the
        // normal, toward `normal.perp()`, and how far out along it it is from there.
        let miss_of = |p: Point, normal: Vec2| {
            let from = p.at - (x - normal * radius);
            (from.dot(normal.perp()), from.dot(normal))
        };
        let top = support(normal);
        let (mut miss, out) = miss_of(top, normal);
        let mut face = Self::new(top);
        let held = face.rounding(x - normal * radius, 0.0);
        if miss.abs() <= held {
            return Some((normal, face));
        }
        // Across the normal, toward the cores' point: a side that holds it ends past it.
        let toward = normal.perp() * -miss.signum();
        let end = support(normal + toward * TILT);
        if miss_of(end, normal).0 * miss.signum() <= held {
            face.push(end);
            return Some((normal, face));
        }
        // The miss changes by how the support point moves, less how far the cores' point is
        // below it, as in `align`.
        let moved = (support(normal + toward * PROBE).at - top.at).dot(toward) / PROBE;
        let rate = moved + radius - out;
        let shrinks = rate > 0.0;
        if !shrinks {
            return None;
        }
        let mut normal = normal;
        for _ in 0..QUICK_STEPS {
            let by = -miss / rate;
            let near = by.abs() <= QUICK_REACH;
            if !near {
                return None;
            }
            let next = unit(normal + normal.perp() * by)?;
            let p = support(next);
            let (next_miss, _) = miss_of(p, next);
            let (before, length) = (miss.abs(), next_miss.abs());
            let nearer = length < before;
            if !nearer {
                return None;
            }
            let left = by.abs() * length / (before - length);
            (normal, miss) = (next, next_miss);
            let face = Self::new(p);
            let slack = face.rounding(x, radius) + rounding + RELATIVE_TOLERANCE * size;
            if length <= slack && left <= QUICK_TOLERANCE {
                return Some((normal, face));
            }
        }
        None
    }

    /// A way out along which the set reaches less far from `origin` than along `normal`, by more
    /// than `rounding`, if there is one down the way across `normal` in which the reach falls:
    /// where it stops falling along that way. `None` where the set's side along `normal` holds
    /// the point straight out from `origin`, as [`quick`](Self::quick) takes it, with `radius`
    /// for the rounding alone.
    ///
    /// As in 3D: the reach falls, as the way out tilts, by how far across it the support point is
    /// from the point straight out from `origin`, for each radian, and stops falling where the
    /// support point is no longer behind the way out, first looked for [`LOWER_PROBE`] along,
    /// then four times as far while the reach still falls, and then between the last two of
    /// those by a secant on how far behind it is, with the end that it keeps twice counted for
    /// half as much, so that both ends close in where the support point jumps, across a side.
    /// It needs no ray cast, and no slope of the normal where `a` leaves, which near the middle
    /// of a set that is nearly a ball is within that normal's rounding.
    fn lower(
        support: impl Fn(Vec2) -> Point,
        normal: Vec2,
        origin: Vec2,
        radius: f32,
        rounding: f32,
    ) -> Option<Vec2> {
        let top = support(normal);
        let from = top.at - origin;
        let (reach, miss) = (from.dot(normal), from.dot(normal.perp()));
        let held = Self::new(top).rounding(origin - normal * radius, 0.0);
        if miss.abs() <= held {
            return None;
        }
        // Across the normal, toward the point straight out: a side that holds it ends past it.
        let way = normal.perp() * -miss.signum();
        let end = support(normal + way * TILT).at - origin;
        if end.dot(normal.perp()) * miss.signum() <= held {
            return None;
        }
        // The way out tilted from `normal` along `way`, by twice the angle whose tangent is `t`:
        // how far the set reaches along it, how far ahead of it the support point is, which is
        // how the reach changes with `t` but for a positive factor, and the way out.
        let at = |t: f32| {
            let dir = unit(normal * (1.0 - t * t) + way * (2.0 * t))?;
            let p = support(dir).at - origin;
            Some((p.dot(dir), p.dot(way * (1.0 - t * t) - normal * (2.0 * t)), dir))
        };
        // The tilts between which the reach stops falling: behind the way out at `lo`, and no
        // longer at `hi`, once one is found, with the reach and the way out there.
        let (mut lo, mut behind) = (0.0, -miss.abs());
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
    /// support points are, from `normal`.
    fn align(
        &self,
        support: impl Fn(Vec2) -> Point,
        normal: Vec2,
        x: Vec2,
        radius: f32,
    ) -> Vec2 {
        let mut normal = normal;
        let (mut miss, mut out) = self.miss(&support, normal, x, radius);
        for _ in 0..ALIGN_STEPS {
            let length = miss.abs();
            if length.is_nan() || length <= 0.0 {
                break;
            }
            let m = normal.perp() * miss.signum();
            let probe = |tilt: f32| support(normal + m * tilt).at;
            let center = probe(0.0);
            let moved = |p: Vec2| (p - center).dot(m);
            let [ahead, back, near_ahead, near_back] =
                [PROBE, -PROBE, 0.25 * PROBE, -0.25 * PROBE].map(|tilt| moved(probe(tilt)));
            let (back, near_back) = (-back, -near_back);
            // On a curve, the support point moves about as far either way, and four times as
            // far for four times the tilt. Where it jumps ahead, and `x` is behind where it was,
            // as the miss points from `x` to the face, the side goes on away from `x`, which is
            // on the curve behind its end, as a capsule's beside its side, as far as the probe
            // found it curved: a side's ends tie along its normal, and with the one behind `x`,
            // the normal turned 0.6 rad off a capsule's side.
            let even = |far: f32, near: f32| near > 0.0 && 2.0 * near <= far && far <= 8.0 * near;
            // How fast the miss changes on a curve whose core's support point moves at
            // `core_rate`: less the depth, as `x` is that far below the face.
            let rate = |core_rate: f32| Some(core_rate + radius - out).filter(|&rate| rate > 0.0);
            // The normal tilted toward `x` by `tilt`, if the miss is smaller there.
            let tilted = |tilt: Option<f32>| {
                let next = unit(normal - m * tilt.filter(|&tilt| tilt > 0.0)?)?;
                let (next_miss, next_out) = self.miss(&support, next, x, radius);
                (next_miss.abs() < length).then_some((next, next_miss, next_out))
            };
            let curve = if even(ahead, near_ahead)
                && even(back, near_back)
                && ahead.min(back) >= SYMMETRY * ahead.max(back)
            {
                Some(rate((ahead + back) / (2.0 * PROBE)).map(|rate| length / rate))
            } else if even(back, near_back) && ahead > back && (x - center).dot(m) <= 0.0 {
                Some(rate(back / PROBE).map(|rate| (length / rate).min(PROBE)))
            } else {
                None
            };
            if let Some(tilt) = curve {
                let Some(next) = tilted(tilt) else {
                    break;
                };
                (normal, miss, out) = next;
                continue;
            }
            // Curved either way as far as the near probes, where only the far one back jumps,
            // across a side, as far as they found it curved: a `Round` from 1e4 across touched
            // a `Pill` 25 from its end, 4.8e-4 rad round it.
            let near_curve = even(ahead, near_ahead)
                && near_ahead.min(near_back) >= SYMMETRY * near_ahead.max(near_back);
            let near_rate = rate((near_ahead + near_back) / (0.5 * PROBE));
            if near_curve
                && let Some(next) = tilted(near_rate.map(|rate| (length / rate).min(0.25 * PROBE)))
            {
                (normal, miss, out) = next;
                continue;
            }
            // Where it jumps back, toward `x`, across a side to the curve past the side's far
            // end, which moves on from there as fast as from `near_back` to `back`, Newton's step
            // on that curve, from where the near probe landed, takes `x` onto it if `x` is past
            // the side's end: from far away, a `Round`'s normal was left on a polygon's side,
            // 5e-3 rad from where it touched the corner beyond, and its point 3.3e-2 from there.
            let jumps_back = even(ahead, near_ahead)
                && !even(back, near_back)
                && near_back >= JUMP * near_ahead
                && near_back < back;
            let landing = near_back + (radius - out) * 0.25 * PROBE;
            let far = rate((back - near_back) / (0.75 * PROBE));
            let far_tilt =
                far.map(|far| (0.25 * PROBE + ((center - x).dot(m) - landing) / far).min(PROBE));
            if jumps_back && let Some(next) = tilted(far_tilt) {
                (normal, miss, out) = next;
                continue;
            }
            let halfway = 0.5 * (near_ahead + near_back);
            let jumped = |tilt: f32| -moved(probe(-tilt)) > halfway;
            // Where it jumps back, but not yet at Newton's step on the curve ahead, `x` is on that
            // curve, short of the side: a `Pill`'s end touched a `Round` 2.2e-3 rad round from its
            // side, which the probe back reached, and the point was left 2.3e-3 off.
            let short = rate(ahead / PROBE)
                .map(|rate| (length / rate).min(0.25 * PROBE))
                .filter(|&tilt| !jumped(tilt));
            if jumps_back && let Some(next) = tilted(short) {
                (normal, miss, out) = next;
                continue;
            }
            if jumps_back {
                // Otherwise `x` is on the side, and the normal is the side's, where the support
                // point jumps, bisected between the tilts that leave it at the side's near end
                // and take it to the far one: from far away, rounding left GJK's normal 1e-3 rad
                // off a `Pill`'s side, which tilted by `TILT` didn't find, and its point at the
                // side's end, 3e-2 from where they touched. Where no tilt back keeps it, the
                // normal is the side's already, within the last bracket, as in 3D.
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
                    && let Some((side, _, _)) = tilted(Some(0.5 * (kept + jumps)))
                {
                    normal = side;
                }
            }
            break;
        }
        normal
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

    /// How far out along `normal` the simplex's points are from `origin`, at most.
    fn reach(&self, origin: Vec2, normal: Vec2) -> f32 {
        let points = self.points[..self.len].iter();
        let out = points.map(|&p| (p - origin).dot(normal));
        out.fold(f32::NEG_INFINITY, f32::max)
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
        rounded_shape_cast(a, b, Radii { a: 0.0, b: 0.0, curved: true, rounding: 0.0 }, vel)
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
        let toi = rounded_shape_toi(a, b, Radii { a: 0.0, b: 0.0, curved: true, rounding: 0.0 }, Vec2::X);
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
        let radii = Radii { a: 1.0, b: 0.0, curved: true, rounding: 0.0 };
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
        let none = Radii { a: 0.0, b: 0.0, curved: true, rounding: 0.0 };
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
                let radii = Radii { a: 1.0, b: 0.0, curved: true, rounding: 0.0 };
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
        let none = Radii { a: 0.0, b: 0.0, curved: true, rounding: 0.0 };
        assert_eq!(rounded_shape_toi(&a, b, none, Vec2::ZERO), Some(0.0));
        assert_eq!(rounded_shape_toi(&a, c, none, Vec2::ZERO), None);
    }
}
