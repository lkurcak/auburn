use super::Shape;
use crate::Vec3;
use crate::sealed::Flag;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A point, at its frame's origin: a bullet too small to have a size, or where a line of sight
/// starts, as a point's cast is a ray: see [rays](crate::cast#rays).
pub struct Point;

impl Point {
    /// A point's volume, which is 0.
    pub const fn volume(&self) -> f32 {
        0.0
    }

    /// This point where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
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

    const BASIC: Flag = Flag(true);
    const BOX: Flag = Flag(false);
    const SEGMENT: Flag = Flag(false);
    const POLYHEDRON: Flag = Flag(false);
    const CAPSULE: Flag = Flag(false);
    const CURVED: Flag = Flag(false);
    const CYLINDER: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
