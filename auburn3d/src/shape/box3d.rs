use crate::Vec3;
use crate::sealed::Flag;

use super::Shape;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A box, from `-half_size` to `half_size` along its frame's axes, around its origin: a crate, a
/// wall, a step or a floor. With a half size of 0 along one axis, it is a pane, as of glass, which
/// stops what comes from either side.
pub struct Box3d {
    /// How far it reaches from its center along x, y and z: half its width, height and depth.
    pub half_size: Vec3,
}

impl Box3d {
    /// A box from `-half_size` to `half_size`.
    pub const fn new(half_size: Vec3) -> Self {
        Self { half_size }
    }

    /// A cube that reaches `half_size` from its center each way: `2 * half_size` wide.
    pub const fn cube(half_size: f32) -> Self {
        Self::new(Vec3::new(half_size, half_size, half_size))
    }

    /// The box's volume.
    pub fn volume(&self) -> f32 {
        self.half_size.x * self.half_size.y * self.half_size.z * 8.0
    }

    /// This box where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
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
    const POLYHEDRON: Flag = Flag(false);
    const CAPSULE: Flag = Flag(false);
    const CURVED: Flag = Flag(false);
    const CYLINDER: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
