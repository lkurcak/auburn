//! Fast and simple 3D collision queries for games that do their own movement and physics: whether
//! two shapes overlap, the shortest way out, and when and where a moving shape hits another.
//!
//! auburn3d has no world and runs no simulation. A game calls it from its own update, on the shapes
//! it has, so it fits any game. Points, balls and boxes that don't turn have a formula for every
//! query, as fast as the one a game would write by hand.
//!
//! # Shapes, and where they are
//!
//! A shape is in its own frame: a [`Point`](prelude::Point) at its origin, a
//! [`Ball`](prelude::Ball) by its radius and a [`Box3d`](prelude::Box3d) by its half size, around
//! it, a [`Segment`](prelude::Segment) by its two ends, a [`Capsule`](prelude::Capsule) by the
//! ends of its segment and its radius, or a shape of the game's own, which implements
//! [`Shape`](prelude::Shape).
//!
//! A shape's `at` puts it somewhere, as a [`Collider`](prelude::Collider): at a `Vec3`, or under a
//! [`ScaleTranslate3d`](prelude::ScaleTranslate3d), which scales it too, or a
//! [`Transform3d`](prelude::Transform3d), which turns it as well. A collider borrows the two, so a
//! game keeps its shapes and their places where it likes.
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A cube 2 wide at x = 3, and the same cube turned by 45° about z, its edges out to 3 ± 1.41.
//! let cube = Box3d::cube(1.0);
//! let at = Vec3::new(3.0, 0.0, 0.0);
//! let turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4);
//! let turned = Transform3d::from_translation(at).with_rotation(turn);
//!
//! // A point at x = 4.2 is beyond the cube's face, but within the turned cube's edge.
//! let point_at = Vec3::new(4.2, 0.0, 0.0);
//! assert!(!Point.at(&point_at).collides(&cube.at(&at)));
//! assert!(Point.at(&point_at).collides(&cube.at(&turned)));
//! ```
//!
//! # The queries
//!
//! Each query is a method of a collider, and takes another:
//!
//! - [`collides`](prelude::Collider::collides): whether they overlap. Touching counts.
//! - [`penetrates`](prelude::Collider::penetrates): the shortest move that parts them.
//! - [`toi`](prelude::Collider::toi), the time of impact: when one, moving at a velocity, first
//!   touches the other.
//! - [`cast`](prelude::Collider::cast): when, and how: the contact's normal, and a point.
//! - [`toi_and_exit`](prelude::Collider::toi_and_exit): when it first touches, and when it comes
//!   out the other side, as a bullet through a wall.
//!
//! A cast takes a velocity, and answers in the unit of time it is per, such as seconds: a game
//! passes the velocity it moves at, and compares the time with its step. See [the `cast`
//! module](cast). A ray cast is a point's: see [rays](cast#rays).
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A ball of radius 1, and a wall 1 thick whose left face is at x = 1.5.
//! let ball = Ball::new(1.0);
//! let wall = Box3d::new(Vec3::new(0.5, 4.0, 4.0));
//! let wall_at = Vec3::new(2.0, 0.0, 0.0);
//!
//! // At x = 1, the ball is 0.5 into the wall, and moving it left by 0.5 parts them.
//! let ball_at = Vec3::new(1.0, 0.0, 0.0);
//! assert!(ball.at(&ball_at).collides(&wall.at(&wall_at)));
//! let out = ball.at(&ball_at).penetrates(&wall.at(&wall_at));
//! assert_eq!(out, Some(Vec3::new(-0.5, 0.0, 0.0)));
//!
//! // From x = 0, moving right at 50 a second, it touches the wall after 0.01 s: within this
//! // step, of 1/60 s.
//! let ball_at = Vec3::ZERO;
//! let vel = Vec3::new(50.0, 0.0, 0.0);
//! let toi = ball.at(&ball_at).toi(&wall.at(&wall_at), vel);
//! assert_eq!(toi, Some(0.01));
//! let dt = 1.0 / 60.0;
//! assert!(toi.is_some_and(|t| t <= dt));
//!
//! // It touches at x = 1.5, where the wall's normal points left, out of the wall.
//! let hit = ball.at(&ball_at).cast(&wall.at(&wall_at), vel).unwrap();
//! assert_eq!((hit.point, hit.normal), (Vec3::new(1.5, 0.0, 0.0), Vec3::NEG_X));
//!
//! // Going on through, it is out the other side after 0.07 s, once it has moved by 3.5.
//! let (entry, exit) = ball.at(&ball_at).toi_and_exit(&wall.at(&wall_at), vel).unwrap();
//! assert_eq!((entry, exit), (0.01, 0.07));
//! ```
//!
//! # Features
//!
//! - `bevy`: bevy's math types in place of glam's, and bevy's `Transform` as a transformation: its
//!   scale can stretch and mirror a shape.

#![deny(clippy::mod_module_files)]

mod algorithm;
pub mod cast;
mod collider;
mod interactions;
mod sealed;
pub mod shape;
pub mod transformation;

#[cfg(feature = "bevy")]
pub use bevy::prelude::{Quat, Vec3};
#[cfg(not(feature = "bevy"))]
pub use glam::{Quat, Vec3};

#[cfg(feature = "bevy")]
use bevy::prelude::{Mat3, Vec2, Vec3Swizzles};
#[cfg(not(feature = "bevy"))]
use glam::{Mat3, Vec2, Vec3Swizzles};

pub mod prelude {
    pub use crate::cast::CastHit;
    pub use crate::collider::Collider;
    pub use crate::shape::{Ball, Box3d, Capsule, Point, Segment, Shape};
    pub use crate::transformation::{ScaleTranslate3d, Transform3d, Transformation3d};
    pub use crate::{Quat, Vec3};
}

/// The README's examples, which the doctests run.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
