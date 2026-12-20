use super::Shape;
use crate::Vec2;
use crate::sealed::Flag;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A line segment from `a` to `b`, in its own frame: a thin wall, a slope of the ground, a
/// laser beam across a room, or a sword's blade. A ray, as for a line of sight, is a
/// [`Point`](crate::prelude::Point)'s cast: see [rays](crate::cast#rays).
///
/// Its ends are where it is, in its frame: at a `Vec2` of zero, they are where it is in the
/// world, as for a level's walls, and under a [`Transform2d`](crate::prelude::Transform2d) it
/// turns about its frame's origin, as a sword does about the hand that holds it.
///
/// Touching counts, as for every shape. A segment has no width, so a point touches one only
/// where it is on it, and two segments only where they cross or meet, as two points do where
/// they coincide: a ray moving across one, or a segment moving across a parallel one, touches
/// it at one moment, which [`toi`](crate::prelude::Collider::toi) gives.
///
/// # Examples
///
/// ```
/// use auburn2d::prelude::*;
///
/// // A wall from (2, -1) to (2, 1), and a ray from the origin along +x: it hits the wall's
/// // left side at x = 2.
/// let wall = Segment::new(Vec2::new(2.0, -1.0), Vec2::new(2.0, 1.0));
/// let hit = Point.at(&Vec2::ZERO).cast(&wall.at(&Vec2::ZERO), Vec2::X).unwrap();
/// assert_eq!((hit.time, hit.normal, hit.point), (2.0, Vec2::NEG_X, Vec2::new(2.0, 0.0)));
///
/// // A ball of radius 0.5 at (1.75, 1.25) overlaps its top end.
/// let ball = Ball::new(0.5);
/// assert!(ball.at(&Vec2::new(1.75, 1.25)).collides(&wall.at(&Vec2::ZERO)));
/// ```
pub struct Segment {
    /// One end, in the segment's frame.
    pub a: Vec2,
    /// The other end, in the segment's frame.
    pub b: Vec2,
}

impl Segment {
    /// The segment from `a` to `b`.
    pub const fn new(a: Vec2, b: Vec2) -> Self {
        Self { a, b }
    }

    /// A segment's area, which is 0.
    pub const fn area(&self) -> f32 {
        0.0
    }

    /// This segment where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
    pub fn at<'a, T: crate::transformation::Transformation2d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Segment {
    fn support(&self, dir: Vec2) -> Vec2 {
        if (self.b - self.a).dot(dir) > 0.0 {
            self.b
        } else {
            self.a
        }
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Segment(self)
    }

    const BOX: Flag = Flag(false);
    const CURVED: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
