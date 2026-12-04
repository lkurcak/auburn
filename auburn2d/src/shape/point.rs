use super::Shape;
use crate::Vec2;
use crate::sealed::Flag;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
pub struct Point;

impl Point {
    /// A point's area, which is 0.
    pub const fn area(&self) -> f32 {
        0.0
    }

    pub fn at<'a, T: crate::transformation::Transformation2d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Point {
    fn support(&self, _dir: Vec2) -> Vec2 {
        Vec2::ZERO
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Point
    }

    const BASIC: Flag = Flag(true);
    const BOX: Flag = Flag(false);
    const SEGMENT: Flag = Flag(false);
}
