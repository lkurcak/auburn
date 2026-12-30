use crate::Vec3;
use crate::sealed::Flag;

use super::Shape;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A ball: the points within `radius` of its frame's origin. A bullet, a boulder, or a
/// character that rolls.
pub struct Ball {
    /// How far it reaches from its center.
    pub radius: f32,
}

impl Ball {
    /// A ball of `radius`.
    pub const fn new(radius: f32) -> Self {
        Self { radius }
    }

    /// The ball's volume.
    pub fn volume(&self) -> f32 {
        (4.0 / 3.0) * std::f32::consts::PI * self.radius * self.radius * self.radius
    }

    /// This ball where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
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
    const POLYHEDRON: Flag = Flag(false);
    const CAPSULE: Flag = Flag(false);
    const CYLINDER: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
