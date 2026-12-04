use crate::Vec3;
use crate::sealed::Flag;

use super::Shape;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A ball (sphere) shape defined by a radius.
pub struct Ball {
    pub radius: f32,
}

impl Ball {
    /// Creates a new `Ball` with the given radius.
    pub const fn new(radius: f32) -> Self {
        Self { radius }
    }

    /// The ball's volume.
    pub fn volume(&self) -> f32 {
        (4.0 / 3.0) * std::f32::consts::PI * self.radius * self.radius * self.radius
    }

    /// Creates a `Collider` with this shape placed by `transformation`.
    pub fn at<'a, T: crate::transformation::Transformation3d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Ball {
    fn support(&self, dir: Vec3) -> Vec3 {
        dir.normalize_or_zero() * self.radius
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Ball(self)
    }

    const BASIC: Flag = Flag(true);
    const BOX: Flag = Flag(false);
    const SEGMENT: Flag = Flag(false);
}
