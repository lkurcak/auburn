//! The shapes, each in its own frame: [`Point`], [`Ball`], [`Box2d`], [`Segment`], [`Capsule`]
//! and [`Poly2d`], and [`Shape2d`], any of them but a polygon. A shape of the game's own
//! implements [`Shape`].

use crate::sealed::Flag;
use crate::{Vec2, prelude::Collider, transformation::Transformation2d};

mod ball;
mod box2d;
mod capsule;
mod point;
mod poly2d;
mod segment;
mod shape2d;

pub use ball::Ball;
pub use box2d::Box2d;
pub use capsule::Capsule;
pub use point::Point;
pub use poly2d::Poly2d;
pub use segment::Segment;
pub use shape2d::Shape2d;

/// A convex shape, in its own frame, that a [`Collider`] puts somewhere.
///
/// A shape of the game's own implements [`support`](Self::support), and every query works with
/// it through that alone. The built-in shapes have exact formulas against each other as well:
/// see [`primitive`](Self::primitive).
pub trait Shape {
    /// The point of the shape furthest along `dir`, in the shape's own frame: any of them where
    /// there are several, as along a box's side. `dir` need not be of unit length.
    fn support(&self, dir: Vec2) -> Vec2;

    /// The built-in shape this is, if it is one: the queries have exact formulas for some pairs
    /// of built-in shapes, and the rest go through the shapes' support functions.
    ///
    /// The default, [`Primitive::Other`], always works. A shape that wraps a built-in one,
    /// as [`Shape2d`] does, can hand it out to get its formulas: a game's enum of shapes of
    /// several kinds, as [`Shape2d`]'s second example makes. Each shape that it hands out takes
    /// its own type's formulas, after a match on what it is.
    fn primitive(&self) -> Primitive<'_> {
        Primitive::Other
    }

    /// Whether the shape is a [`Point`], a [`Ball`] or a [`Box2d`], whose pairs are the hot
    /// path: a query takes two of them by a path of their own, with their formulas alone. Any
    /// other shape keeps `false`, and its pairs go by [`primitive`](Self::primitive). A query
    /// hands two of those shapes that a shape's `primitive` gives to itself first, with colliders
    /// of their own types, so that they take the same path.
    ///
    /// The query picks the path by an `if` on this constant, in an inline `const`, and once it
    /// knows the shapes, rustc leaves out the other arm before LLVM sees it. So the other pairs'
    /// code never reaches the basic pairs', where it moved their loops though they never ran it.
    ///
    /// Sealed: its type, `sealed::Flag`, is one a game can't name, so a game's own shapes keep
    /// the default, which is always right.
    #[doc(hidden)]
    const BASIC: Flag = Flag(false);

    /// Whether the shape can be a box: `false` for those that never are, as a [`Point`], a
    /// [`Ball`], a [`Segment`], a [`Capsule`] and a [`Poly2d`]. Any other shape keeps `true`, as
    /// its [`primitive`](Self::primitive) can be a [`Box2d`].
    ///
    /// A query tests two boxes turned different ways only if both shapes can be boxes, and one
    /// of their transformations can turn them, after an `if` on this constant and
    /// [`Transformation2d::TURNS`]. So rustc leaves the test out of the other pairs' code, which
    /// it moved, though they never ran it.
    ///
    /// Sealed: its type, `sealed::Flag`, is one a game can't name, so a game's own shapes keep
    /// the default, which is always right.
    #[doc(hidden)]
    const BOX: Flag = Flag(true);

    /// Whether the shape can be a segment: `false` for those that never are, as a [`Point`], a
    /// [`Ball`], a [`Box2d`], a [`Capsule`] and a [`Poly2d`]. Any other shape keeps `true`, as its
    /// [`primitive`](Self::primitive) can be a [`Segment`].
    ///
    /// A query takes a box that doesn't turn and a segment along an axis by the formulas of two
    /// boxes, only if one shape can be a box and the other a segment, after an `if` on this
    /// constant and [`BOX`](Self::BOX). So rustc leaves the test out of the other pairs' code,
    /// which it moved, though they never ran it.
    ///
    /// Sealed: its type, `sealed::Flag`, is one a game can't name, so a game's own shapes keep
    /// the default, which is always right.
    #[doc(hidden)]
    const SEGMENT: Flag = Flag(true);

    /// Whether the shape can be curved: `false` for those that never are, as a [`Point`], a
    /// [`Box2d`], a [`Segment`] and a [`Poly2d`], which every transformation leaves a polygon.
    /// Any other shape keeps `true`, as its [`primitive`](Self::primitive) can be a [`Ball`] or a
    /// [`Capsule`], which a transformation can stretch, or none of the built-in shapes.
    ///
    /// A cast through the support functions takes its steps at a curve only where a shape can be
    /// curved with no radius to round it by: one of the game's own, by [`OWN`](Self::OWN), or a
    /// ball or a capsule that its transformation stretches, by [`Transformation2d::STRETCHES`],
    /// after an `if` on the three. So rustc leaves the steps out of every other pair's code,
    /// which never runs them, and a build has a copy of each pair's for every pair of
    /// transformations it casts it under.
    ///
    /// Sealed: its type, `sealed::Flag`, is one a game can't name, so a game's own shapes keep
    /// the default, which is always right.
    #[doc(hidden)]
    const CURVED: Flag = Flag(true);

    /// Whether the shape can be one of the game's own, whose [`primitive`](Self::primitive) is
    /// [`Primitive::Other`]: `false` for the built-in shapes, a [`Shape2d`] too, which is always
    /// one of them. Any other shape keeps `true`, a game's enum of shapes too, though it hands
    /// out a built-in shape every time.
    ///
    /// Such a shape can be curved as it is, where a ball or a capsule is only once its
    /// transformation stretches it: see [`CURVED`](Self::CURVED).
    ///
    /// Sealed: its type, `sealed::Flag`, is one a game can't name, so a game's own shapes keep
    /// the default, which is always right.
    #[doc(hidden)]
    const OWN: Flag = Flag(true);

    /// This shape where `transformation` puts it: a [`Collider`], which borrows both, and which
    /// every query takes. Each built-in shape has it as a method of its own too.
    fn at<'a, T: Transformation2d>(&'a self, transformation: &'a T) -> Collider<'a, Self, T>
    where
        Self: Sized,
    {
        Collider::new(self, transformation)
    }
}

/// What a shape is, for the queries' formulas: see [`Shape::primitive`].
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Primitive<'a> {
    /// A [`Point`].
    Point,
    /// A [`Ball`].
    Ball(&'a Ball),
    /// A [`Box2d`].
    Box2d(&'a Box2d),
    /// A [`Poly2d`].
    Poly2d(&'a Poly2d),
    /// A [`Segment`].
    Segment(&'a Segment),
    /// A [`Capsule`].
    Capsule(&'a Capsule),
    /// Any other shape.
    Other,
}
