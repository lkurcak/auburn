//! The type of the hidden constants that pick a query's path: [`Shape::BASIC`], [`Shape::BOX`],
//! [`Shape::SEGMENT`], [`Shape::CURVED`] and [`Shape::OWN`], and [`Transformation2d::TURNS`] and
//! [`Transformation2d::STRETCHES`].
//!
//! [`Flag`] is public, as a public trait's constant has to be, but this module isn't, so a game
//! can't name it: not in an `impl`, nor by inference, as `const BASIC: _` is an error (E0121).
//! So a game's own shapes and transformations keep the defaults, which are always right, and only
//! auburn's own set them, which `Form::of` checks in a debug build. A trait has no other way to
//! keep a constant from being overridden.
//!
//! The constants say which path auburn takes, not what a game means, and each fast path since #82
//! has added one, so sealed, they are free to change in any release, as into one set of what a
//! shape can be. Set by a game, a wrong one gave the same answers by a slower path, but `BASIC`
//! on a capsule, which sent its `penetrates` through EPA (#89).
//!
//! A query reads one in an inline `const`, as `if const { S::BASIC.0 }`: rustc leaves the other
//! arm of such an `if` out as it monomorphizes the query, however it builds. Read as
//! `if S::BASIC.0`, a field of a constant, or by a `const fn` called outside a `const`, rustc
//! compiles both arms, and LLVM leaves one out only where it optimizes: unoptimized, as CI
//! builds the randomized suites, each pair's code held the arms it never takes.
//!
//! A game's shape implements the support function, and nothing else:
//!
//! ```
//! use auburn2d::prelude::*;
//!
//! struct Dot;
//!
//! impl Shape for Dot {
//!     fn support(&self, _: Vec2) -> Vec2 {
//!         Vec2::ZERO
//!     }
//! }
//!
//! assert!(Dot.at(&Vec2::ZERO).collides(&Ball::new(1.0).at(&Vec2::ZERO)));
//! ```
//!
//! It can't name the constants' type, which is in this module (E0603):
//!
//! ```compile_fail,E0603
//! # use auburn2d::prelude::*;
//! # struct Dot;
//! impl Shape for Dot {
//! #   fn support(&self, _: Vec2) -> Vec2 {
//! #       Vec2::ZERO
//! #   }
//!     const BASIC: auburn2d::sealed::Flag = <Ball as Shape>::BASIC;
//! }
//! ```
//!
//! nor leave it to inference (E0121):
//!
//! ```compile_fail,E0121
//! # use auburn2d::prelude::*;
//! # struct Dot;
//! impl Shape for Dot {
//! #   fn support(&self, _: Vec2) -> Vec2 {
//! #       Vec2::ZERO
//! #   }
//!     const BASIC: _ = <Ball as Shape>::BASIC;
//! }
//! ```
//!
//! nor, for a transformation, `TURNS` (E0121):
//!
//! ```compile_fail,E0121
//! # use auburn2d::prelude::*;
//! struct At(Vec2);
//!
//! impl Transformation2d for At {
//! #   fn apply_to_origin(&self) -> Vec2 {
//! #       self.0
//! #   }
//! #   fn apply(&self, point: Vec2) -> Vec2 {
//! #       point + self.0
//! #   }
//! #   fn support_direction(&self, dir: Vec2) -> Vec2 {
//! #       dir
//! #   }
//!     const TURNS: _ = <Vec2 as Transformation2d>::TURNS;
//! }
//! ```
//!
//! nor read one, whose field is auburn's (E0616):
//!
//! ```compile_fail,E0616
//! # use auburn2d::prelude::*;
//! let basic: bool = <Ball as Shape>::BASIC.0;
//! ```
//!
//! [`Shape::BASIC`]: crate::shape::Shape::BASIC
//! [`Shape::BOX`]: crate::shape::Shape::BOX
//! [`Shape::SEGMENT`]: crate::shape::Shape::SEGMENT
//! [`Shape::CURVED`]: crate::shape::Shape::CURVED
//! [`Shape::OWN`]: crate::shape::Shape::OWN
//! [`Transformation2d::TURNS`]: crate::transformation::Transformation2d::TURNS
//! [`Transformation2d::STRETCHES`]: crate::transformation::Transformation2d::STRETCHES

/// Whether a shape or a transformation takes a path, read in an inline `const`, as
/// `if const { S::BASIC.0 }`, whose other arm rustc leaves out once it knows the types: see
/// [the module](self).
pub struct Flag(pub(crate) bool);
