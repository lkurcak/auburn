//! Casts: when two shapes touch while one of them moves.
//!
//! `a.toi(&b, vel)` moves `a` at `vel`, its velocity relative to `b`, and answers in units of
//! time: at time `t`, `a` has moved by `t * vel`. Touching counts as overlapping.
//!
//! Every cast looks forward, from now on (`t >= 0`), and gives `None` if the shapes don't touch
//! from now on.
//!
//! - [`toi`](Collider::toi) gives the first time at which the shapes touch: 0 if they overlap
//!   already.
//! - [`cast`](Collider::cast) gives the same time, with how the shapes touch then: the
//!   contact's normal, and a point where they touch. See [`CastHit`].
//! - [`toi_and_exit`](Collider::toi_and_exit) gives that time and the time they stop
//!   overlapping: whether a bullet gets through a wall, and where it comes out, or whether a
//!   fast player crossed a trigger within a step.
//!
//! To find when shapes that overlap now first touched, cast from where the moving one was before.
//!
//! # Velocity and time
//!
//! `vel` is a velocity, and the casts' times are in the unit it is per: with `vel` in units a
//! second, `toi` is in seconds. A game passes the velocity its shape moves at, and compares
//! the time with its step. A cast looks as far ahead as it takes, so a hit after this step
//! tells when it comes.
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A bullet at x = 0 flies right at 400 a second, at a ship at x = 5 flying left at 60.
//! let (bullet, ship) = (Ball::new(0.1), Ball::new(0.5));
//! let (bullet_at, ship_at) = (Vec3::ZERO, Vec3::new(5.0, 0.0, 0.0));
//! let (bullet_vel, ship_vel) = (Vec3::new(400.0, 0.0, 0.0), Vec3::new(-60.0, 0.0, 0.0));
//!
//! // Cast at its velocity as the ship sees it, it hits within this step, of 1/60 s.
//! let toi = bullet.at(&bullet_at).toi(&ship.at(&ship_at), bullet_vel - ship_vel);
//! let dt = 1.0 / 60.0;
//! assert!(toi.is_some_and(|t| t <= dt));
//! ```
//!
//! # Rays
//!
//! A ray cast is a [`Point`](crate::prelude::Point)'s cast, from where the ray starts, along its
//! direction: against a ball or a box, it is the formula a game writes for a ray. With a
//! direction of length 1, a hit's time is how far along the ray it is, and with the direction
//! times the ray's length, a hit on the ray is one at a time of at most 1.
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A shot from the origin, along +x, at a ball of radius 1 at x = 5 and a crate 2 wide at
//! // x = 9.
//! let target = Ball::new(1.0);
//! let target_at = Vec3::new(5.0, 0.0, 0.0);
//! let crate_box = Box3d::cube(1.0);
//! let crate_at = Vec3::new(9.0, 0.0, 0.0);
//! let shot = Point.at(&Vec3::ZERO);
//!
//! // It hits the ball 4 along, and the crate 8 along.
//! let hit = shot.cast(&target.at(&target_at), Vec3::X).unwrap();
//! assert_eq!(hit.time, 4.0);
//! assert_eq!((hit.point, hit.normal), (Vec3::new(4.0, 0.0, 0.0), Vec3::NEG_X));
//! assert_eq!(shot.toi(&crate_box.at(&crate_at), Vec3::X), Some(8.0));
//!
//! // A ray 5 long reaches the ball, and not the crate.
//! let ray = Vec3::new(5.0, 0.0, 0.0);
//! assert!(shot.toi(&target.at(&target_at), ray).is_some_and(|t| t <= 1.0));
//! assert!(shot.toi(&crate_box.at(&crate_at), ray).is_some_and(|t| t > 1.0));
//! ```
//!
//! # Touching
//!
//! Touching counts in a cast too: a shape that touches another and moves away from it, or along
//! it, still hits it at 0, as one that moves into it does, with the contact's normal. A game that
//! moves by its own casts compares the normal with `vel` to tell them apart, or moves by
//! [`move_and_slide`](Collider::move_and_slide), which does.
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A ball of radius 1 touches a wall whose left side is at x = 1, and moves away from it.
//! let wall = Box3d::new(Vec3::new(0.5, 4.0, 4.0));
//! let wall_at = Vec3::new(1.5, 0.0, 0.0);
//! let vel = Vec3::new(-3.0, 1.0, 0.0);
//! let hit = Ball::new(1.0).at(&Vec3::ZERO).cast(&wall.at(&wall_at), vel).unwrap();
//! assert_eq!((hit.time, hit.normal), (0.0, Vec3::NEG_X));
//!
//! // It hits the wall now, but doesn't go into it.
//! assert!(vel.dot(hit.normal) >= 0.0);
//! ```
//!
//! # At rest
//!
//! A cast at zero velocity leaves the shapes where they are. If they overlap, they overlap
//! forever: `toi` gives 0, `toi_and_exit` gives (0, ∞), and `cast` gives a hit at 0. If they
//! don't, all three give `None`. A velocity counts as zero when every component is too small
//! for its reciprocal to be finite: zero of either sign, or below about 3e-39.
//!
//! # Points
//!
//! Two points touch only where they coincide, as with [`collides`](Collider::collides), and a
//! point or a segment touches a [segment](crate::prelude::Segment) only where it is on it. So a
//! point that moves through another one, or through a segment, touches it at one moment, as a
//! segment does that sweeps across another one: [`toi_and_exit`](Collider::toi_and_exit) gives
//! that moment as both the entry and the exit, `(t, t)`. A point that moves along a segment
//! touches it from one end to the other, and one that misses either, by more than rounding,
//! gives `None`.
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A pole from (2, -1, 0) to (2, 1, 0). A point moving along +x goes through it at x = 2, and
//! // one moving along +z beside it, at x = 0, misses it.
//! let pole = Segment::new(Vec3::new(2.0, -1.0, 0.0), Vec3::new(2.0, 1.0, 0.0));
//! let pole = pole.at(&Vec3::ZERO);
//! assert_eq!(Point.at(&Vec3::ZERO).toi_and_exit(&pole, Vec3::X), Some((2.0, 2.0)));
//! assert_eq!(Point.at(&Vec3::ZERO).toi_and_exit(&pole, Vec3::Z), None);
//!
//! // From (2, -3, 0), along it, it touches it from y = -1 to y = 1.
//! let below = Vec3::new(2.0, -3.0, 0.0);
//! assert_eq!(Point.at(&below).toi_and_exit(&pole, Vec3::Y), Some((2.0, 4.0)));
//! ```
//!
//! # Contact normals
//!
//! Where two shapes with flat sides touch at an edge or a corner, more than one normal fits, and a
//! cast's normal is one of them. A ball or a capsule has only one there, on the line from where they
//! touch through the ball's center, or through the nearest point of the capsule's segment: so it
//! turns bit by bit as a ball comes over the edge of a step, from the step's top to its side. Where
//! every direction fits, as for two points, it is against `vel`, or +x at rest.

use crate::Vec3;
#[cfg(doc)]
use crate::collider::Collider;

/// Where and when a cast first touches: see [`Collider::cast`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CastHit {
    /// When the shapes first touch, from now on (`t >= 0`): 0 if they overlap already, as
    /// [`toi`](Collider::toi) gives it.
    pub time: f32,
    /// The contact's normal at `time`: a unit vector out of the other shape, towards the
    /// moving one, so moving that one along it parts them.
    ///
    /// If they overlap already, it is the way that parts them by the shortest move, as
    /// [`penetrates`](Collider::penetrates) gives it, and for shapes that only touch, the
    /// normal where they touch.
    pub normal: Vec3,
    /// A point where the shapes touch at `time`, in world space.
    ///
    /// If they overlap already, where they would touch once the moving shape had moved out
    /// along `normal`: a point on the other shape's boundary.
    ///
    /// On a ball or a capsule stretched by bevy's `Transform`, it can be off along the surface by
    /// about 1e-4 of the radius of its flattest side: by 3e-3 on a ball of radius 1 scaled by 3
    /// along one axis and by 0.3 along another. So it can on a [`Cylinder3d`](crate::prelude::Cylinder3d),
    /// by about 1e-4 of its radius and the other shape's.
    pub point: Vec3,
}

/// Whether a cast at `vel` counts as at rest: every component is too small for its reciprocal
/// to be finite (zero of either sign, or below about 3e-39).
#[inline]
pub(crate) fn is_at_rest(vel: Vec3) -> bool {
    // A compare, which costs less than the division: 2⁻¹²⁸ is the largest such, as its
    // reciprocal, 2¹²⁸, is past `f32::MAX`. NaN too, as the reciprocal's test has it.
    let largest = vel.abs().max_element();
    largest <= f32::from_bits(0x0020_0000) || largest.is_nan()
}

/// The direction of a `vel` that is not at rest, and its speed. `vel` is scaled to a largest
/// component of 1 first, so that its squared length can't underflow.
#[inline]
pub(crate) fn direction_and_speed(vel: Vec3) -> (Vec3, f32) {
    let largest = vel.abs().max_element();
    let v = vel / largest;
    let length = v.length();
    (v / length, length * largest)
}

/// `v` scaled to length 1, or `None` if it is too short to have a direction. It is scaled to a
/// largest component of 1 first, so that its squared length can't underflow.
#[inline]
pub(crate) fn unit(v: Vec3) -> Option<Vec3> {
    let largest = v.abs().max_element();
    if !(1.0 / largest).is_finite() {
        return None;
    }
    let v = v / largest;
    Some(v / v.length())
}

/// The normal where every direction fits: against `vel`, or +x at rest.
#[inline]
pub(crate) fn against(vel: Vec3) -> Vec3 {
    unit(-vel).unwrap_or(Vec3::X)
}

/// The casts' answers from `span`, the times between which the shapes overlap over all of time,
/// as if `a` had always moved at `vel` (`None` if never). A span from now on, as the ray cast
/// gives, is its own answer.
pub(crate) mod from_span {
    #[inline]
    pub fn toi(span: Option<(f32, f32)>) -> Option<f32> {
        toi_and_exit(span).map(|(entry, _)| entry)
    }

    #[inline]
    pub fn toi_and_exit(span: Option<(f32, f32)>) -> Option<(f32, f32)> {
        span.filter(|&(_, exit)| exit >= 0.0)
            .map(|(entry, exit)| (entry.max(0.0), exit))
    }
}

#[cfg(test)]
mod tests {
    use super::is_at_rest;
    use crate::Vec3;

    /// The compare agrees with the definition, that the reciprocal isn't finite, on either sign
    /// of the subnormals up to twice 2⁻¹²⁸ and of some larger numbers.
    #[test]
    fn at_rest_is_where_the_reciprocal_is_not_finite() {
        let larger = [f32::MIN_POSITIVE, 1e-30, 1.0, f32::MAX, f32::INFINITY];
        let small = (0..0x0040_0000_u32).map(f32::from_bits);
        for x in small.chain(larger) {
            for x in [x, -x] {
                let reciprocal_is_finite = (1.0 / x).is_finite();
                for vel in [
                    Vec3::new(x, 0.0, 0.0),
                    Vec3::new(0.0, x, 0.0),
                    Vec3::new(0.0, 0.0, x),
                ] {
                    assert_eq!(is_at_rest(vel), !reciprocal_is_finite, "{vel}");
                }
            }
        }
    }
}
