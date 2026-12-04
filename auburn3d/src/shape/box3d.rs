use crate::Vec3;
use crate::sealed::Flag;

use super::Shape;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A 3D box (cuboid) defined by its half-size (extents).
///
/// The box is centered at the origin of its local frame.
pub struct Box3d {
    pub half_size: Vec3,
}

impl Box3d {
    /// Creates a new `Box3d` from half-extents.
    pub const fn new(half_size: Vec3) -> Self {
        Self { half_size }
    }

    /// Creates a cube `Box3d` with side length `2.0 * half_size`.
    pub const fn cube(half_size: f32) -> Self {
        Self::new(Vec3::new(half_size, half_size, half_size))
    }

    /// The box's volume.
    pub fn volume(&self) -> f32 {
        self.half_size.x * self.half_size.y * self.half_size.z * 8.0
    }

    /// Creates a `Collider` with this shape placed by `transformation`.
    pub fn at<'a, T: crate::transformation::Transformation3d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Box3d {
    fn support(&self, dir: Vec3) -> Vec3 {
        Vec3::new(
            self.half_size.x.copysign(dir.x),
            self.half_size.y.copysign(dir.y),
            self.half_size.z.copysign(dir.z),
        )
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Box3d(self)
    }

    const BASIC: Flag = Flag(true);
    const SEGMENT: Flag = Flag(false);
}
