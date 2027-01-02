//! Fast and simple 2D collision queries for games that do their own movement and physics:
//! whether two shapes overlap, the shortest way out, when and where a moving shape hits
//! another, and [`move_and_slide`](prelude::Collider::move_and_slide), which moves a character
//! up to what is in its way and on along it.
//!
//! auburn2d has no world and runs no simulation. A game calls it from its own update, on the
//! shapes it has, so it fits any game, from a bullet hell to a platformer. Points, balls and
//! boxes that don't turn have a formula for every query, as fast as the one a game would write
//! by hand.
//!
//! [The playground](https://lkurcak.github.io/auburn/) tries each query in the browser, and
//! plays a bullet hell and a platformer on them.
//!
//! # Shapes, and where they are
//!
//! A shape is in its own frame: a [`Point`](prelude::Point) at its origin, a
//! [`Ball`](prelude::Ball) by its radius and a [`Box2d`](prelude::Box2d) by its half size, around
//! it, a [`Segment`](prelude::Segment) by its two ends, a [`Capsule`](prelude::Capsule) by the
//! ends of its segment and its radius, a convex [`Poly2d`](prelude::Poly2d) by its vertices, or
//! a shape of the game's own, which implements [`Shape`](prelude::Shape).
//! [`Shape2d`](prelude::Shape2d) is any of the built-in ones but a polygon.
//!
//! A shape's `at` puts it somewhere, as a [`Collider`](prelude::Collider): at a `Vec2`, or
//! under a [`ScaleTranslate2d`](prelude::ScaleTranslate2d), which scales it too, or a
//! [`Transform2d`](prelude::Transform2d), which turns it as well. A collider borrows the two,
//! so a game keeps its shapes and their places where it likes.
//!
//! ```
//! use auburn2d::prelude::*;
//!
//! // A box 2 wide at x = 3, and the same box turned by 45°, its corners out to 3 ± 1.41.
//! let square = Box2d::square(1.0);
//! let at = Vec2::new(3.0, 0.0);
//! let turned = Transform2d::from_translation(at).with_angle(std::f32::consts::FRAC_PI_4);
//!
//! // A point at x = 4.2 is beyond the box's side, but within the turned box's corner.
//! let point_at = Vec2::new(4.2, 0.0);
//! assert!(!Point.at(&point_at).collides(&square.at(&at)));
//! assert!(Point.at(&point_at).collides(&square.at(&turned)));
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
//! - [`toi_and_exit`](prelude::Collider::toi_and_exit): when it first touches, and when it
//!   comes out the other side, as a bullet through a wall.
//!
//! A cast takes a velocity, and answers in the unit of time it is per, such as seconds: a game
//! passes the velocity it moves at, and compares the time with its step. See [the `cast`
//! module](cast). A ray cast is a point's: see [rays](cast#rays).
//!
//! ```
//! use auburn2d::prelude::*;
//!
//! // A ball of radius 1, and a wall 1 thick whose left side is at x = 1.5.
//! let ball = Ball::new(1.0);
//! let wall = Box2d::new(Vec2::new(0.5, 4.0));
//! let wall_at = Vec2::new(2.0, 0.0);
//!
//! // At x = 1, the ball is 0.5 into the wall, and moving it left by 0.5 parts them.
//! let ball_at = Vec2::new(1.0, 0.0);
//! assert!(ball.at(&ball_at).collides(&wall.at(&wall_at)));
//! let out = ball.at(&ball_at).penetrates(&wall.at(&wall_at));
//! assert_eq!(out, Some(Vec2::new(-0.5, 0.0)));
//!
//! // From x = 0, moving right at 50 a second, it touches the wall after 0.01 s: within this
//! // step, of 1/60 s.
//! let ball_at = Vec2::ZERO;
//! let vel = Vec2::new(50.0, 0.0);
//! let toi = ball.at(&ball_at).toi(&wall.at(&wall_at), vel);
//! assert_eq!(toi, Some(0.01));
//! let dt = 1.0 / 60.0;
//! assert!(toi.is_some_and(|t| t <= dt));
//!
//! // It touches at x = 1.5, where the wall's normal points left, out of the wall.
//! let hit = ball.at(&ball_at).cast(&wall.at(&wall_at), vel).unwrap();
//! assert_eq!((hit.point, hit.normal), (Vec2::new(1.5, 0.0), Vec2::NEG_X));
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
//! The rest is searched, step by step: a cast of a capsule and a box, a polygon, a segment or another
//! capsule, or of a ball and a polygon, and every query of a shape of the game's own, or of a ball or a
//! capsule that bevy's `Transform` stretches by more along one axis than the other.
//!
//! - A cast stops with the two within 1/50,000 of their sizes of touching.
//! - The way out of an overlap is longer than the shortest by less than 1/1000 of it.
//!
//! # Moving a character
//!
//! [`move_and_slide`](prelude::Collider::move_and_slide) moves a collider at a velocity for a
//! step: up to the first obstacle in its way, then on along it, as a character runs along a
//! floor and slides down a wall. It gives how far it moved, the velocity it is left with, and
//! what it hit. [`move_and_collide`](prelude::Collider::move_and_collide) stops at the first
//! obstacle instead, for a game's own moves, as down onto the ground at the edge of a ledge. See
//! [the `slide` module](slide).
//!
//! ```
//! use auburn2d::prelude::*;
//!
//! // A character runs right and falls, onto a floor of two boxes side by side, whose top is
//! // at y = 0, and over the seam between them, at x = 2.
//! let player = Box2d::new(Vec2::new(0.5, 1.0));
//! let tile = Box2d::new(Vec2::new(2.0, 1.0));
//! let floor = [Vec2::new(0.0, -1.0), Vec2::new(4.0, -1.0)];
//! let (mut pos, mut vel) = (Vec2::new(0.0, 1.5), Vec2::new(3.0, 0.0));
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
//! // A second later, it has run 3 and stands on the floor, a skin above it.
//! assert!((pos.x - 3.0).abs() < 1e-4);
//! assert!(pos.y > 1.0 && pos.y < 1.01);
//! assert!(on_floor);
//! ```
//!
//! # Features
//!
//! - `bevy`: bevy's math types in place of glam's, and bevy's `Transform` as a transformation,
//!   as a 2D camera shows it: its scale can stretch and mirror a shape. auburn2d's own shapes and
//!   transformations are bevy `Component`s.
//!
//! The default features take glam's vectors. A game on bevy turns them off, so as not to build
//! glam for nothing. With neither, auburn2d has no vectors, and doesn't build.
//!
//! ```toml
//! auburn2d = { version = "0.7", default-features = false, features = ["bevy"] }
//! ```
//!
//! # Debug builds
//!
//! The queries are generic, so most of their code compiles in the game's crate that calls them, at
//! its own `opt-level`, not at the one it sets for its dependencies. With those at 3 and its own at
//! a debug build's 0, a ray's [`toi`](prelude::Collider::toi) against a box, in a loop of them,
//! takes 67 ns, where a release build takes 2.1. A game with many queries a frame sets its own
//! crate's to 1, where the ray takes 30 ns, and builds auburn2d without debug assertions, where it
//! takes 18: auburn2d forces its queries' parts inline only without them, and with them checks what
//! it is given, such as that a polygon is convex.
//!
//! ```toml
//! [profile.dev]
//! opt-level = 1
//!
//! [profile.dev.package."*"]
//! opt-level = 3
//!
//! [profile.dev.package.auburn2d]
//! debug-assertions = false
//! ```
//!
//! Most of the rest is cargo's incremental compilation, which a debug build takes, and which keeps
//! the queries' parts out of line: with `incremental = false` too, the ray takes 3.6 ns, but each
//! build compiles the game's crate whole.

#![deny(clippy::mod_module_files)]
#![warn(missing_docs)]

// The vectors are glam's or bevy's. glam is `dep:glam`, with no feature of its own, so the default
// features, which alone take it, stand for it. With neither, this is the only error: the crate's
// items are left out, as without vectors each would fail on its own.
#[cfg(not(any(feature = "default", feature = "bevy")))]
compile_error!(
    "auburn2d takes its vectors from glam or bevy: take its default features, or the `bevy` feature"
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
    mod interactions;
    mod rotation2d;
    mod sealed;
    pub mod shape;
    pub mod slide;
    pub mod transformation;

    #[cfg(feature = "bevy")]
    pub use bevy::prelude::Vec2;
    #[cfg(not(feature = "bevy"))]
    pub use glam::Vec2;
    pub use rotation2d::Rotation2d;

    // The point of GJK's simplex nearest to the ray's is found in these.
    #[cfg(feature = "bevy")]
    use bevy::math::DVec2;
    #[cfg(not(feature = "bevy"))]
    use glam::DVec2;

    /// What a game names, in one `use auburn2d::prelude::*;`: the shapes, the transformations,
    /// [`Collider`](crate::prelude::Collider), what the queries give, the traits that a game's own
    /// shapes and transformations implement, and `Vec2` and [`Rotation2d`].
    pub mod prelude {
        pub use crate::cast::CastHit;
        pub use crate::collider::Collider;
        pub use crate::shape::{Ball, Box2d, Capsule, Point, Poly2d, Segment, Shape, Shape2d};
        pub use crate::slide::{Slide, SlideHit};
        pub use crate::transformation::{ScaleTranslate2d, Transform2d, Transformation2d};
        pub use crate::{Rotation2d, Vec2};
    }
}

/// The README's examples, which the doctests run.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
