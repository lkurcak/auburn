use crate::Vec2;

use crate::cast::CastHit;
use crate::{shape::Shape, transformation::Transformation2d};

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
/// use auburn2d::prelude::*;
///
/// // A ball of radius 1 at x = 10, and the same ball made twice as large.
/// let ball = Ball::new(1.0);
/// let at = Vec2::new(10.0, 0.0);
/// assert_eq!(ball.at(&at).support(Vec2::X), Vec2::new(11.0, 0.0));
/// let larger = ScaleTranslate2d::new(at, 2.0);
/// assert_eq!(ball.at(&larger).support(Vec2::X), Vec2::new(12.0, 0.0));
///
/// // A point at x = 11.5 is outside the ball, but inside the larger one.
/// let point_at = Vec2::new(11.5, 0.0);
/// assert!(!Point.at(&point_at).collides(&ball.at(&at)));
/// assert!(Point.at(&point_at).collides(&ball.at(&larger)));
/// ```
pub struct Collider<'a, S: Shape, T: Transformation2d> {
    /// The shape, in its own frame.
    pub shape: &'a S,
    /// What puts the shape in the world.
    pub transformation: &'a T,
}

impl<S: Shape, T: Transformation2d> Clone for Collider<'_, S, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Shape, T: Transformation2d> Copy for Collider<'_, S, T> {}

impl<'a, S: Shape, T: Transformation2d> Collider<'a, S, T> {
    /// `shape` where `transformation` puts it, as `shape.at(transformation)` does. It is a
    /// `const fn`, for a collider in a `const` or a `static`.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// // A level's floor, 20 wide, whose top is at y = 0.
    /// static FLOOR: Collider<Box2d, Vec2> =
    ///     Collider::new(&Box2d::new(Vec2::new(10.0, 1.0)), &Vec2::new(0.0, -1.0));
    ///
    /// assert!(Point.at(&Vec2::new(3.0, -0.5)).collides(&FLOOR));
    /// ```
    pub const fn new(shape: &'a S, transformation: &'a T) -> Self {
        Self {
            shape,
            transformation,
        }
    }

    /// The point of this collider furthest along `dir`, in the world: its shape's
    /// [`support`](Shape::support), moved by its transformation.
    pub fn support(&self, dir: Vec2) -> Vec2 {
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
    /// segment's or a polygon's vertices, and a capsule's ends, widened by its radius. A ball
    /// that a bevy `Transform` stretches is an ellipse, and its box reaches as far as its rim. A
    /// shape of the game's own, or one under a transformation of the game's own, takes it from
    /// its support function, as far as that reaches along each way of each axis.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    /// use std::f32::consts::{FRAC_PI_4, SQRT_2};
    ///
    /// // An upright capsule 2 tall and 1 wide, at (3, 1).
    /// let body = Capsule::new(Vec2::new(0.0, -0.5), Vec2::new(0.0, 0.5), 0.5);
    /// let at = Vec2::new(3.0, 1.0);
    /// let (min, max) = body.at(&at).bounding_box();
    /// assert_eq!((min, max), (Vec2::new(2.5, 0.0), Vec2::new(3.5, 2.0)));
    ///
    /// // Moving at `vel` for a step, as a cast looks, it stays within the box around where it
    /// // starts and where it ends.
    /// let (vel, dt) = (Vec2::new(-6.0, 3.0), 0.5);
    /// let swept = (min.min(min + vel * dt), max.max(max + vel * dt));
    /// assert_eq!(swept, (Vec2::new(-0.5, 0.0), Vec2::new(3.5, 3.5)));
    ///
    /// // A square of half size 1, turned by 45°, reaches as far as its corners, √2 from its
    /// // center.
    /// let turned = Transform2d::from_angle(FRAC_PI_4);
    /// let (min, max) = Box2d::square(1.0).at(&turned).bounding_box();
    /// assert!((max - Vec2::splat(SQRT_2)).abs().max_element() < 1e-6);
    /// assert!((min + Vec2::splat(SQRT_2)).abs().max_element() < 1e-6);
    /// ```
    #[doc(alias("aabb", "bounds", "broadphase"))]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn bounding_box(&self) -> (Vec2, Vec2) {
        crate::interactions::bounding_box::of(self)
    }

    /// Whether this collider overlaps `other`. Touching counts, as in the casts: shapes that
    /// only touch collide.
    ///
    /// Points, balls, boxes, polygons, segments and capsules have exact formulas against each
    /// other, under the crate's transformations, but for a ball or a capsule that one stretches.
    /// For those pairs, [`penetrates`](Self::penetrates) gives a vector exactly when `collides`
    /// is true, and a cast at rest finds them overlapping exactly then too. A point or a segment
    /// touches a segment only where it is on it, as computed: see
    /// [`Segment`](crate::prelude::Segment).
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// let ball = Ball::new(1.0);
    /// let t1 = ScaleTranslate2d::from_translation(Vec2::new(0.0, 0.0));
    /// let t2 = ScaleTranslate2d::from_translation(Vec2::new(0.5, 0.0));
    /// let t3 = ScaleTranslate2d::from_translation(Vec2::new(3.0, 0.0));
    ///
    /// assert!(ball.at(&t1).collides(&ball.at(&t2)));
    /// assert!(!ball.at(&t1).collides(&ball.at(&t3)));
    /// ```
    #[inline]
    pub fn collides<S2, T2>(&self, other: &Collider<'_, S2, T2>) -> bool
    where
        S2: Shape,
        T2: Transformation2d,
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
    /// use auburn2d::prelude::*;
    ///
    /// // Two balls of radius 1, 1.5 apart, overlap by 0.5.
    /// let ball = Ball::new(1.0);
    /// let (a, b) = (Vec2::ZERO, Vec2::new(1.5, 0.0));
    ///
    /// // Moving the one at `a` left by 0.5 parts them, so that they only touch.
    /// assert_eq!(ball.at(&a).penetrates(&ball.at(&b)), Some(Vec2::new(-0.5, 0.0)));
    ///
    /// // Apart, they need no move.
    /// let c = Vec2::new(3.0, 0.0);
    /// assert_eq!(ball.at(&a).penetrates(&ball.at(&c)), None);
    /// ```
    #[inline]
    pub fn penetrates<S2, T2>(&self, other: &Collider<'_, S2, T2>) -> Option<Vec2>
    where
        S2: Shape,
        T2: Transformation2d,
    {
        crate::interactions::generic::penetrates(self, other)
    }

    /// The first time from now (`t >= 0`) at which this collider, moving at `vel`, touches
    /// `other`: 0 if they overlap already, `None` if they never touch from now on. It has
    /// moved by `t * vel` by then. See [the `cast` module](crate::cast) for the conventions.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// let ball = Ball::new(1.0);
    /// let t1 = Vec2::new(0.0, 0.0);
    /// let t2 = Vec2::new(4.0, 0.0);
    ///
    /// // Moving the ball at t1 towards the one at t2, they touch once it has moved by 2.
    /// let toi = ball.at(&t1).toi(&ball.at(&t2), Vec2::new(5.0, 0.0));
    /// assert_eq!(toi, Some(0.4));
    /// ```
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn toi<S2, T2>(&self, other: &Collider<'_, S2, T2>, vel: Vec2) -> Option<f32>
    where
        S2: Shape,
        T2: Transformation2d,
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
    /// use auburn2d::prelude::*;
    ///
    /// // A ball moving right at 2 meets a wall whose left side is at x = 3.
    /// let ball = Ball::new(1.0);
    /// let wall = Box2d::new(Vec2::new(1.0, 5.0));
    /// let (ball_at, wall_at) = (Vec2::ZERO, Vec2::new(4.0, 0.0));
    /// let vel = Vec2::new(2.0, 1.0);
    /// let hit = ball.at(&ball_at).cast(&wall.at(&wall_at), vel).unwrap();
    /// assert_eq!(hit.time, 1.0);
    /// assert_eq!(hit.normal, Vec2::NEG_X);
    /// assert_eq!(hit.point, Vec2::new(3.0, 1.0));
    ///
    /// // Sliding along the wall keeps what of `vel` doesn't go into it.
    /// let slide = vel - hit.normal * vel.dot(hit.normal);
    /// assert_eq!(slide, Vec2::new(0.0, 1.0));
    /// ```
    ///
    /// A ray cast is a [`Point`](crate::prelude::Point)'s: see [rays](crate::cast#rays).
    #[doc(alias("ray", "raycast", "ray_cast"))]
    pub fn cast<S2, T2>(&self, other: &Collider<'_, S2, T2>, vel: Vec2) -> Option<CastHit>
    where
        S2: Shape,
        T2: Transformation2d,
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
    /// use auburn2d::prelude::*;
    ///
    /// // A bullet flies right at 500 a second, at a wall 2 thick whose left side is at x = 4.
    /// let wall = Box2d::new(Vec2::new(1.0, 5.0));
    /// let wall_at = Vec2::new(5.0, 0.0);
    /// let vel = Vec2::new(500.0, 0.0);
    /// let (entry, exit) = Point.at(&Vec2::ZERO).toi_and_exit(&wall.at(&wall_at), vel).unwrap();
    /// assert_eq!((entry, exit), (0.008, 0.012));
    ///
    /// // It is out the other side within this step, of 1/60 s, at x = 6.
    /// let dt = 1.0 / 60.0;
    /// assert!(exit <= dt);
    /// assert_eq!(exit * vel, Vec2::new(6.0, 0.0));
    /// ```
    pub fn toi_and_exit<S2, T2>(
        &self,
        other: &Collider<'_, S2, T2>,
        vel: Vec2,
    ) -> Option<(f32, f32)>
    where
        S2: Shape,
        T2: Transformation2d,
    {
        crate::interactions::cast::toi_and_exit(self, other, vel)
    }

    /// Moves this collider at `vel` for `time`, as a kinematic character moves: up to the first
    /// of `obstacles` in its way, then on along it with what of `vel` doesn't go into it, until
    /// the time is up. It keeps a thin skin away from them, and runs over the seams between
    /// boxes laid side by side. See [`Slide`](crate::slide::Slide) for what it gives, and
    /// [the module](crate::slide) for how it slides.
    ///
    /// `obstacles` is gone through once, and once more for each hit, so it is a cheap iterator:
    /// the game's own, of only the obstacles nearby if it has many.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// // A character runs right and falls, onto a floor of two boxes side by side, whose top is
    /// // at y = 0, and over the seam between them, at x = 2.
    /// let player = Box2d::new(Vec2::new(0.5, 1.0));
    /// let tile = Box2d::new(Vec2::new(2.0, 1.0));
    /// let floor = [Vec2::new(0.0, -1.0), Vec2::new(4.0, -1.0)];
    /// let (mut pos, mut vel) = (Vec2::new(0.0, 1.5), Vec2::new(3.0, 0.0));
    /// let dt = 1.0 / 60.0;
    /// for _ in 0..60 {
    ///     vel.y -= 20.0 * dt;
    ///     let obstacles = floor.iter().map(|at| tile.at(at));
    ///     let slide = player.at(&pos).move_and_slide(obstacles, vel, dt);
    ///     pos += slide.moved;
    ///     // Keeping what of `vel` is left, it stops falling once it lands.
    ///     vel = slide.vel;
    /// }
    /// // A second later, it has run 3 and stands on the floor, a skin above it.
    /// assert!((pos.x - 3.0).abs() < 1e-4);
    /// assert!(pos.y > 1.0 && pos.y < 1.01);
    /// assert_eq!(vel.y, 0.0);
    /// ```
    pub fn move_and_slide<'b, S2, T2, O>(
        &self,
        obstacles: O,
        vel: Vec2,
        time: f32,
    ) -> crate::slide::Slide
    where
        S2: Shape + 'b,
        T2: Transformation2d + 'b,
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
    /// `obstacles` is gone through twice, so it is a cheap iterator, as for `move_and_slide`.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// // A character 1.8 tall, of radius 0.3, stands at the edge of a ledge whose top is at
    /// // y = 0, with its center 0.2 past the edge, at x = 0.
    /// let player = Capsule::new(Vec2::new(0.0, -0.6), Vec2::new(0.0, 0.6), 0.3);
    /// let ledge = Box2d::new(Vec2::new(5.0, 5.0));
    /// let ledge_at = Vec2::new(-5.0, -5.0);
    /// let mut pos = Vec2::new(0.2, 0.9);
    /// for _ in 0..600 {
    ///     // On each step, it moves down onto the ground, as far as 0.1, and keeps the move if
    ///     // it lands on something that faces up: the ledge's edge, under its rounded bottom.
    ///     let obstacles = [ledge.at(&ledge_at)];
    ///     let down = player.at(&pos).move_and_collide(obstacles, Vec2::NEG_Y * 0.1, 1.0);
    ///     if down.hits().first().is_some_and(|hit| hit.normal.y > 0.05) {
    ///         pos += down.moved;
    ///     }
    /// }
    /// // After 600 steps, it stands on the edge, having moved only down: the center of its
    /// // rounded bottom, 0.6 below its own, is its radius and a skin from the ledge's corner.
    /// let bottom = pos - Vec2::new(0.0, 0.6);
    /// assert_eq!(pos.x, 0.2);
    /// assert!((bottom.length() - 0.3 * (1.0 + 1.0 / 256.0)).abs() < 1e-4);
    /// ```
    pub fn move_and_collide<'b, S2, T2, O>(
        &self,
        obstacles: O,
        vel: Vec2,
        time: f32,
    ) -> crate::slide::Slide
    where
        S2: Shape + 'b,
        T2: Transformation2d + 'b,
        O: IntoIterator<Item = Collider<'b, S2, T2>>,
        O::IntoIter: Clone,
    {
        crate::interactions::slide::move_and_collide(self, obstacles, vel, time)
    }
}
