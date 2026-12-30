//! The type of the hidden constants that pick a query's path: [`Shape::BASIC`], [`Shape::BOX`],
//! [`Shape::SEGMENT`], [`Shape::POLYHEDRON`], [`Shape::CAPSULE`], [`Shape::CYLINDER`],
//! [`Shape::CURVED`] and
//! [`Shape::OWN`], and [`Transformation3d::TURNS`] and [`Transformation3d::STRETCHES`].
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
//! use auburn3d::prelude::*;
//!
//! struct Dot;
//!
//! impl Shape for Dot {
//!     fn support(&self, _: Vec3) -> Vec3 {
//!         Vec3::ZERO
//!     }
//! }
//!
//! assert!(Dot.at(&Vec3::ZERO).collides(&Ball::new(1.0).at(&Vec3::ZERO)));
//! ```
//!
//! It can't name the constants' type, which is in this module (E0603):
//!
//! ```compile_fail,E0603
//! # use auburn3d::prelude::*;
//! # struct Dot;
//! impl Shape for Dot {
//! #   fn support(&self, _: Vec3) -> Vec3 {
//! #       Vec3::ZERO
//! #   }
//!     const BASIC: auburn3d::sealed::Flag = <Ball as Shape>::BASIC;
//! }
//! ```
//!
//! nor leave it to inference (E0121):
//!
//! ```compile_fail,E0121
//! # use auburn3d::prelude::*;
//! # struct Dot;
//! impl Shape for Dot {
//! #   fn support(&self, _: Vec3) -> Vec3 {
//! #       Vec3::ZERO
//! #   }
//!     const BASIC: _ = <Ball as Shape>::BASIC;
//! }
//! ```
//!
//! nor, for a transformation, `TURNS` (E0121):
//!
//! ```compile_fail,E0121
//! # use auburn3d::prelude::*;
//! struct At(Vec3);
//!
//! impl Transformation3d for At {
//! #   fn apply_to_origin(&self) -> Vec3 {
//! #       self.0
//! #   }
//! #   fn apply(&self, point: Vec3) -> Vec3 {
//! #       point + self.0
//! #   }
//! #   fn support_direction(&self, dir: Vec3) -> Vec3 {
//! #       dir
//! #   }
//!     const TURNS: _ = <Vec3 as Transformation3d>::TURNS;
//! }
//! ```
//!
//! nor read one, whose field is auburn's (E0616):
//!
//! ```compile_fail,E0616
//! # use auburn3d::prelude::*;
//! let basic: bool = <Ball as Shape>::BASIC.0;
//! ```
//!
//! [`Shape::BASIC`]: crate::shape::Shape::BASIC
//! [`Shape::BOX`]: crate::shape::Shape::BOX
//! [`Shape::SEGMENT`]: crate::shape::Shape::SEGMENT
//! [`Shape::POLYHEDRON`]: crate::shape::Shape::POLYHEDRON
//! [`Shape::CAPSULE`]: crate::shape::Shape::CAPSULE
//! [`Shape::CYLINDER`]: crate::shape::Shape::CYLINDER
//! [`Shape::CURVED`]: crate::shape::Shape::CURVED
//! [`Shape::OWN`]: crate::shape::Shape::OWN
//! [`Transformation3d::TURNS`]: crate::transformation::Transformation3d::TURNS
//! [`Transformation3d::STRETCHES`]: crate::transformation::Transformation3d::STRETCHES

/// Whether a shape or a transformation takes a path, read in an inline `const`, as
/// `if const { S::BASIC.0 }`, whose other arm rustc leaves out once it knows the types: see
/// [the module](self).
pub struct Flag(pub(crate) bool);
