//! Rigid bodies for a game that steps its own physics: a [`Body`], what an impulse does to it and
//! how it moves through a step, its [`Contact`]s with what stands still and with other bodies, and the
//! [`Joint`]s that hold it to others.
//!
//! As the rest of auburn, it has no world and runs no simulation. A game holds its bodies, finds
//! where they touch by the [queries](crate#the-queries), and calls these from its own step:
//!
//! 1. push the body, by its weight and whatever else acts on it;
//! 2. make a [`Contact`] of each place where it touches, and a [`Hold`] of each joint, and
//!    [`solve`](Contact::solve) them all, a few rounds, as each changes what the others have to do;
//! 3. move it out of what it sank into, by [`unsink`], and [`advance`](Body::advance) it.
//!
//! Where bodies touch each other, their contact is [solved between](Contact::solve_between) them. A body
//! held by joints, or on another body, comes out of what it sank into by its contacts, made
//! [`easing_out`](Contact::easing_out), and not by [`unsink`]. One contact lets a limb that lies along
//! another roll about it, and jumps from end to end as they turn: make one of each place that bears.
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
//!     unsink(&mut body, &contacts);
//!     body.advance(dt);
//! }
//!
//! // Two seconds later, it lies on the floor.
//! assert!((body.pos.y - half).abs() < 0.01);
//! assert!(body.vel.length() < 0.1);
//! ```
//!
//! # Joints
//!
//! A [`Joint`] is a ball joint or a hinge, with or without limits to how far it turns. What stands
//! still, as a door's frame, is a [`Body::unmoved`].
//!
//! ```
//! use auburn3d::dynamics::{Body, Joint};
//! use auburn3d::{DQuat, DVec3};
//!
//! // A rod 1 m long hangs by its upper end from a hinge along z, which lets it turn by up to 1 rad
//! // either way, and is thrown to the side.
//! let mut hook = Body::unmoved(DVec3::new(0.0, 2.0, 0.0), DQuat::IDENTITY);
//! let mut rod = Body::capsule(1.0, 0.48, 0.02);
//! rod.pos = DVec3::new(0.0, 1.5, 0.0);
//! rod.spin = DVec3::Z * 9.0;
//! rod.vel = DVec3::X * 4.5;
//! let hinge = Joint::hinge_within(DVec3::ZERO, DVec3::Y * 0.5, DVec3::Z, -1.0, 1.0);
//!
//! let dt = 1.0 / 240.0;
//! let mut furthest: f64 = 0.0;
//! for _ in 0..480 {
//!     rod.vel.y -= 9.81 * dt;
//!     let mut hold = hinge.hold(&hook, &rod, dt);
//!     for _ in 0..8 {
//!         hold.solve(&mut hook, &mut rod);
//!     }
//!     rod.advance(dt);
//!     furthest = furthest.max(hinge.angle(&hook, &rod));
//! }
//!
//! // It swung as far as the hinge lets it, and still hangs from the hook.
//! assert!((furthest - 1.0).abs() < 0.01);
//! let [hook_at, rod_at] = hinge.places(&hook, &rod);
//! assert!((rod_at - hook_at).length() < 1e-3);
//! ```
//!
//! # Motors
//!
//! A [`Motor`] turns a joint to where it is told, by no more torque than it has, as a muscle or a servo:
//! [`Hold::towards`]. What it stands by, as a figure on its legs, starts each step from what the last one
//! pushed, by [`Hold::start`] and [`Contact::start`], or it creeps.
//!
//! ```
//! use auburn3d::dynamics::{Body, Joint, Kept, Motor, turn_by};
//! use auburn3d::{DQuat, DVec3};
//!
//! // A forearm of 1.5 kg hangs by the elbow, and a muscle bends it to a right angle and holds it there.
//! let mut upper = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
//! let mut fore = Body::capsule(1.5, 0.12, 0.04);
//! fore.pos = DVec3::Y * -0.16;
//! let elbow = Joint::hinge_within(DVec3::ZERO, DVec3::Y * 0.16, DVec3::X, 0.0, 2.6);
//! let muscle = Motor { stiffness: 80.0, damping: 6.0, most: 60.0 };
//! let bent = turn_by(DVec3::X * 1.57);
//!
//! let dt = 1.0 / 240.0;
//! let mut kept = Kept::default();
//! for _ in 0..480 {
//!     fore.vel.y -= 9.81 * dt;
//!     let mut hold = elbow.hold(&upper, &fore, dt).towards(bent, muscle);
//!     hold.start(&kept, &mut upper, &mut fore);
//!     for _ in 0..8 {
//!         hold.solve(&mut upper, &mut fore);
//!     }
//!     kept = hold.kept();
//!     fore.advance(dt);
//! }
//!
//! // It holds the forearm's weight, and gives by that over its stiffness, as a spring does.
//! let sags = 1.5 * 9.81 * 0.16 / 80.0;
//! assert!((elbow.angle(&upper, &fore) - (1.57 - sags)).abs() < 1e-3);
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
mod joint;

pub use body::Body;
pub use contact::{Contact, friction, unsink};
pub use joint::{Hold, Joint, Kept, Motor};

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

    /// A block thrown onto a floor tumbles, slides and comes to rest, to the same bits everywhere:
    /// the module's promise. A change to the physics changes the number, on purpose. Another
    /// machine or feature giving another, with no change, is a bug.
    #[test]
    fn a_run_is_the_same_on_every_machine() {
        let half = DVec3::new(0.3, 0.2, 0.5);
        let mut body = Body::block(12.0, half);
        body.pos.y = 1.5;
        body.vel = DVec3::new(3.0, 0.0, -1.0);
        body.spin = DVec3::new(2.0, 5.0, -3.0);
        let dt = 1.0 / 240.0;
        let mut bits: u64 = 0;
        for _ in 0..960 {
            body.vel.y -= 9.81 * dt;
            let mut contacts = Vec::new();
            for corner in 0..8 {
                let side = |bit: i32| if corner & bit == 0 { -1.0 } else { 1.0 };
                let corner = body.point(half * DVec3::new(side(1), side(2), side(4)));
                if corner.y < 0.0 {
                    let at = DVec3::new(corner.x, 0.0, corner.z);
                    contacts.push(Contact::new(at, DVec3::Y, -corner.y, 0.4));
                }
            }
            for _ in 0..8 {
                for contact in &mut contacts {
                    contact.solve(&mut body);
                }
            }
            unsink(&mut body, &contacts);
            body.advance(dt);
            for of in [body.pos, body.vel, body.spin] {
                for x in of.to_array() {
                    bits = (bits ^ x.to_bits()).wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
        // It lies on a side of its own.
        assert!(body.pos.y > 0.19 && body.pos.y < 0.51, "{}", body.pos.y);
        assert!(body.vel.length() < 0.1, "{}", body.vel);
        assert_eq!(bits, 0xb700_8c45_4a57_974e, "{bits:#x}");
    }

    #[test]
    fn a_tiny_turn_is_still_a_turn() {
        let turn = turn_by(DVec3::new(1e-10, 0.0, 0.0));
        assert!((turn.length() - 1.0).abs() < 1e-15);
        assert!((turn.x - 0.5e-10).abs() < 1e-20);
    }
}
