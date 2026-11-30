use super::Shape;
use crate::Vec2;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
pub struct Point;

impl Point {
    /// A point's area, which is 0.
    pub const fn area(&self) -> f32 {
        0.0
    }

    pub fn at<'a, I: crate::transformation::Transformation2d>(
        &'a self,
        isometry: &'a I,
    ) -> crate::collider::Collider<'a, Self, I> {
        crate::shape::Shape::at(self, isometry)
    }
}

impl Shape for Point {
    fn support(&self, _dir: Vec2) -> Vec2 {
        Vec2::ZERO
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Point
    }
}
