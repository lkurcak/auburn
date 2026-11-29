//! The casts between any two colliders, whatever their shapes and transformations.
//!
//! Built-in shapes that their transformations keep as they are (see [`Shape::primitive`] and
//! [`Transformation3d::rotation_and_scale`]) have exact formulas: points, balls and boxes
//! against each other, except two boxes turned different ways. Every other pair goes through
//! [`rounded_shape_cast`], on the colliders' support functions, with a ball as its centre
//! rounded by its radius.
//!
//! [`TimeOfImpact::toi`] and [`Cast::cast`] look only forward, from now on, and only for the
//! first touch, as a game's own formula would: [`touch`] gives it, with the contact's normal,
//! which `toi` doesn't use and the compiler leaves out. The other casts read their answers off
//! [`span`]: when `a`, moving at `vel`, overlaps `b`, over all of time. A ball against a box
//! has a formula only for `toi` and `cast` so far, and its span goes through
//! [`rounded_shape_cast`].
//!
//! If the shapes overlap already, [`Cast::cast`] parts them by the shortest move instead, as
//! [`Penetrates`](crate::relation::penetrates::Penetrates) does, in
//! [`generic`](super::generic). Either way, [`contact_point`] finds where they touch.
//!
//! The formulas are `#[inline]`: without it they aren't inlined into the crate that casts.
//! `toi` itself, the formulas of `toi` and `cast` for the basic pairs, the matches on the
//! pair's forms and the forms themselves are `#[inline(always)]`, as in 2D: LLVM keeps some of
//! them as calls otherwise, `toi` among them when it was only `#[inline]`. A call hides which
//! pair it is, so every other pair's code stays too. What only a ball that meets a box's edge
//! or corner needs is kept out of line.

use crate::algorithm::toi::{Radii, nearest_to_origin, rounded_shape_cast, sweep};
use crate::algorithm::{epa, gjk};
use crate::collider::Collider;
use crate::interactions::generic::{
    in_ball, in_cuboid, in_rounded_aabb, length_and_direction, outside_aabb, penetration,
};
use crate::property::support::Support;
use crate::relation::cast::{
    Cast, CastHit, TimeOfImpact, TimeOfImpactAndExit, TimeTravelingTimeOfImpact,
    TimeTravelingTimeOfImpactAndExit, against, direction_and_speed, from_span, is_at_rest, unit,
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
            Some(touch) => touch.map(|touch| touch.time),
            None => from_span::toi(support_span(self, other, vel)),
        }
    }
}

impl<S1, S2, T1, T2> Cast<Collider<'_, S2, T2>> for Collider<'_, S1, T1>
where
    S1: Shape + Support,
    S2: Shape + Support,
    T1: Transformation3d,
    T2: Transformation3d,
{
    fn cast(&self, other: &Collider<'_, S2, T2>, vel: Vec3) -> Option<CastHit> {
        hit(self, other, vel)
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

/// [`span`] through the support functions of the colliders' cores, a ball's being its centre,
/// rounded by its radius.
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
    let (x, y) = (Form::of(a), Form::of(b));
    let origin = y.origin(b);
    rounded_shape_cast(x.core(a, origin), y.core(b, origin), radii(&x, &y), vel)
}

/// When and how `a`, moving at `vel`, first touches `b` from now on: see [`Cast::cast`].
#[inline(always)]
fn hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape + Support,
    S2: Shape + Support,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    let Some(touch) = touch(&x, &y, vel) else {
        return support_hit(a, b, vel);
    };
    let Touch { time, normal } = touch?;
    Some(if time > 0.0 {
        CastHit {
            time,
            normal,
            point: contact_point(&x, &y, time * vel, normal),
        }
    } else {
        // They overlap now, touching counts: out by the shortest move.
        let (normal, depth) = penetration(&x, &y, vel);
        CastHit {
            time: 0.0,
            normal,
            point: contact_point(&x, &y, depth * normal, normal),
        }
    })
}

/// [`hit`] through the support functions of the colliders' cores, as [`support_span`] has
/// them, so that the time is `toi`'s. It finds the forms again, as that does.
fn support_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    b: &Collider<'_, S2, T2>,
    vel: Vec3,
) -> Option<CastHit>
where
    S1: Shape + Support,
    S2: Shape + Support,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let (x, y) = (Form::of(a), Form::of(b));
    let origin = y.origin(b);
    let hit = cores_hit(x.core(a, origin), y.core(b, origin), radii(&x, &y), vel)?;
    Some(CastHit {
        point: hit.point + origin,
        ..hit
    })
}

/// How `a`, moving at `vel`, first touches `b` from now on, by the pair's exact formula:
/// `None` if it has none, and `Some(None)` if they never touch from now on.
#[inline(always)]
fn touch(a: &Form, b: &Form, vel: Vec3) -> Option<Option<Touch>> {
    use Form::{Ball, Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Point(q)) => point_point_touch(*p, *q, vel),
        (Point(p), Ball(q, r)) | (Ball(p, r), Point(q)) => point_ball_touch(*p - *q, *r, vel),
        (Ball(p, r), Ball(q, s)) => point_ball_touch(*p - *q, r + s, vel),
        (Point(p), Cuboid(cuboid)) => aligned_touch(*p, cuboid.half, cuboid, vel),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Cuboid(cuboid), Point(p)) => {
            aligned_touch(*p, cuboid.half, cuboid, -vel).map(Touch::swapped)
        }
        (Ball(p, r), Cuboid(cuboid)) => ball_cuboid_touch(*p, *r, cuboid, vel),
        (Cuboid(cuboid), Ball(p, r)) => ball_cuboid_touch(*p, *r, cuboid, -vel).map(Touch::swapped),
        // Turned the same way, `a` overlaps `b` while its centre is in a box with both half
        // sizes.
        (Cuboid(a), Cuboid(b)) if a.turned_as(b) => {
            aligned_touch(a.centre, a.half + b.half, b, vel)
        }
        _ => return None,
    })
}

/// A point where `a`, moved by `shift`, touches `b`, with `normal` the contact's normal. Only
/// for pairs with an exact formula.
#[inline(always)]
fn contact_point(a: &Form, b: &Form, shift: Vec3, normal: Vec3) -> Vec3 {
    use Form::{Ball, Cuboid, Point};
    match (a, b) {
        (_, Point(q)) => *q,
        (Point(p), _) => *p + shift,
        (_, Ball(q, r)) => *q + normal * *r,
        (Ball(p, r), _) => *p + shift - normal * *r,
        (Cuboid(a), Cuboid(b)) => {
            // Turned the same way, in `b`'s frame, the middle of where they overlap: on its
            // face, as they touch.
            let centre = b.local(a.centre + shift);
            let lo = (centre - a.half).max(-b.half);
            let hi = (centre + a.half).min(b.half);
            b.centre + b.in_world(0.5 * (lo + hi))
        }
        _ => unreachable!("the pair has no formula"),
    }
}

/// The radii that round the cores of `a` and `b` in a cast through support functions: a
/// ball's, and none for any other shape.
fn radii(a: &Form, b: &Form) -> Radii {
    let radius = |form: &Form| match form {
        Form::Ball(_, r) => *r,
        _ => 0.0,
    };
    Radii {
        a: radius(a),
        b: radius(b),
    }
}

/// [`hit`], through the support functions of shapes' cores, rounded by `radii`, with the point
/// in the frame they are in.
fn cores_hit<F1, F2>(core_a: F1, core_b: F2, radii: Radii, vel: Vec3) -> Option<CastHit>
where
    F1: Fn(Vec3) -> Vec3 + Copy,
    F2: Fn(Vec3) -> Vec3 + Copy,
{
    if is_at_rest(vel) {
        // At rest, only shapes that overlap give a span.
        rounded_shape_cast(core_a, core_b, radii, vel)?;
    } else {
        // As `rounded_shape_cast` has it, so that the time is `toi`'s.
        let (dir, speed) = direction_and_speed(vel);
        let (entry, exit) = sweep(core_a, core_b, radii, dir)?;
        let (entry_time, exit_time) = (entry.t / speed, exit.t / speed);
        if exit_time < 0.0 {
            return None;
        }
        if entry_time >= 0.0 {
            return Some(CastHit {
                time: entry_time.max(0.0),
                normal: entry.normal,
                point: entry.point,
            });
        }
    }
    let normal = way_out(core_a, core_b, radii).unwrap_or_else(|| against(vel));
    // Where `a`, moving out along `normal`, stops overlapping `b`.
    let point = sweep(core_a, core_b, radii, normal)
        .map_or_else(|| core_b(normal) + normal * radii.b, |(_, exit)| exit.point);
    Some(CastHit {
        time: 0.0,
        normal,
        point,
    })
}

/// The shortest way out for `a`, which overlaps `b` now: the unit normal out of `b`. `None` if
/// it can't be found, which happens only for shapes that touch.
fn way_out<F1, F2>(core_a: F1, core_b: F2, radii: Radii) -> Option<Vec3>
where
    F1: Fn(Vec3) -> Vec3 + Copy,
    F2: Fn(Vec3) -> Vec3 + Copy,
{
    // If the cores don't overlap, out of the rounding, straight away from their nearest points.
    if let Some((near, _)) = nearest_to_origin(core_a, core_b) {
        return unit(-near);
    }
    // Otherwise EPA has the way out of the cores, unless they only touch and GJK and EPA find
    // no direction.
    const GJK_MAX_ITERATIONS: usize = 30;
    gjk(core_a, core_b, GJK_MAX_ITERATIONS)
        .and_then(|simplex| epa::penetration(simplex, core_a, core_b))
        // EPA's normal pushes `b` away from `a`.
        .map(|(normal, _)| -normal)
        .or_else(|| across_middles(core_a, core_b, radii))
}

/// The normal of shapes that touch, where GJK and EPA find none: where `a`, moving away from
/// `b` along the line through their cores' middles, stops overlapping it. Any line from a
/// point inside `b` to one inside `a` crosses where they touch.
fn across_middles<F1, F2>(core_a: F1, core_b: F2, radii: Radii) -> Option<Vec3>
where
    F1: Fn(Vec3) -> Vec3 + Copy,
    F2: Fn(Vec3) -> Vec3 + Copy,
{
    let middle = |support: &dyn Fn(Vec3) -> Vec3| {
        let sides = [
            Vec3::X,
            Vec3::NEG_X,
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::Z,
            Vec3::NEG_Z,
        ];
        sides.iter().map(|&dir| support(dir)).sum::<Vec3>() / 6.0
    };
    let dir = unit(middle(&core_a) - middle(&core_b))?;
    let (_, exit) = sweep(core_a, core_b, radii, dir)?;
    Some(exit.normal)
}

/// How `a`, moving at `vel`, first touches `b` from now on: when, and the contact's normal
/// then, a unit vector out of `b`.
///
/// A time of 0 is now: they overlap already, touching counts, and the normal is the
/// formula's to fill or not, as [`hit`] parts them by the shortest move instead. So `toi` reads
/// the formula's time as it is, with no test for whether it is now.
#[derive(Clone, Copy)]
struct Touch {
    time: f32,
    normal: Vec3,
}

impl Touch {
    /// Now: they overlap already.
    const NOW: Self = Self {
        time: 0.0,
        normal: Vec3::ZERO,
    };

    /// How `b`, moving at `-vel`, first touches `a`, from how `a`, moving at `vel`, first
    /// touches `b`: at the same time, with the normal out of the other shape.
    #[inline(always)]
    fn swapped(self) -> Self {
        Self {
            normal: -self.normal,
            ..self
        }
    }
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

impl Form {
    /// Where its core is measured from in a cast through support functions, as `b`: a point's
    /// or a ball's centre, a box's, or where `collider` puts its origin.
    fn origin<S: Shape + Support, T: Transformation3d>(
        &self,
        collider: &Collider<'_, S, T>,
    ) -> Vec3 {
        match self {
            Form::Point(p) | Form::Ball(p, _) => *p,
            Form::Cuboid(cuboid) => cuboid.centre,
            Form::Other => collider.isometry.apply_to_origin(),
        }
    }

    /// The support function of its core, measured from `origin`: a ball is its centre, rounded
    /// by its radius, and any other shape is its own core.
    ///
    /// Shapes with a form are measured from their own centre first, so that they are as precise
    /// far from the origin as near it. Any other shape goes through `collider`'s support
    /// function, in world space.
    fn core<'s, S: Shape + Support, T: Transformation3d>(
        &'s self,
        collider: &'s Collider<'_, S, T>,
        origin: Vec3,
    ) -> impl Fn(Vec3) -> Vec3 + Copy + 's {
        // Along the box's edges, worked out once rather than on every call.
        let axes = match self {
            Form::Cuboid(cuboid) => [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| cuboid.rot * axis),
            _ => [Vec3::ZERO; 3],
        };
        move |dir: Vec3| match self {
            Form::Point(p) | Form::Ball(p, _) => *p - origin,
            Form::Cuboid(cuboid) => {
                let [x, y, z] = axes;
                let half = cuboid.half;
                cuboid.centre - origin
                    + x * half.x.copysign(dir.dot(x))
                    + y * half.y.copysign(dir.dot(y))
                    + z * half.z.copysign(dir.dot(z))
            }
            Form::Other => collider.support(dir) - origin,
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

    /// A touch whose normal is in the box's frame, with the normal turned back into the world.
    #[inline(always)]
    fn touch_in_world(&self, touch: Touch) -> Touch {
        Touch {
            normal: self.in_world(touch.normal),
            ..touch
        }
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

/// How a point at `a`, moving at `vel`, first touches one at `b` from now on: as it passes
/// through it, head on, or now if it is at rest on it.
#[inline]
fn point_point_touch(a: Vec3, b: Vec3, vel: Vec3) -> Option<Touch> {
    let (entry, exit) = point_point(a, b, vel)?;
    if exit < 0.0 {
        return None;
    }
    Some(if entry > 0.0 {
        Touch {
            time: entry,
            normal: against(vel),
        }
    } else {
        Touch::NOW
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

/// How a point at `p`, relative to the center of a ball of `radius`, first touches it from now
/// on, while it moves at `vel`.
///
/// It is in the ball while `|p + vel t|² <= radius²`, and the smaller root of that quadratic
/// is when it enters.
#[inline(always)]
fn point_ball_touch(p: Vec3, radius: f32, vel: Vec3) -> Option<Touch> {
    let c = p.length_squared() - radius * radius;
    if c <= 0.0 {
        return Some(Touch::NOW);
    }
    let time = point_ball_entry(p, c, radius, vel)?;
    // Where it enters, out from the center.
    let normal = match length_and_direction(p + vel * time) {
        Some((_, normal)) => normal,
        None => against(vel),
    };
    Some(Touch { time, normal })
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
/// `half`, from now on (touching counts): the time, 0 if it is in the box already, and the
/// normal out of the face it enters through then. `None` if never.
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
fn point_aabb_entry(p: Vec3, half: Vec3, vel: Vec3) -> Option<(f32, Vec3)> {
    let inv = vel.recip();
    let side = half.copysign(inv);
    let (near, far) = ((-side - p) * inv, (side - p) * inv);
    // From now on, and NaN skipped. At rest outside the box, every time is infinite: `f32::MAX`
    // keeps the entry from fitting before the exit.
    let entry = later(later(later(0.0, near.x), near.y), near.z);
    let exit = sooner(sooner(sooner(f32::MAX, far.x), far.y), far.z);
    if entry > exit {
        return None;
    }
    // Out of the face it enters through, against its velocity: the one whose time the entry
    // is, if it isn't 0.
    let out = -Vec3::ONE.copysign(inv);
    let normal = if entry == near.x {
        Vec3::new(out.x, 0.0, 0.0)
    } else if entry == near.y {
        Vec3::new(0.0, out.y, 0.0)
    } else {
        Vec3::new(0.0, 0.0, out.z)
    };
    Some((entry, normal))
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

/// How a point at `p`, moving at `vel`, first touches a box turned as `cuboid` is, at its
/// centre, with half size `half`, from now on.
#[inline(always)]
fn aligned_touch(p: Vec3, half: Vec3, cuboid: &Cuboid, vel: Vec3) -> Option<Touch> {
    let (p, vel) = cuboid.in_frame(p, vel);
    let (time, normal) = point_aabb_entry(p, half, vel)?;
    Some(Touch {
        time,
        normal: cuboid.in_world(normal),
    })
}

/// How a ball at `centre`, moving at `vel`, first touches `cuboid` from now on.
///
/// Its centre then enters the box rounded by `radius`: the box widened by `radius` along every
/// axis, but for the edges and corners, which are rounded. It enters the widened box first. If
/// that is in front of a face, outside the box along one axis at most, it is in the rounded box
/// there. Otherwise it is outside the box along two axes or all three, by an edge or a corner,
/// and [`rounded_edges_touch`] has it.
///
/// The normal is out from the box's nearest point to where the centre is then: on the face,
/// edge or corner that it touches.
#[inline(always)]
fn ball_cuboid_touch(centre: Vec3, radius: f32, cuboid: &Cuboid, vel: Vec3) -> Option<Touch> {
    let half = cuboid.half;
    let (p, vel) = cuboid.in_frame(centre, vel);
    // As `Collides` has it, so that casts at rest agree with it.
    if in_rounded_aabb(p, half, radius) {
        return Some(Touch::NOW);
    }
    let (time, face) = point_aabb_entry(p, half + radius, vel)?;
    let q = p + vel * time;
    let outside = q.abs().cmpgt(half).bitmask();
    let time = if outside & outside.wrapping_sub(1) != 0 {
        // Taken apart and put together again, so that LLVM knows that the call gives `Some` or
        // `None`. Otherwise it can't tell that from `touch`'s `None`, for a pair without a
        // formula, and the caller keeps the code for those.
        rounded_edges_touch(p, half, radius, vel, q)?
    } else {
        // In front of a face, it is in the widened box at time 0 only by rounding: at rest,
        // apart, as `Collides` finds it.
        if time == 0.0 && is_at_rest(vel) {
            return None;
        }
        time
    };
    let normal = unit(outside_aabb(p + vel * time, half)).unwrap_or(face);
    Some(cuboid.touch_in_world(Touch { time, normal }))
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
    point_ball_touch(p - end, radius, vel).map(|touch| touch.time)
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
