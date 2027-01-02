//! Fast and simple 3D collision queries for games that do their own movement and physics: whether
//! two shapes overlap, the shortest way out, when and where a moving shape hits another, and
//! [`move_and_slide`](prelude::Collider::move_and_slide), which moves a character up to what is in
//! its way and on along it.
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
//! ends of its segment and its radius, a [`Cylinder3d`](prelude::Cylinder3d) by the middles of its flat
//! sides and its radius, a convex [`Poly3d`](prelude::Poly3d) by the points it is the hull of, or a
//! shape of the game's own, which implements [`Shape`](prelude::Shape).
//! [`Shape3d`](prelude::Shape3d) is any of the built-in ones but a cylinder and a polyhedron.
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
//! - [`each_touch`](prelude::Collider::each_touch): every place where they touch, or nearly, for
//!   what one bears of the other.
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
//! A collider's [`bounding_box`](prelude::Collider::bounding_box) is the box along the axes
//! that holds it. auburn has no broad phase, so a game with many shapes keeps their boxes in a
//! grid of cells, or whatever suits it, and queries only the pairs whose boxes overlap.
//!
//! # How exact an answer is
//!
//! Most pairs of the built-in shapes have formulas, which are exact to a few roundings of an `f32`,
//! of the shapes' sizes and of how far from the origin they are: about a millionth of the size near
//! it, and about a thousandth of a unit 10,000 units away.
//!
//! The other pairs are searched, step by step: those of a [`Cylinder3d`](prelude::Cylinder3d), but
//! for its landing on a flat face, of two [`Poly3d`](prelude::Poly3d)s of many edges, of a flat one,
//! of a shape of the game's own, and of a ball or a capsule that bevy's `Transform` stretches by more
//! along one axis than another.
//!
//! - A cast stops with the two within 1/50,000 of their sizes of touching.
//! - The way out of an overlap is longer than the shortest by less than 1/10,000 of it, 99 times in
//!   100. Where a round shape is deep in another, and nearly as deep along many directions, it can be
//!   longer by up to 2%.
//!
//! # Moving a character
//!
//! [`move_and_slide`](prelude::Collider::move_and_slide) moves a collider at a velocity for a
//! step: up to the first obstacle in its way, then on along it, as a character walks along a
//! floor and slides along a wall, and along the crease where two meet. It gives how far it moved,
//! the velocity it is left with, and what it hit.
//! [`move_and_collide`](prelude::Collider::move_and_collide) stops at the first obstacle instead,
//! for a game's own moves, as down onto the ground at the edge of a ledge. See
//! [the `slide` module](slide).
//!
//! ```
//! use auburn3d::prelude::*;
//!
//! // A character 1.8 tall walks along +x and falls, onto a floor of two boxes side by side,
//! // whose top is at y = 0, and over the seam between them, at x = 2.
//! let player = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
//! let tile = Box3d::new(Vec3::new(2.0, 1.0, 2.0));
//! let floor = [Vec3::new(0.0, -1.0, 0.0), Vec3::new(4.0, -1.0, 0.0)];
//! let (mut pos, mut vel) = (Vec3::new(0.0, 1.5, 0.0), Vec3::new(3.0, 0.0, 0.0));
//! let mut on_floor = false;
//! let dt = 1.0 / 60.0;
//! for _ in 0..60 {
//!     vel.y -= 20.0 * dt;
//!     let obstacles = floor.iter().map(|at| tile.at(at));
//!     let slide = player.at(&pos).move_and_slide(obstacles, vel, dt);
//!     pos += slide.moved;
//!     // Keeping what of `vel` is left, it stops falling once it lands.
//!     vel = slide.vel;
//!     // It is on the floor if something below it stopped it.
//!     on_floor = slide.hits().iter().any(|hit| hit.normal.y > 0.7);
//! }
//! // A second later, it has walked 3 and stands on the floor, a skin above it.
//! assert!((pos.x - 3.0).abs() < 1e-4);
//! assert!(pos.y > 0.9 && pos.y < 0.91);
//! assert!(on_floor);
//! ```
//!
//! # Rigid bodies
//!
//! The [`dynamics`] module has a rigid body, what an impulse does to it, its contacts with what
//! stands still and with other bodies, and joints between bodies, with motors, for a game that
//! steps its own physics.
//!
//! # The same on every machine
//!
//! Asked the same, every query and all of [`dynamics`] answer the same to the bit, on x86-64, on ARM
//! and on the web, whatever the system, in a debug build and in a release build. So a game can replay
//! a run on another machine from what its player did, if it keeps to that too:
//!
//! - It takes its sines, powers and the like from the `libm` crate, as `f32::sin` and even `powi` are
//!   each machine's own. So is what glam makes of them, as `Quat::from_rotation_y`, unless its `libm`
//!   feature is on. [`dynamics::turn_by`] is a turn about an axis.
//! - It keeps its turns as `DQuat`s, and hands them to a query by `as_quat`: glam adds up the product
//!   of two `Quat`s, and the length of one, in an order that not every processor shares, and bevy's
//!   version of glam rounds less often on some as it turns a `Vec3` by a `Quat`. A transformation of
//!   the game's own can turn it by `Mat3::from_quat`.
//! - It leaves glam's `fast-math` feature off, which rounds less often on some processors.
//! - It keeps with a run which version of auburn3d it was made with: another can answer otherwise, by
//!   a rounding.
//!
//! ```
//! use auburn3d::dynamics::turn_by;
//! use auburn3d::{DVec3, prelude::*};
//!
//! // A ramp, tilted by 0.25 rad about z, the same turn everywhere.
//! let turn = turn_by(DVec3::Z * 0.25);
//! let ramp_at = Transform3d::from_rotation(turn.as_quat());
//! let ramp = Box3d::new(Vec3::new(4.0, 0.5, 2.0));
//! let ball_at = Vec3::new(1.0, 3.0, 0.0);
//! let hit = Ball::new(0.5).at(&ball_at).cast(&ramp.at(&ramp_at), Vec3::NEG_Y).unwrap();
//! // Not nearly: every bit of it.
//! assert_eq!(hit.time, 1.712573);
//! ```
//!
//! # Features
//!
//! - `bevy`: bevy's math types in place of glam's, and bevy's `Transform` as a transformation: its
//!   scale can stretch and mirror a shape. auburn3d's own shapes and transformations are bevy
//!   `Component`s.
//!
//! The default features take glam's vectors. A game on bevy turns them off, so as not to build
//! glam for nothing. With neither, auburn3d has no vectors, and doesn't build.
//!
//! ```toml
//! auburn3d = { version = "0.7", default-features = false, features = ["bevy"] }
//! ```
//!
//! # Debug builds
//!
//! The queries are generic, so most of their code compiles in the game's crate that calls them, at
//! its own `opt-level`, not at the one it sets for its dependencies. With those at 3 and its own at
//! a debug build's 0, a ray's [`toi`](prelude::Collider::toi) against a box, in a loop of them,
//! takes 87 ns, where a release build takes 3.2. A game with many queries a frame sets its own
//! crate's to 1, where the ray takes 26 ns, and builds auburn3d without debug assertions, where it
//! takes 12: auburn3d forces its queries' parts inline only without them, and with them checks what
//! it is given, such as that a polyhedron's points are finite.
//!
//! ```toml
//! [profile.dev]
//! opt-level = 1
//!
//! [profile.dev.package."*"]
//! opt-level = 3
//!
//! [profile.dev.package.auburn3d]
//! debug-assertions = false
//! ```
//!
//! Most of the rest is cargo's incremental compilation, which a debug build takes, and which keeps
//! the queries' parts out of line: with `incremental = false` too, the ray takes 3.7 ns, but each
//! build compiles the game's crate whole.

#![deny(clippy::mod_module_files)]
#![warn(missing_docs)]
// What answers differently from machine to machine: `clippy.toml` lists it.
#![warn(clippy::disallowed_methods)]

// The vectors are glam's or bevy's. glam is `dep:glam`, with no feature of its own, so the default
// features, which alone take it, stand for it. With neither, this is the only error: the crate's
// items are left out, as without vectors each would fail on its own.
#[cfg(not(any(feature = "default", feature = "bevy")))]
compile_error!(
    "auburn3d takes its vectors from glam or bevy: take its default features, or the `bevy` feature"
);

// With both, as `--all-features` has it, the vectors are bevy's, and glam is there unused: said
// here, or cargo warns of it.
#[cfg(all(feature = "default", feature = "bevy"))]
use glam as _;

/// Each item, if the crate has vectors.
macro_rules! with_vectors {
    ($($item:item)*) => {
        $(#[cfg(any(feature = "default", feature = "bevy"))] $item)*
    };
}

with_vectors! {
    mod algorithm;
    pub mod cast;
    mod collider;
    pub mod dynamics;
    mod interactions;
    mod sealed;
    pub mod shape;
    pub mod slide;
    pub mod touch;
    pub mod transformation;

    #[cfg(feature = "bevy")]
    pub use bevy::prelude::{Quat, Vec3};
    #[cfg(not(feature = "bevy"))]
    pub use glam::{Quat, Vec3};

    #[cfg(feature = "bevy")]
    use bevy::prelude::{Mat3, Vec2, Vec3Swizzles};
    #[cfg(not(feature = "bevy"))]
    use glam::{Mat3, Vec2, Vec3Swizzles};

    // A joint's impulses, along every direction at once.
    #[cfg(feature = "bevy")]
    use bevy::math::DMat3;
    #[cfg(not(feature = "bevy"))]
    use glam::DMat3;

    // A capsule's sweep against a turned box takes the box's edges and corners four at a time, and
    // turns and their products are worked out four parts at once.
    #[cfg(feature = "bevy")]
    use bevy::math::{Vec3A, Vec4, Vec4Swizzles};
    #[cfg(not(feature = "bevy"))]
    use glam::{Vec3A, Vec4, Vec4Swizzles};

    // The rigid bodies' vectors, and those a polyhedron's hull is found in.
    #[cfg(feature = "bevy")]
    pub use bevy::math::{DQuat, DVec3};
    #[cfg(not(feature = "bevy"))]
    pub use glam::{DQuat, DVec3};

    /// What a game names, in one `use auburn3d::prelude::*;`: the shapes, the transformations,
    /// [`Collider`](crate::prelude::Collider), what the queries give, the traits that a game's own
    /// shapes and transformations implement, and `Vec3` and `Quat`.
    pub mod prelude {
        pub use crate::cast::CastHit;
        pub use crate::collider::Collider;
        pub use crate::shape::{
            Ball, Box3d, Capsule, Cylinder3d, Point, Poly3d, Segment, Shape, Shape3d,
        };
        pub use crate::slide::{Slide, SlideHit};
        pub use crate::touch::Touch;
        pub use crate::transformation::{ScaleTranslate3d, Transform3d, Transformation3d};
        pub use crate::{Quat, Vec3};
    }
}

/// The README's examples, which the doctests run.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
