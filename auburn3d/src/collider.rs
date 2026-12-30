use crate::Vec3;

use crate::cast::CastHit;
use crate::touch::Touch;
use crate::{shape::Shape, transformation::Transformation3d};

#[derive(Debug)]
/// A shape where a transformation puts it: what every query takes, of itself and another. A
/// shape's `at` makes one, as `ball.at(&pos)` does.
///
/// It borrows the shape and the transformation, so a game keeps both where it likes, as a
/// level's walls in one list and their places in another, and makes a collider for each query.
///
/// # Examples
///
/// ```
/// use auburn3d::prelude::*;
///
/// // A ball of radius 1 at x = 10, and the same ball made twice as large.
/// let ball = Ball::new(1.0);
/// let at = Vec3::new(10.0, 0.0, 0.0);
/// assert_eq!(ball.at(&at).support(Vec3::X), Vec3::new(11.0, 0.0, 0.0));
/// let larger = ScaleTranslate3d::new(at, 2.0);
/// assert_eq!(ball.at(&larger).support(Vec3::X), Vec3::new(12.0, 0.0, 0.0));
///
/// // A point at x = 11.5 is outside the ball, but inside the larger one.
/// let point_at = Vec3::new(11.5, 0.0, 0.0);
/// assert!(!Point.at(&point_at).collides(&ball.at(&at)));
/// assert!(Point.at(&point_at).collides(&ball.at(&larger)));
/// ```
pub struct Collider<'a, S: Shape, T: Transformation3d> {
    /// The shape, in its own frame.
    pub shape: &'a S,
    /// What puts the shape in the world.
    pub transformation: &'a T,
}

impl<S: Shape, T: Transformation3d> Clone for Collider<'_, S, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Shape, T: Transformation3d> Copy for Collider<'_, S, T> {}

impl<'a, S: Shape, T: Transformation3d> Collider<'a, S, T> {
    /// `shape` where `transformation` puts it, as `shape.at(transformation)` does. It is a
    /// `const fn`, for a collider in a `const` or a `static`.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // A level's floor, 20 by 20, whose top is at y = 0.
    /// static FLOOR: Collider<Box3d, Vec3> =
    ///     Collider::new(&Box3d::new(Vec3::new(10.0, 1.0, 10.0)), &Vec3::new(0.0, -1.0, 0.0));
    ///
    /// assert!(Point.at(&Vec3::new(3.0, -0.5, 2.0)).collides(&FLOOR));
    /// ```
    pub const fn new(shape: &'a S, transformation: &'a T) -> Self {
        Self {
            shape,
            transformation,
        }
    }

    /// The point of this collider furthest along `dir`, in the world: its shape's
    /// [`support`](Shape::support), moved by its transformation.
    pub fn support(&self, dir: Vec3) -> Vec3 {
        let local_dir = self.transformation.support_direction(dir);
        let local_support = self.shape.support(local_dir);
        self.transformation.apply(local_support)
    }

    /// The smallest box along the world's axes that holds this collider: its least corner and
    /// its greatest, as a game's own grid of cells takes them, to query only the shapes near
    /// each other.
    ///
    /// Each built-in shape has a formula of its own, exact under any of the crate's
    /// transformations: a ball's center less and plus its radius, a turned box's corners, a
    /// segment's or a polyhedron's vertices, a capsule's ends, widened by its radius, and a
    /// cylinder's, each by how far its flat side reaches. A ball that a bevy `Transform` stretches
    /// is an ellipsoid, and its box reaches as far as its surface. A shape of the game's own, or one
    /// under a transformation of the game's own, takes it from its support function, as far as that
    /// reaches along each way of each axis.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    /// use std::f32::consts::{FRAC_PI_4, SQRT_2};
    ///
    /// // An upright capsule 2 tall and 1 wide, at (3, 1, -2).
    /// let body = Capsule::new(Vec3::new(0.0, -0.5, 0.0), Vec3::new(0.0, 0.5, 0.0), 0.5);
    /// let at = Vec3::new(3.0, 1.0, -2.0);
    /// let (min, max) = body.at(&at).bounding_box();
    /// assert_eq!(min, Vec3::new(2.5, 0.0, -2.5));
    /// assert_eq!(max, Vec3::new(3.5, 2.0, -1.5));
    ///
    /// // Moving at `vel` for a step, as a cast looks, it stays within the box around where it
    /// // starts and where it ends.
    /// let (vel, dt) = (Vec3::new(-6.0, 3.0, 0.0), 0.5);
    /// let swept = (min.min(min + vel * dt), max.max(max + vel * dt));
    /// assert_eq!(swept.0, Vec3::new(-0.5, 0.0, -2.5));
    /// assert_eq!(swept.1, Vec3::new(3.5, 3.5, -1.5));
    ///
    /// // A cube of half size 1, turned by 45° about y, reaches as far as its edges, √2 from its
    /// // center along x and z.
    /// let turned = Transform3d::from_rotation(Quat::from_rotation_y(FRAC_PI_4));
    /// let (min, max) = Box3d::cube(1.0).at(&turned).bounding_box();
    /// let reach = Vec3::new(SQRT_2, 1.0, SQRT_2);
    /// assert!((max - reach).abs().max_element() < 1e-6);
    /// assert!((min + reach).abs().max_element() < 1e-6);
    /// ```
    #[doc(alias("aabb", "bounds", "broadphase"))]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn bounding_box(&self) -> (Vec3, Vec3) {
        crate::interactions::bounding_box::of(self)
    }

    /// Whether this collider overlaps `other`. Touching counts, as in the casts: shapes that
    /// only touch collide.
    ///
    /// Points, balls, boxes, segments and capsules have exact formulas against each other,
    /// under the crate's transformations, but for a ball or a capsule that one stretches. For
    /// those pairs, [`penetrates`](Self::penetrates) gives a vector exactly when `collides` is
    /// true, and a cast at rest finds them overlapping exactly then too. A point or a segment
    /// touches a segment only where it is on it, as computed: see
    /// [`Segment`](crate::prelude::Segment).
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// let ball = Ball::new(1.0);
    /// let t1 = ScaleTranslate3d::from_translation(Vec3::new(0.0, 0.0, 0.0));
    /// let t2 = ScaleTranslate3d::from_translation(Vec3::new(0.5, 0.0, 0.0));
    /// let t3 = ScaleTranslate3d::from_translation(Vec3::new(3.0, 0.0, 0.0));
    ///
    /// assert!(ball.at(&t1).collides(&ball.at(&t2)));
    /// assert!(!ball.at(&t1).collides(&ball.at(&t3)));
    /// ```
    #[inline]
    pub fn collides<S2, T2>(&self, other: &Collider<'_, S2, T2>) -> bool
    where
        S2: Shape,
        T2: Transformation3d,
    {
        crate::interactions::generic::collides(self, other)
    }

    /// The shortest move of this collider that parts it from `other`, so that they only touch,
    /// or `None` if they don't overlap.
    ///
    /// Moving `self` by it resolves the collision. Shapes that only touch give a zero vector:
    /// touching counts, as in [`collides`](Self::collides).
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // Two balls of radius 1, 1.5 apart, overlap by 0.5.
    /// let ball = Ball::new(1.0);
    /// let (a, b) = (Vec3::ZERO, Vec3::new(1.5, 0.0, 0.0));
    ///
    /// // Moving the one at `a` left by 0.5 parts them, so that they only touch.
    /// assert_eq!(ball.at(&a).penetrates(&ball.at(&b)), Some(Vec3::new(-0.5, 0.0, 0.0)));
    ///
    /// // Apart, they need no move.
    /// let c = Vec3::new(3.0, 0.0, 0.0);
    /// assert_eq!(ball.at(&a).penetrates(&ball.at(&c)), None);
    /// ```
    #[inline]
    pub fn penetrates<S2, T2>(&self, other: &Collider<'_, S2, T2>) -> Option<Vec3>
    where
        S2: Shape,
        T2: Transformation3d,
    {
        crate::interactions::generic::penetrates(self, other)
    }

    /// Every place where this collider touches `other`, or is no more than `near` from it, to `each`:
    /// the corners of a box that stands on a floor, both ends of a capsule that lies on it, the
    /// point below a ball. For what holds a body up, where one point would let it tip. See
    /// [the `touch` module](crate::touch) for which places those are.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // A capsule 2 long lies along x on a floor whose top is at y = 0, a hair above it.
    /// let log = Capsule::new(Vec3::new(-0.7, 0.0, 0.0), Vec3::new(0.7, 0.0, 0.0), 0.3);
    /// let floor = Box3d::new(Vec3::new(5.0, 1.0, 5.0));
    /// let (log_at, floor_at) = (Vec3::new(0.0, 0.301, 0.0), Vec3::new(0.0, -1.0, 0.0));
    ///
    /// // It is 0.001 from the floor at both ends, and touches it nowhere.
    /// let mut ends = Vec::new();
    /// log.at(&log_at).each_touch(&floor.at(&floor_at), 0.01, |touch| {
    ///     assert_eq!(touch.normal, Vec3::Y);
    ///     assert!((touch.depth + 0.001).abs() < 1e-6);
    ///     ends.push(touch.point.x);
    /// });
    /// assert_eq!(ends, [-0.7, 0.7]);
    /// log.at(&log_at).each_touch(&floor.at(&floor_at), 0.0, |_| unreachable!());
    /// ```
    #[doc(alias("manifold", "contacts", "contact_points"))]
    pub fn each_touch<S2, T2>(
        &self,
        other: &Collider<'_, S2, T2>,
        near: f32,
        mut each: impl FnMut(Touch),
    ) where
        S2: Shape,
        T2: Transformation3d,
    {
        crate::interactions::touches::each_touch(self, other, near, &mut each);
    }

    /// The first time from now (`t >= 0`) at which this collider, moving at `vel`, touches
    /// `other`: 0 if they overlap already, `None` if they never touch from now on. It has
    /// moved by `t * vel` by then. See [the `cast` module](crate::cast) for the conventions.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// let ball = Ball::new(1.0);
    /// let t1 = Vec3::new(0.0, 0.0, 0.0);
    /// let t2 = Vec3::new(4.0, 0.0, 0.0);
    ///
    /// // Moving the ball at t1 towards the one at t2, they touch once it has moved by 2.
    /// let toi = ball.at(&t1).toi(&ball.at(&t2), Vec3::new(5.0, 0.0, 0.0));
    /// assert_eq!(toi, Some(0.4));
    /// ```
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn toi<S2, T2>(&self, other: &Collider<'_, S2, T2>, vel: Vec3) -> Option<f32>
    where
        S2: Shape,
        T2: Transformation3d,
    {
        crate::interactions::cast::toi(self, other, vel)
    }

    /// When and how this collider first touches `other` from now on, moving at `vel`: the
    /// time, as [`toi`](Self::toi) gives it, the contact's normal, out of `other`, and a point
    /// where they touch. `None` if they never do. See [`CastHit`], and [the `cast`
    /// module](crate::cast) for the conventions.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // A ball moving right at 2 meets a wall whose left face is at x = 3.
    /// let ball = Ball::new(1.0);
    /// let wall = Box3d::new(Vec3::new(1.0, 5.0, 5.0));
    /// let (ball_at, wall_at) = (Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0));
    /// let vel = Vec3::new(2.0, 1.0, 0.0);
    /// let hit = ball.at(&ball_at).cast(&wall.at(&wall_at), vel).unwrap();
    /// assert_eq!(hit.time, 1.0);
    /// assert_eq!(hit.normal, Vec3::NEG_X);
    /// assert_eq!(hit.point, Vec3::new(3.0, 1.0, 0.0));
    ///
    /// // Sliding along the wall keeps what of `vel` doesn't go into it.
    /// let slide = vel - hit.normal * vel.dot(hit.normal);
    /// assert_eq!(slide, Vec3::new(0.0, 1.0, 0.0));
    /// ```
    ///
    /// A ray cast is a [`Point`](crate::prelude::Point)'s: see [rays](crate::cast#rays).
    #[doc(alias("ray", "raycast", "ray_cast"))]
    pub fn cast<S2, T2>(&self, other: &Collider<'_, S2, T2>, vel: Vec3) -> Option<CastHit>
    where
        S2: Shape,
        T2: Transformation3d,
    {
        crate::interactions::cast::hit(self, other, vel)
    }

    /// When this collider, moving at `vel`, starts and stops overlapping `other` from now on:
    /// the entry as [`toi`](Self::toi) gives it, 0 if they overlap already, and the exit, when
    /// it last touches `other` on its way through: never before the entry, and ∞ if they
    /// overlap forever, as at rest. `None` if they never touch from now on. See [the `cast`
    /// module](crate::cast) for the conventions.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // A bullet flies right at 500 a second, at a wall 2 thick whose left side is at x = 4.
    /// let wall = Box3d::new(Vec3::new(1.0, 5.0, 5.0));
    /// let wall_at = Vec3::new(5.0, 0.0, 0.0);
    /// let vel = Vec3::new(500.0, 0.0, 0.0);
    /// let (entry, exit) = Point.at(&Vec3::ZERO).toi_and_exit(&wall.at(&wall_at), vel).unwrap();
    /// assert_eq!((entry, exit), (0.008, 0.012));
    ///
    /// // It is out the other side within this step, of 1/60 s, at x = 6.
    /// let dt = 1.0 / 60.0;
    /// assert!(exit <= dt);
    /// assert_eq!(exit * vel, Vec3::new(6.0, 0.0, 0.0));
    /// ```
    pub fn toi_and_exit<S2, T2>(
        &self,
        other: &Collider<'_, S2, T2>,
        vel: Vec3,
    ) -> Option<(f32, f32)>
    where
        S2: Shape,
        T2: Transformation3d,
    {
        crate::interactions::cast::toi_and_exit(self, other, vel)
    }

    /// Moves this collider at `vel` for `time`, as a kinematic character moves: up to the first
    /// of `obstacles` in its way, then on along it with what of `vel` doesn't go into it, until
    /// the time is up. It keeps a thin skin away from them, runs over the seams between boxes
    /// laid side by side, and slides along the crease where two obstacles meet. See
    /// [`Slide`](crate::slide::Slide) for what it gives, and [the module](crate::slide) for how
    /// it slides.
    ///
    /// `obstacles` is gone through once, and once more for each hit, and in part again where the
    /// shape's path comes beside an edge or a corner of a box sooner than it hits anything else, so
    /// it is a cheap iterator: the game's own, of only the obstacles nearby if it has many.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // A character 1.8 tall walks along +x and falls, onto a floor of two boxes side by side,
    /// // whose top is at y = 0, and over the seam between them, at x = 2.
    /// let player = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
    /// let tile = Box3d::new(Vec3::new(2.0, 1.0, 2.0));
    /// let floor = [Vec3::new(0.0, -1.0, 0.0), Vec3::new(4.0, -1.0, 0.0)];
    /// let (mut pos, mut vel) = (Vec3::new(0.0, 1.5, 0.0), Vec3::new(3.0, 0.0, 0.0));
    /// let dt = 1.0 / 60.0;
    /// for _ in 0..60 {
    ///     vel.y -= 20.0 * dt;
    ///     let obstacles = floor.iter().map(|at| tile.at(at));
    ///     let slide = player.at(&pos).move_and_slide(obstacles, vel, dt);
    ///     pos += slide.moved;
    ///     // Keeping what of `vel` is left, it stops falling once it lands.
    ///     vel = slide.vel;
    /// }
    /// // A second later, it has walked 3 and stands on the floor, a skin above it.
    /// assert!((pos.x - 3.0).abs() < 1e-4);
    /// assert!(pos.y > 0.9 && pos.y < 0.91);
    /// assert_eq!(vel.y, 0.0);
    /// ```
    pub fn move_and_slide<'b, S2, T2, O>(
        &self,
        obstacles: O,
        vel: Vec3,
        time: f32,
    ) -> crate::slide::Slide
    where
        S2: Shape + 'b,
        T2: Transformation3d + 'b,
        O: IntoIterator<Item = Collider<'b, S2, T2>>,
        O::IntoIter: Clone,
    {
        crate::interactions::slide::move_and_slide(self, obstacles, vel, time)
    }

    /// Moves this collider at `vel` for `time`, as [`move_and_slide`](Self::move_and_slide)
    /// does, but stops at the first of `obstacles` in its way, where `move_and_slide` slides on
    /// along it. It keeps the same skin, and first moves out of what it starts within the skin
    /// of, as `move_and_slide` does. It stops back along `vel` from the hit, as far beyond the
    /// skin as a hit of `move_and_slide` leaves it, so a move straight down moves the collider
    /// only down. See [`Slide`](crate::slide::Slide) for what it gives, with one hit at most,
    /// and [the module](crate::slide#stopping-at-the-first-hit) for what a game moves by it.
    ///
    /// `obstacles` is gone through twice, and in part a third time, as for `move_and_slide`, so it
    /// is a cheap iterator.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // A character 1.8 tall, of radius 0.3, stands at the edge of a ledge whose top is at
    /// // y = 0, with its center 0.2 past the edge, at x = 0.
    /// let player = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
    /// let ledge = Box3d::new(Vec3::new(5.0, 5.0, 5.0));
    /// let ledge_at = Vec3::new(-5.0, -5.0, 0.0);
    /// let mut pos = Vec3::new(0.2, 0.9, 0.0);
    /// for _ in 0..600 {
    ///     // On each step, it moves down onto the ground, as far as 0.1, and keeps the move if
    ///     // it lands on something that faces up: the ledge's edge, under its rounded bottom.
    ///     let obstacles = [ledge.at(&ledge_at)];
    ///     let down = player.at(&pos).move_and_collide(obstacles, Vec3::NEG_Y * 0.1, 1.0);
    ///     if down.hits().first().is_some_and(|hit| hit.normal.y > 0.05) {
    ///         pos += down.moved;
    ///     }
    /// }
    /// // After 600 steps, it stands on the edge, having moved only down: the center of its
    /// // rounded bottom, 0.6 below its own, is its radius and a skin from the ledge's corner.
    /// let bottom = pos - Vec3::new(0.0, 0.6, 0.0);
    /// assert_eq!(pos.x, 0.2);
    /// assert!((bottom.length() - 0.3 * (1.0 + 1.0 / 256.0)).abs() < 1e-4);
    /// ```
    pub fn move_and_collide<'b, S2, T2, O>(
        &self,
        obstacles: O,
        vel: Vec3,
        time: f32,
    ) -> crate::slide::Slide
    where
        S2: Shape + 'b,
        T2: Transformation3d + 'b,
        O: IntoIterator<Item = Collider<'b, S2, T2>>,
        O::IntoIter: Clone,
    {
        crate::interactions::slide::move_and_collide(self, obstacles, vel, time)
    }
}
