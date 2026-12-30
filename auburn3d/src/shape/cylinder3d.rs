use super::Shape;
use crate::Vec3;
use crate::sealed::Flag;

/// How much of a direction can be across a cylinder's axis for its support point to be the middle of a
/// flat side, for each part along it: a few roundings, by which the rim reaches no further than the
/// middle does but for a rounding of the radius.
const ALONG: f32 = 4.0 * f32::EPSILON;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A solid cylinder: a disk of `radius`, square on to the way from `a` to `b`, carried from the one
/// to the other. A wheel, a barrel, a coin or a pillar: flat at its ends, where a
/// [`Capsule`](crate::prelude::Capsule) is round.
///
/// `a` and `b` are the middles of its two flat sides, where they are in its frame, as a capsule's
/// ends are, so a wheel's axle can lie along any axis. They have to be apart, and debug builds panic
/// where they aren't: a disk alone could face any way. So it has no `Default`, as the other shapes do.
///
/// On a flat face of a [`Box3d`](crate::prelude::Box3d), or of a [`Poly3d`](crate::prelude::Poly3d) that
/// isn't flat itself, as a wheel on a road, it touches as exactly as a ball does, however large the face, by the face's own
/// normal, and in the middle of what of its side or its end is on the face. Leaning by more than 1e-5
/// rad, it touches at one place of a rim: a car whose load goes there is held up by the edge of a tread,
/// so take the place below the wheel's hub for it.
///
/// Anywhere else, as over an edge or a corner, against any other shape, or stretched, a query takes it by
/// its support function, as it does a shape of the game's own, and so
/// [`toi_and_exit`](crate::collider::Collider::toi_and_exit) finds when it leaves. A cast then takes up to 3 µs, where one onto
/// a face takes as long as a capsule's, and hits up to about 2e-5 of the larger shape's size early: by 0.4
/// mm on an edge 20 m long, and by 4 mm on one of 200 m, with its normal off by 0.01 rad and by 0.1.
///
/// [`each_touch`](crate::collider::Collider::each_touch) gives one place alone, which doesn't hold up a
/// barrel that is a body.
///
/// # Examples
///
/// ```
/// use auburn3d::prelude::*;
///
/// // A wheel 0.6 high and 0.2 wide, its axle along x, is let down its strut at 1 a second, from 1
/// // above a road whose top is at y = 0. Beside it, from x = 0.15 on, is a curb 0.1 high.
/// let wheel = Cylinder3d::new(Vec3::new(-0.1, 0.0, 0.0), Vec3::new(0.1, 0.0, 0.0), 0.3);
/// let wheel_at = Vec3::new(0.0, 1.0, 0.0);
/// let down = Vec3::new(0.0, -1.0, 0.0);
/// let road = Box3d::new(Vec3::new(5.0, 0.5, 5.0));
/// let road_at = Vec3::new(0.0, -0.5, 0.0);
/// let curb = Box3d::new(Vec3::new(0.5, 0.05, 5.0));
/// let curb_at = Vec3::new(0.65, 0.05, 0.0);
///
/// // It stands on the road, by the place below its axle, and clears the curb.
/// let hit = wheel.at(&wheel_at).cast(&road.at(&road_at), down).unwrap();
/// assert!((hit.time - 0.7).abs() < 1e-6);
/// assert_eq!((hit.normal, hit.point), (Vec3::Y, Vec3::ZERO));
/// assert_eq!(wheel.at(&wheel_at).toi(&curb.at(&curb_at), down), None);
///
/// // A ball as high as the wheel is as wide as it is high, and would stand on the curb.
/// assert!(Ball::new(0.3).at(&wheel_at).toi(&curb.at(&curb_at), down).is_some());
/// ```
pub struct Cylinder3d {
    /// The middle of one of its flat sides, in the cylinder's frame.
    pub a: Vec3,
    /// The middle of the other, in the cylinder's frame.
    pub b: Vec3,
    /// How far it reaches from the segment between the two, square on to it.
    pub radius: f32,
}

impl Cylinder3d {
    /// The cylinder of `radius` from the middle of one flat side, `a`, to the middle of the other,
    /// `b`.
    pub const fn new(a: Vec3, b: Vec3, radius: f32) -> Self {
        Self { a, b, radius }
    }

    /// The cylinder's volume.
    pub fn volume(&self) -> f32 {
        std::f32::consts::PI * self.radius * self.radius * self.a.distance(self.b)
    }

    /// This cylinder where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
    pub fn at<'a, T: crate::transformation::Transformation3d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }
}

impl Shape for Cylinder3d {
    /// On the rim of the side that `dir` goes towards, furthest across the axis, or that side's middle,
    /// where `dir` is along the axis within a few roundings: any point of the side will do then.
    fn support(&self, dir: Vec3) -> Vec3 {
        let e = self.b - self.a;
        debug_assert!(e != Vec3::ZERO, "a cylinder's ends are apart");
        let axis = e.normalize_or_zero();
        let along = axis.dot(dir);
        let end = if along > 0.0 { self.b } else { self.a };
        // Taken twice, as the first leaves a rounding of `dir` along the axis: where `dir` is nearly
        // along it, that is as long as the rest, and took the rim's point off the flat side by as much
        // as the radius.
        let across = dir - axis * along;
        let across = across - axis * axis.dot(across);
        let length = across.length();
        if length <= ALONG * along.abs() {
            return end;
        }
        end + across * (self.radius / length)
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Cylinder3d(self)
    }

    const BOX: Flag = Flag(false);
    const SEGMENT: Flag = Flag(false);
    const POLYHEDRON: Flag = Flag(false);
    const CAPSULE: Flag = Flag(false);
    // `OWN` stays: but on a flat face, every query takes it by its support function, curved, as a game's
    // own shape.
}
