use super::Shape;
use crate::Vec3;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
pub struct Point;

impl Point {
    /// A point's volume, which is 0.
    pub const fn volume(&self) -> f32 {
        0.0
    }

    pub fn at<'a, T: crate::transformation::Transformation3d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Point {
    fn support(&self, _dir: Vec3) -> Vec3 {
        Vec3::ZERO
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Point
    }

    const BASIC: bool = true;
    const BOX: bool = false;
    const SEGMENT: bool = false;
}
