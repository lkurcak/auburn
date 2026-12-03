use crate::Vec2;
use crate::prelude::*;
use crate::shape::Primitive;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
pub enum Shape2d {
    Point(Point),
    Ball(Ball),
    Box2d(Box2d),
    Segment(Segment),
    Capsule(Capsule),
}

impl Default for Shape2d {
    fn default() -> Self {
        Self::Point(Point)
    }
}

impl Shape2d {
    /// A point, as [`Point`].
    pub const fn point() -> Self {
        Self::Point(Point)
    }

    /// A ball of `radius`, as [`Ball::new`].
    pub const fn ball(radius: f32) -> Self {
        Self::Ball(Ball::new(radius))
    }

    /// A square box of `half_size` each way, as [`Box2d::square`].
    pub const fn square(half_size: f32) -> Self {
        Self::Box2d(Box2d::square(half_size))
    }

    /// A box of `half_size`, as [`Box2d::new`].
    pub const fn box2d(half_size: Vec2) -> Self {
        Self::Box2d(Box2d::new(half_size))
    }

    /// A segment from `a` to `b`, as [`Segment::new`].
    pub const fn segment(a: Vec2, b: Vec2) -> Self {
        Self::Segment(Segment::new(a, b))
    }

    /// A capsule of `radius` around the segment from `a` to `b`, as [`Capsule::new`].
    pub const fn capsule(a: Vec2, b: Vec2, radius: f32) -> Self {
        Self::Capsule(Capsule::new(a, b, radius))
    }

    /// The shape's area.
    pub fn area(&self) -> f32 {
        match self {
            Shape2d::Ball(ball) => ball.area(),
            Shape2d::Box2d(box2d) => box2d.area(),
            Shape2d::Point(point) => point.area(),
            Shape2d::Segment(segment) => segment.area(),
            Shape2d::Capsule(capsule) => capsule.area(),
        }
    }

    pub fn at<'a, T: crate::transformation::Transformation2d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Shape2d {
    fn support(&self, dir: Vec2) -> Vec2 {
        match self {
            Shape2d::Ball(ball) => ball.support(dir),
            Shape2d::Box2d(box2d) => box2d.support(dir),
            Shape2d::Point(point) => point.support(dir),
            Shape2d::Segment(segment) => segment.support(dir),
            Shape2d::Capsule(capsule) => capsule.support(dir),
        }
    }

    /// The variant's shape, so that the queries use its exact formulas.
    fn primitive(&self) -> Primitive<'_> {
        match self {
            Shape2d::Ball(ball) => ball.primitive(),
            Shape2d::Box2d(box2d) => box2d.primitive(),
            Shape2d::Point(point) => point.primitive(),
            Shape2d::Segment(segment) => segment.primitive(),
            Shape2d::Capsule(capsule) => capsule.primitive(),
        }
    }
}
