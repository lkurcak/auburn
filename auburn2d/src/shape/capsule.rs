use super::Shape;
use crate::Vec2;
use crate::sealed::Flag;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A capsule: the points within `radius` of the segment from `a` to `b`, in its own frame, as a
/// [`Ball`](crate::prelude::Ball) is the points within its radius of its center. A character
/// that runs over the seams of a tiled floor without catching on them, a pill, or a laser beam
/// with a width.
///
/// Its ends are where they are in its frame, as a [`Segment`](crate::prelude::Segment)'s are.
/// One along an axis of its frame, as an upright character's is, casts against boxes turned as
/// it is, and against other such capsules, by the formula of a ball against a box.
///
/// # Examples
///
/// ```
/// use auburn2d::prelude::*;
///
/// // A character 0.8 wide and 2 tall, its feet 1 below its center, falling at 5 a second onto a
/// // floor whose top is at y = 0.
/// let body = Capsule::new(Vec2::new(0.0, -0.6), Vec2::new(0.0, 0.6), 0.4);
/// let floor = Box2d::new(Vec2::new(10.0, 1.0));
/// let floor_at = Vec2::new(0.0, -1.0);
/// let hit = body.at(&Vec2::new(0.0, 2.0)).cast(&floor.at(&floor_at), Vec2::new(0.0, -5.0));
/// let hit = hit.unwrap();
/// assert_eq!((hit.time, hit.normal, hit.point), (0.2, Vec2::Y, Vec2::ZERO));
/// ```
pub struct Capsule {
    /// One end of its segment, in the capsule's frame.
    pub a: Vec2,
    /// The other end of its segment, in the capsule's frame.
    pub b: Vec2,
    /// How far it reaches from its segment.
    pub radius: f32,
}

impl Capsule {
    /// The capsule of `radius` around the segment from `a` to `b`.
    pub const fn new(a: Vec2, b: Vec2, radius: f32) -> Self {
        Self { a, b, radius }
    }

    /// The capsule's area.
    pub fn area(&self) -> f32 {
        let r = self.radius;
        std::f32::consts::PI * r * r + 2.0 * r * self.a.distance(self.b)
    }

    /// This capsule where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
    pub fn at<'a, T: crate::transformation::Transformation2d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Capsule {
    fn support(&self, dir: Vec2) -> Vec2 {
        let end = if (self.b - self.a).dot(dir) > 0.0 {
            self.b
        } else {
            self.a
        };
        end + dir.normalize_or_zero() * self.radius
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Capsule(self)
    }

    const BOX: Flag = Flag(false);
    const SEGMENT: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
