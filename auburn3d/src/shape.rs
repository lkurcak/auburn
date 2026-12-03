use crate::{Vec3, prelude::Collider, transformation::Transformation3d};

mod ball;
mod box3d;
mod capsule;
mod point;
mod segment;

pub use ball::Ball;
pub use box3d::Box3d;
pub use capsule::Capsule;
pub use point::Point;
pub use segment::Segment;

/// A convex shape, in its own frame, that a [`Collider`] puts somewhere.
///
/// A shape of the game's own implements [`support`](Self::support), and every query works with
/// it through that alone. The built-in shapes have exact formulas against each other as well:
/// see [`primitive`](Self::primitive).
pub trait Shape {
    /// The point of the shape furthest along `dir`, in the shape's own frame: any of them where
    /// there are several, as along a box's face. `dir` need not be of unit length.
    fn support(&self, dir: Vec3) -> Vec3;

    /// The built-in shape this is, if it is one: the queries have exact formulas for some pairs
    /// of built-in shapes, and the rest go through the shapes' support functions.
    ///
    /// The default, [`Primitive::Other`], always works. A shape that wraps a built-in one can
    /// hand it out to get its formulas.
    fn primitive(&self) -> Primitive<'_> {
        Primitive::Other
    }

    fn at<'a, T: Transformation3d>(&'a self, transformation: &'a T) -> Collider<'a, Self, T>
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
    Point,
    Ball(&'a Ball),
    Box3d(&'a Box3d),
    Segment(&'a Segment),
    Capsule(&'a Capsule),
    /// Any other shape.
    Other,
}
