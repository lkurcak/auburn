//! Rigid bodies for a game that steps its own physics: a [`Body`], what an impulse does to it and
//! how it moves through a step, and its [`Contact`]s with what stands still.
//!
//! As the rest of auburn, it has no world and runs no simulation. A game holds its bodies, finds
//! where they touch by the [queries](crate#the-queries), and calls these from its own step:
//!
//! 1. push the body, by its weight and whatever else acts on it;
//! 2. make a [`Contact`] of each place where it touches, and [`solve`](Contact::solve) them all, a
//!    few rounds, as each changes what the others have to do;
//! 3. [`advance`](Body::advance) it, and move it out of what it sank into, by [`unsink`].
//!
//! Lengths are in meters, masses in kilograms and times in seconds, in `f64`.
//!
//! ```
//! use auburn3d::DVec3;
//! use auburn3d::dynamics::{Body, Contact, unsink};
//! use auburn3d::prelude::*;
//!
//! // A crate, half a meter each way from its middle, dropped onto a floor whose top is at y = 0.
//! let half = 0.5;
//! let mut body = Body::block(10.0, DVec3::splat(half));
//! body.pos.y = 2.0;
//! let floor = Box3d::new(Vec3::new(10.0, 1.0, 10.0));
//! let floor_at = Vec3::new(0.0, -1.0, 0.0);
//!
//! let dt = 1.0 / 240.0;
//! for _ in 0..480 {
//!     body.vel.y -= 9.81 * dt;
//!
//!     // Each corner that is in the floor touches it, where the shortest way out of it leads.
//!     let mut contacts = Vec::new();
//!     for corner in 0..8 {
//!         let side = |bit: i32| if corner & bit == 0 { -half } else { half };
//!         let corner = body.point(DVec3::new(side(1), side(2), side(4)));
//!         if let Some(out) = Point.at(&corner.as_vec3()).penetrates(&floor.at(&floor_at)) {
//!             let (out, depth) = (out.as_dvec3(), f64::from(out.length()));
//!             if depth > 0.0 {
//!                 contacts.push(Contact::new(corner + out, out / depth, depth, 0.8));
//!             }
//!         }
//!     }
//!     for _ in 0..8 {
//!         for contact in &mut contacts {
//!             contact.solve(&mut body);
//!         }
//!     }
//!     body.advance(dt, |_| DVec3::ZERO);
//!     unsink(&mut body, &contacts);
//! }
//!
//! // Two seconds later, it lies on the floor.
//! assert!((body.pos.y - half).abs() < 0.01);
//! assert!(body.vel.length() < 0.1);
//! ```
//!
//! # The same on every machine
//!
//! A sine or a power from the platform's math library differs between machines, so nothing in this
//! module takes one: what it needs is from the `libm` crate, the same code everywhere. So a game
//! that keeps to that too can replay a run elsewhere, to the bit. The queries don't promise it yet:
//! some take the platform's.

mod body;
mod contact;

pub use body::Body;
pub use contact::{Contact, hold, unsink};

use crate::{DQuat, DVec3};

/// The turn by a rotation vector: about its direction, by its length in radians. It is
/// `DQuat::from_scaled_axis`, [the same on every machine](self#the-same-on-every-machine).
pub fn turn_by(rotation: DVec3) -> DQuat {
    let angle = rotation.length();
    // Below this the sine is the angle, to the last bit.
    if angle < 1e-8 {
        let half = 0.5 * rotation;
        return DQuat::from_xyzw(half.x, half.y, half.z, 1.0).normalize();
    }
    let half = 0.5 * angle;
    let axis = rotation * (libm::sin(half) / angle);
    DQuat::from_xyzw(axis.x, axis.y, axis.z, libm::cos(half))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarter_turn_about_y_takes_ahead_to_the_left() {
        let turned = turn_by(DVec3::Y * std::f64::consts::FRAC_PI_2) * DVec3::NEG_Z;
        assert!((turned - DVec3::NEG_X).length() < 1e-12);
    }

    #[test]
    fn a_tiny_turn_is_still_a_turn() {
        let turn = turn_by(DVec3::new(1e-10, 0.0, 0.0));
        assert!((turn.length() - 1.0).abs() < 1e-15);
        assert!((turn.x - 0.5e-10).abs() < 1e-20);
    }
}
