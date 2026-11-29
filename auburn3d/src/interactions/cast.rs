//! The casts between any two colliders, whatever their shapes and transformations.
//!
//! Built-in shapes that their transformations keep as they are (see [`Shape::primitive`] and
//! [`Transformation3d::rotation_and_scale`]) have exact formulas: points, balls and boxes
//! against each other, except two boxes turned different ways. A ball against anything else
//! goes through [`rounded_shape_cast`], as its centre rounded by its radius, and every other
//! pair through [`shape_cast`], on the colliders' support functions.
//!
//! [`TimeOfImpact::toi`] looks only forward, from now on, and only for the first touch, as a
//! game's own formula would: [`touch`] gives it. The other casts read their answers off
//! [`span`]: when `a`, moving at `vel`, overlaps `b`, over all of time. A ball against a box
//! has a formula only for `toi` so far, and its span goes through [`rounded_shape_cast`].
//!
//! The formulas are `#[inline]`: without it they aren't inlined into the crate that casts.
//! `toi` itself, its formulas for the basic pairs, the match on the pair's forms and the forms
//! themselves are `#[inline(always)]`, as in 2D: LLVM keeps some of them as calls otherwise,
//! `toi` among them when it was only `#[inline]`. A call hides which pair it is, so every other
//! pair's code stays too. What only a ball that meets a box's edge or corner needs is kept out
//! of line.

use crate::algorithm::shape_cast;
use crate::algorithm::toi::rounded_shape_cast;
use crate::collider::Collider;
use crate::interactions::generic::{in_ball, in_cuboid, in_rounded_aabb};
use crate::property::support::Support;
use crate::relation::cast::{
    TimeOfImpact, TimeOfImpactAndExit, TimeTravelingTimeOfImpact, TimeTravelingTimeOfImpactAndExit,
    direction_and_speed, from_span, is_at_rest,
};
use crate::shape::{Primitive, Shape};
use crate::transformation::Transformation3d;
use crate::{Quat, Vec3};

macro_rules! casts {
    ($($Trait:ident::$method:ident -> $Out:ty;)*) => {$(
        impl<S1, S2, T1, T2> $Trait<Collider<'_, S2, T2>> for Collider<'_, S1, T1>
        where
            S1: Shape + Support,
            S2: Shape + Support,
            T1: Transformation3d,
            T2: Transformation3d,
        {
            fn $method(&self, other: &Collider<'_, S2, T2>, vel: Vec3) -> Option<$Out> {
                from_span::$method(span(self, other, vel))
            }
        }
    )*};
}

casts! {
    TimeOfImpactAndExit::toiae -> (f32, f32);
    TimeTravelingTimeOfImpact::tttoi -> f32;
    TimeTravelingTimeOfImpactAndExit::tttoiae -> (f32, f32);
}

impl<S1, S2, T1, T2> TimeOfImpact<Collider<'_, S2, T2>> for Collider<'_, S1, T1>
where
    S1: Shape + Support,
    S2: Shape + Support,
    T1: Transformation3d,
    T2: Transformation3d,
{
    #[inline(always)]
    fn toi(&self, other: &Collider<'_, S2, T2>, vel: Vec3) -> Option<f32> {
        let (x, y) = (Form::of(self), Form::of(other));
        match touch(&x, &y, vel) {
            Some(time) => time,
            None => from_span::toi(support_span(self, other, vel)),
        }
    }
}

/// When `a`, moving at `vel`, overlaps `b`, over all of time (touching counts): from when to
/// when, or `None` if never.
fn span<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<(f32, f32)>
where
    S1: Shape + Support,
    S2: Shape + Support,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    match exact(&x, &y, vel) {
        Some(span) => span,
        None => support_span(a, b, vel),
    }
}

/// [`span`] through the colliders' support functions: a ball's as its centre rounded by its
/// radius.
///
/// It finds the forms again, rather than taking the caller's: out of line, it wouldn't know
/// them, and every pair would have the code of all three casts, which made GJK slower.
fn support_span<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<(f32, f32)>
where
    S1: Shape + Support,
    S2: Shape + Support,
    T1: Transformation3d,
    T2: Transformation3d,
{
    match (Form::of(a), Form::of(b)) {
        (Form::Ball(p, r), _) => rounded_shape_cast(|_| p, |dir| b.support(dir), r, vel),
        (_, Form::Ball(q, r)) => rounded_shape_cast(|dir| a.support(dir), |_| q, r, vel),
        _ => shape_cast(|dir| a.support(dir), |dir| b.support(dir), vel),
    }
}

/// When `a`, moving at `vel`, first touches `b` from now on, by the pair's exact formula:
/// `None` if it has none, and `Some(None)` if they never touch from now on.
#[inline(always)]
fn touch(a: &Form, b: &Form, vel: Vec3) -> Option<Option<f32>> {
    use Form::{Ball, Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Point(q)) => from_span::toi(point_point(*p, *q, vel)),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => point_ball_touch(*p - *q, *r, vel),
        (Ball(p, r), Ball(q, s)) => point_ball_touch(*p - *q, r + s, vel),
        (Point(p), Cuboid(cuboid)) => aligned_touch(*p, cuboid.half, cuboid, vel),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Cuboid(cuboid), Point(p)) => aligned_touch(*p, cuboid.half, cuboid, -vel),
        (Ball(p, r), Cuboid(cuboid)) => ball_cuboid_touch(*p, *r, cuboid, vel),
        (Cuboid(cuboid), Ball(p, r)) => ball_cuboid_touch(*p, *r, cuboid, -vel),
        // Turned the same way, `a` overlaps `b` while its centre is in a box with both half
        // sizes.
        (Cuboid(a), Cuboid(b)) if a.turned_as(b) => {
            aligned_touch(a.centre, a.half + b.half, b, vel)
        }
        _ => return None,
    })
}

/// When `a`, moving at `vel`, overlaps `b`, over all of time, by the pair's exact formula:
/// `None` if it has none, and `Some(None)` if they never overlap.
#[inline]
fn exact(a: &Form, b: &Form, vel: Vec3) -> Option<Option<(f32, f32)>> {
    use Form::{Ball, Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Point(q)) => point_point(*p, *q, vel),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => point_ball(*p - *q, *r, vel),
        (Ball(p, r), Ball(q, s)) => point_ball(*p - *q, r + s, vel),
        (Point(p), Cuboid(cuboid)) => point_cuboid(*p, cuboid, vel),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Cuboid(cuboid), Point(p)) => point_cuboid(*p, cuboid, -vel),
        (Cuboid(a), Cuboid(b)) if a.turned_as(b) => {
            let sum = self::Cuboid {
                half: a.half + b.half,
                ..*b
            };
            point_cuboid(a.centre, &sum, vel)
        }
        _ => return None,
    })
}

/// A collider in world space, in a form with exact casts if it has one.
pub(super) enum Form {
    Point(Vec3),
    /// A ball's centre and radius.
    Ball(Vec3, f32),
    Cuboid(Cuboid),
    /// Anything else, cast through its support function.
    Other,
}

/// A box in world space.
#[derive(Clone, Copy)]
pub(super) struct Cuboid {
    pub(super) centre: Vec3,
    pub(super) rot: Quat,
    pub(super) half: Vec3,
}

impl Form {
    #[inline(always)]
    pub(super) fn of<S: Shape, T: Transformation3d>(c: &Collider<'_, S, T>) -> Self {
        let at = c.isometry.apply_to_origin();
        let shape = c.shape.primitive();
        if let Primitive::Point = shape {
            return Form::Point(at);
        }
        let Some((rot, scale)) = c.isometry.rotation_and_scale() else {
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
                centre: at,
                rot,
                half: b.half_size * s,
            }),
            _ => Form::Other,
        }
    }
}

impl Cuboid {
    /// Whether it is turned the same way as `other`.
    #[inline(always)]
    pub(super) fn turned_as(&self, other: &Cuboid) -> bool {
        same_rotation(self.rot, other.rot)
    }

    /// Whether it doesn't turn.
    #[inline(always)]
    fn upright(&self) -> bool {
        same_rotation(self.rot, Quat::IDENTITY)
    }

    /// The point `p` in the box's frame: from its centre, turned with it.
    #[inline(always)]
    pub(super) fn local(&self, p: Vec3) -> Vec3 {
        let p = p - self.centre;
        if self.upright() {
            p
        } else {
            self.rot.inverse() * p
        }
    }

    /// A vector `v` in the box's frame, turned back into the world.
    #[inline(always)]
    pub(super) fn in_world(&self, v: Vec3) -> Vec3 {
        if self.upright() { v } else { self.rot * v }
    }

    /// The point `p` and the velocity `vel` in the box's frame: from its centre, turned with
    /// it.
    #[inline(always)]
    fn in_frame(&self, p: Vec3, vel: Vec3) -> (Vec3, Vec3) {
        let p = p - self.centre;
        if self.upright() {
            return (p, vel);
        }
        // Turning a velocity at rest could make one of its components count as moving.
        let vel = if is_at_rest(vel) { Vec3::ZERO } else { vel };
        let inverse = self.rot.inverse();
        (inverse * p, inverse * vel)
    }
}

/// Whether `a` and `b` are the same rotation, component by component. `Quat`'s own `==` is a
/// SIMD comparison that LLVM doesn't fold even where it knows both, as for boxes at `Vec3`
/// positions, so the code for boxes turned different ways would stay.
#[inline(always)]
fn same_rotation(a: Quat, b: Quat) -> bool {
    a.to_array() == b.to_array()
}

/// When a point at `a` coincides with one at `b` while it moves at `vel`, over all of time: the
/// moment it passes through, `None` if it misses by more than rounding, or forever if it is at
/// rest on the other point.
#[inline]
fn point_point(a: Vec3, b: Vec3, vel: Vec3) -> Option<(f32, f32)> {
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

/// When a point at `p`, relative to the centre of a ball of `radius`, is in the ball while it
/// moves at `vel`, over all of time (touching counts): from when to when, or `None` if never.
/// At rest, a point in the ball is in it forever.
#[inline]
fn point_ball(p: Vec3, radius: f32, vel: Vec3) -> Option<(f32, f32)> {
    if is_at_rest(vel) {
        return in_ball(p, radius).then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    // Along the path, in units of distance: the point passes closest to the centre at
    // `-along`, `miss` away from it, and is in the ball for a half chord either side.
    let (dir, speed) = direction_and_speed(vel);
    let along = p.dot(dir);
    let miss = p - dir * along;
    let half_chord_squared = radius * radius - miss.length_squared();
    if half_chord_squared < 0.0 {
        return None;
    }
    let half_chord = half_chord_squared.sqrt();
    Some(((-along - half_chord) / speed, (-along + half_chord) / speed))
}

/// When a point at `p`, relative to the center of a ball of `radius`, first touches it from now
/// on, while it moves at `vel`: 0 if it is in the ball already.
///
/// It is in the ball while `|p + vel t|² <= radius²`, and the smaller root of that quadratic
/// is when it enters.
#[inline(always)]
fn point_ball_touch(p: Vec3, radius: f32, vel: Vec3) -> Option<f32> {
    let c = p.length_squared() - radius * radius;
    if c <= 0.0 {
        return Some(0.0);
    }
    point_ball_entry(p, c, radius, vel)
}

/// When a point at `p` outside a ball of `radius` enters it, moving at `vel`, from now on:
/// [`point_ball_touch`], with `c` the square of its distance from the center less the
/// radius's.
#[inline(always)]
fn point_ball_entry(p: Vec3, c: f32, radius: f32, vel: Vec3) -> Option<f32> {
    let speed_squared = vel.length_squared();
    if !speed_squared.is_normal() {
        return point_ball_entry_scaled(p, c, radius, vel);
    }
    chord_entry(p, c, radius, vel, speed_squared)
}

/// [`point_ball_entry`] at a speed whose square isn't a normal number: too slow or too fast,
/// so in units of its largest component, or at rest.
///
/// It is inlined, as in 2D, though it is hardly ever taken. A `Vec3` goes to a function out
/// of line through memory, so the caller keeps a copy of `vel` there, which LLVM reads back
/// for the hot path too, with loads that span two of the stores that wrote it: each waits for
/// the stores, and point–ball `toi` took 17.5 ns instead of 5.3.
#[inline(always)]
fn point_ball_entry_scaled(p: Vec3, c: f32, radius: f32, vel: Vec3) -> Option<f32> {
    if is_at_rest(vel) {
        return None;
    }
    let largest = vel.abs().max_element();
    let vel = vel / largest;
    Some(chord_entry(p, c, radius, vel, vel.length_squared())? / largest)
}

/// [`point_ball_entry`], with `speed_squared` the square of the speed, a normal number.
///
/// It answers as soon as it can, as a game's own formula does: the square root and the
/// division are only for a path that enters. Worked out first and picked from, as LLVM had
/// them, they took point–ball `toi` 5.3 ns instead of 3.1.
#[inline(always)]
fn chord_entry(p: Vec3, c: f32, radius: f32, vel: Vec3, speed_squared: f32) -> Option<f32> {
    let along = p.dot(vel);
    // Moving away from the center, or across, it never gets nearer.
    let nearer = along < 0.0;
    if !nearer {
        return None;
    }
    // The square of the half chord, times `speed_squared`. The distance by which the path
    // misses the center is from the cross product, which stays precise however far away the
    // point starts.
    let miss = p.cross(vel);
    let half_chord_squared = speed_squared * (radius * radius) - miss.length_squared();
    let enters = half_chord_squared >= 0.0;
    if !enters {
        return None;
    }
    // The smaller root, in the form that doesn't cancel.
    Some(c / (half_chord_squared.sqrt() - along))
}

/// When a point at `p`, moving at `vel`, first touches the box at the origin with half size
/// `half`, from now on (touching counts): 0 if it is in the box already, `None` if never.
///
/// It is the slab test, read from now on: the point is in the box while it is between the
/// two faces of each axis, and it reaches first the face it moves towards. Along an axis it
/// doesn't move along, the reciprocal of its velocity is infinite, and so is the time to each
/// face, but where it starts on a face, 0 × ∞ is NaN, which is skipped: it touches that face
/// all along. Which face is which goes by the velocity's sign, zeros too, with no branch:
/// random signs would mispredict one.
///
/// [`later`] and [`sooner`] skip the NaN in one instruction each. `f32::max` and `f32::min`
/// skip it too, but where either side can be NaN, each takes five on x86. Taken per axis
/// first, as 2D's are, LLVM turned them into branches.
#[inline(always)]
fn point_aabb_entry(p: Vec3, half: Vec3, vel: Vec3) -> Option<f32> {
    let inv = vel.recip();
    let side = half.copysign(inv);
    let (near, far) = ((-side - p) * inv, (side - p) * inv);
    // From now on, and NaN skipped. At rest outside the box, every time is infinite: `f32::MAX`
    // keeps the entry from fitting before the exit.
    let entry = later(later(later(0.0, near.x), near.y), near.z);
    let exit = sooner(sooner(sooner(f32::MAX, far.x), far.y), far.z);
    (entry <= exit).then_some(entry)
}

/// The later of the times `t` and `then`, which isn't NaN: `then` if `t` is.
#[inline(always)]
fn later(then: f32, t: f32) -> f32 {
    if t > then { t } else { then }
}

/// The sooner of the times `t` and `then`, which isn't NaN: `then` if `t` is.
#[inline(always)]
fn sooner(then: f32, t: f32) -> f32 {
    if t < then { t } else { then }
}

/// When a point at `p`, moving at `vel`, first touches a box turned as `cuboid` is, at its
/// centre, with half size `half`, from now on.
#[inline(always)]
fn aligned_touch(p: Vec3, half: Vec3, cuboid: &Cuboid, vel: Vec3) -> Option<f32> {
    let (p, vel) = cuboid.in_frame(p, vel);
    point_aabb_entry(p, half, vel)
}

/// When a ball at `centre`, moving at `vel`, first touches `cuboid` from now on.
///
/// Its centre then enters the box rounded by `radius`: the box widened by `radius` along every
/// axis, but for the edges and corners, which are rounded. It enters the widened box first. If
/// that is in front of a face, outside the box along one axis at most, it is in the rounded box
/// there. Otherwise it is outside the box along two axes or all three, by an edge or a corner,
/// and [`rounded_edges_touch`] has it.
#[inline(always)]
fn ball_cuboid_touch(centre: Vec3, radius: f32, cuboid: &Cuboid, vel: Vec3) -> Option<f32> {
    let half = cuboid.half;
    let (p, vel) = cuboid.in_frame(centre, vel);
    // As `Collides` has it, so that casts at rest agree with it.
    if in_rounded_aabb(p, half, radius) {
        return Some(0.0);
    }
    let time = point_aabb_entry(p, half + radius, vel)?;
    let q = p + vel * time;
    let outside = q.abs().cmpgt(half).bitmask();
    if outside & outside.wrapping_sub(1) != 0 {
        // Taken apart and put together again, so that LLVM knows that the call gives `Some` or
        // `None`. Otherwise it can't tell that from `touch`'s `None`, for a pair without a
        // formula, and the caller keeps the code for those.
        let time = rounded_edges_touch(p, half, radius, vel, q)?;
        return Some(time);
    }
    // In front of a face, it is in the widened box at time 0 only by rounding: at rest, apart,
    // as `Collides` finds it.
    if time == 0.0 && is_at_rest(vel) {
        return None;
    }
    Some(time)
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
#[inline(never)]
fn rounded_edges_touch(p: Vec3, half: Vec3, radius: f32, vel: Vec3, q: Vec3) -> Option<f32> {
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

/// When a point at `p`, moving at `vel`, first touches a capsule of `radius` at the origin from
/// now on, whose segment runs `half_length` either way along the axis `along`.
///
/// The capsule is in the infinite cylinder around its axis, so the point enters it only once
/// it is in that cylinder. If it is then past an end of the segment, it can only enter the
/// capsule through the ball at that end.
#[inline(always)]
fn capsule_touch(p: Vec3, along: usize, half_length: f32, radius: f32, vel: Vec3) -> Option<f32> {
    let (mut across, mut vel_across) = (p, vel);
    across[along] = 0.0;
    vel_across[along] = 0.0;
    let c = across.length_squared() - radius * radius;
    let time = if c <= 0.0 {
        0.0
    } else {
        point_ball_entry(across, c, radius, vel_across)?
    };
    let at = p[along] + vel[along] * time;
    if at.abs() <= half_length {
        return Some(time);
    }
    let mut end = Vec3::ZERO;
    end[along] = half_length.copysign(at);
    point_ball_touch(p - end, radius, vel)
}

/// When a point at `p`, moving at `vel`, is in `cuboid`, over all of time (touching counts):
/// from when to when, or `None` if never. That is where its path is between every pair of
/// opposite faces.
#[inline]
fn point_cuboid(p: Vec3, cuboid: &Cuboid, vel: Vec3) -> Option<(f32, f32)> {
    if is_at_rest(vel) {
        return in_cuboid(p, cuboid).then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    let offset = p - cuboid.centre;
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| cuboid.rot * axis);
    let (mut entry, mut exit) = (f32::NEG_INFINITY, f32::INFINITY);
    for axis in axes {
        // The box's half span along `axis`, which works for axes of any length.
        let reach = axes
            .iter()
            .zip(cuboid.half.to_array())
            .map(|(&edge, half)| half * axis.dot(edge).abs())
            .sum::<f32>();
        let d = offset.dot(axis);
        let (axis_entry, axis_exit) = slab(-reach - d, reach - d, vel.dot(axis))?;
        entry = entry.max(axis_entry);
        exit = exit.min(axis_exit);
        if entry > exit {
            return None;
        }
    }
    Some((entry, exit))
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
