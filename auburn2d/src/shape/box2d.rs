use crate::Vec2;
use crate::sealed::Flag;

use super::Shape;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A box, from `-half_size` to `half_size` along its frame's axes, around its origin: a crate, a
/// tile, a platform or a wall. With a half size of 0 along one axis, it is a wall of no width, as a
/// [`Segment`](crate::prelude::Segment) is, which stops what comes from either side.
///
/// # Examples
///
/// ```
/// use auburn2d::prelude::*;
///
/// let box2d = Box2d::new(Vec2::new(1.0, 2.0));
/// assert_eq!(box2d.half_size, Vec2::new(1.0, 2.0));
/// ```
pub struct Box2d {
    /// How far it reaches from its center along x and along y: half its width and its height.
    pub half_size: Vec2,
}

impl Box2d {
    /// A box from `-half_size` to `half_size`.
    pub const fn new(half_size: Vec2) -> Self {
        Self { half_size }
    }

    /// A square box that reaches `half_size` from its center each way: `2 * half_size` wide.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// let square = Box2d::square(2.0);
    /// assert_eq!(square.half_size.x, 2.0);
    /// assert_eq!(square.half_size.y, 2.0);
    /// ```
    pub const fn square(half_size: f32) -> Self {
        Self::new(Vec2::new(half_size, half_size))
    }

    /// The box's area.
    pub fn area(&self) -> f32 {
        self.half_size.x * self.half_size.y * 4.0
    }

    /// This box where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
    pub fn at<'a, T: crate::transformation::Transformation2d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Box2d {
    fn support(&self, dir: Vec2) -> Vec2 {
        Vec2::new(
            self.half_size.x.copysign(dir.x),
            self.half_size.y.copysign(dir.y),
        )
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Box2d(self)
    }

    const BASIC: Flag = Flag(true);
    const SEGMENT: Flag = Flag(false);
    const CURVED: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
