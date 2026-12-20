use super::Shape;
use crate::Vec2;
use crate::sealed::Flag;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A ball: the points within `radius` of its frame's origin, a disk. A bullet, a coin, or a
/// character seen from above.
///
/// # Examples
///
/// ```
/// use auburn2d::shape::Ball;
///
/// let ball = Ball::new(1.5);
/// assert_eq!(ball.radius, 1.5);
/// ```
pub struct Ball {
    /// How far it reaches from its center.
    pub radius: f32,
}

impl Ball {
    /// A ball of `radius`.
    pub const fn new(radius: f32) -> Self {
        Self { radius }
    }

    /// The ball's area.
    pub fn area(&self) -> f32 {
        std::f32::consts::PI * self.radius * self.radius
    }

    /// This ball where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// let ball = Ball::new(1.0);
    /// let pos = Vec2::new(5.0, 5.0);
    /// let collider = ball.at(&pos);
    ///
    /// assert_eq!(collider.shape.radius, 1.0);
    /// ```
    pub fn at<'a, T: crate::transformation::Transformation2d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Ball {
    fn support(&self, dir: Vec2) -> Vec2 {
        dir.normalize_or_zero() * self.radius
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Ball(self)
    }

    const BASIC: Flag = Flag(true);
    const BOX: Flag = Flag(false);
    const SEGMENT: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
