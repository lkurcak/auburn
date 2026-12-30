use super::Shape;
use crate::Vec3;
use crate::sealed::Flag;

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A line segment from `a` to `b`, in its own frame: a beam, a pole, a laser across a room, or a
/// sword's blade. A ray, as for a line of sight, is a [`Point`](crate::prelude::Point)'s cast:
/// see [rays](crate::cast#rays).
///
/// Its ends are where it is, in its frame: at a `Vec3` of zero, they are where it is in the
/// world, and under a [`Transform3d`](crate::prelude::Transform3d) it turns about its frame's
/// origin, as a sword does about the hand that holds it.
///
/// Touching counts, as for every shape. A segment has no width, so a point touches one only
/// where it is on it, and two segments only where they cross or meet, as two points do where
/// they coincide: a ray or a segment moving across one touches it at one moment, which
/// [`toi`](crate::prelude::Collider::toi) gives.
///
/// # Examples
///
/// ```
/// use auburn3d::prelude::*;
///
/// // A pole from (2, -1, 0) to (2, 1, 0), and a crate 2 wide that slides along +x towards it,
/// // from x = -1: its face reaches the pole once it has moved by 2.
/// let pole = Segment::new(Vec3::new(2.0, -1.0, 0.0), Vec3::new(2.0, 1.0, 0.0));
/// let crate_box = Box3d::cube(1.0);
/// let hit = crate_box.at(&Vec3::new(-1.0, 0.0, 0.0)).cast(&pole.at(&Vec3::ZERO), Vec3::X);
/// let hit = hit.unwrap();
/// assert_eq!((hit.time, hit.normal, hit.point), (2.0, Vec3::NEG_X, Vec3::new(2.0, 0.0, 0.0)));
///
/// // A ball of radius 0.5 at (1.75, 1.25, 0) overlaps its top end.
/// let ball = Ball::new(0.5);
/// assert!(ball.at(&Vec3::new(1.75, 1.25, 0.0)).collides(&pole.at(&Vec3::ZERO)));
///
/// // A rod along z, moving along -x, crosses it at x = 2.
/// let rod = Segment::new(Vec3::new(0.0, 0.5, -1.0), Vec3::new(0.0, 0.5, 1.0));
/// let toi = rod.at(&Vec3::new(5.0, 0.0, 0.0)).toi(&pole.at(&Vec3::ZERO), Vec3::NEG_X);
/// assert_eq!(toi, Some(3.0));
/// ```
pub struct Segment {
    /// One end, in the segment's frame.
    pub a: Vec3,
    /// The other end, in the segment's frame.
    pub b: Vec3,
}

impl Segment {
    /// The segment from `a` to `b`.
    pub const fn new(a: Vec3, b: Vec3) -> Self {
        Self { a, b }
    }

    /// A segment's volume, which is 0.
    pub const fn volume(&self) -> f32 {
        0.0
    }

    /// This segment where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
    pub fn at<'a, T: crate::transformation::Transformation3d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Segment {
    fn support(&self, dir: Vec3) -> Vec3 {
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
    const POLYHEDRON: Flag = Flag(false);
    const CAPSULE: Flag = Flag(false);
    const CURVED: Flag = Flag(false);
    const CYLINDER: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
