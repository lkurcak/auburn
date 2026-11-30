use crate::Vec2;

use crate::cast::CastHit;
use crate::{prelude::Support, shape::Shape, transformation::Transformation2d};

#[derive(Debug)]
/// A collision primitive consisting of a shape and a transformation (isometry).
///
/// The `Collider` struct combines a geometric shape (like a `Ball` or `Box2d`) with a
/// transformation (position and orientation) to define a physical object in space.
///
/// # Examples
///
/// ```
/// use auburn2d::prelude::*;
/// use auburn2d::Vec2;
///
/// let ball = Ball::new(1.0);
/// let position = ScaleTranslate2d::from_translation(Vec2::new(10.0, 0.0));
/// // You can create a collider directly:
/// let collider = Collider::new(&ball, &position);
/// // Or use the more ergonomic `.at()` method on the shape:
/// let collider_at = ball.at(&position);
/// ```
pub struct Collider<'a, S: Shape, I: Transformation2d> {
    pub shape: &'a S,
    pub isometry: &'a I,
}

impl<S: Shape, I: Transformation2d> Clone for Collider<'_, S, I> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Shape, I: Transformation2d> Copy for Collider<'_, S, I> {}

impl<'a, S: Shape, I: Transformation2d> Collider<'a, S, I> {
    /// Creates a new `Collider` from a shape and a transformation.
    pub const fn new(shape: &'a S, isometry: &'a I) -> Self {
        Self { shape, isometry }
    }

    /// Whether this collider overlaps `other`. Touching counts, as in the casts: shapes that
    /// only touch collide.
    ///
    /// Points, balls, boxes and polygons have exact formulas against each other, under the
    /// crate's transformations, but for a ball that one stretches. For those pairs,
    /// [`penetrates`](Self::penetrates) gives a vector exactly when `collides` is true, and a
    /// cast at rest finds them overlapping exactly then too, but for a ball against a polygon.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    /// use auburn2d::Vec2;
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
        S: Support,
        S2: Shape + Support,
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
    /// use auburn2d::Vec2;
    ///
    /// let ball = Ball::new(1.0);
    /// let t1 = ScaleTranslate2d::from_translation(Vec2::new(0.0, 0.0));
    /// let t2 = ScaleTranslate2d::from_translation(Vec2::new(0.5, 0.0));
    ///
    /// if let Some(pen) = ball.at(&t1).penetrates(&ball.at(&t2)) {
    ///     assert!(pen.length() > 0.0);
    /// } else {
    ///     panic!("Should penetrate");
    /// }
    /// ```
    #[inline]
    pub fn penetrates<S2, T2>(&self, other: &Collider<'_, S2, T2>) -> Option<Vec2>
    where
        S: Support,
        S2: Shape + Support,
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
    /// use auburn2d::Vec2;
    ///
    /// let ball = Ball::new(1.0);
    /// let t1 = Vec2::new(0.0, 0.0);
    /// let t2 = Vec2::new(4.0, 0.0);
    ///
    /// // Moving the ball at t1 towards the one at t2, they touch once it has moved by 2.
    /// let toi = ball.at(&t1).toi(&ball.at(&t2), Vec2::new(5.0, 0.0));
    /// assert_eq!(toi, Some(0.4));
    /// ```
    #[inline(always)]
    pub fn toi<S2, T2>(&self, other: &Collider<'_, S2, T2>, vel: Vec2) -> Option<f32>
    where
        S: Support,
        S2: Shape + Support,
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
    /// use auburn2d::Vec2;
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
    pub fn cast<S2, T2>(&self, other: &Collider<'_, S2, T2>, vel: Vec2) -> Option<CastHit>
    where
        S: Support,
        S2: Shape + Support,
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
    /// use auburn2d::Vec2;
    ///
    /// // A bullet moving right at 10 a step, and a wall 2 thick whose left side is at x = 5.
    /// let wall = Box2d::new(Vec2::new(1.0, 5.0));
    /// let wall_at = Vec2::new(6.0, 0.0);
    /// let vel = Vec2::new(10.0, 0.0);
    /// let (entry, exit) = Point.at(&Vec2::ZERO).toi_and_exit(&wall.at(&wall_at), vel).unwrap();
    /// assert_eq!((entry, exit), (0.5, 0.7));
    ///
    /// // It is out the other side within the step, at x = 7.
    /// assert!(exit <= 1.0);
    /// assert_eq!(exit * vel, Vec2::new(7.0, 0.0));
    /// ```
    pub fn toi_and_exit<S2, T2>(
        &self,
        other: &Collider<'_, S2, T2>,
        vel: Vec2,
    ) -> Option<(f32, f32)>
    where
        S: Support,
        S2: Shape + Support,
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
        S: Support,
        S2: Shape + Support + 'b,
        T2: Transformation2d + 'b,
        O: IntoIterator<Item = Collider<'b, S2, T2>>,
        O::IntoIter: Clone,
    {
        crate::interactions::slide::move_and_slide(self, obstacles, vel, time)
    }
}

impl<S: Shape, I: Transformation2d> Support for Collider<'_, S, I>
where
    S: Support,
{
    fn support(&self, dir: Vec2) -> Vec2 {
        let local_dir = self.isometry.support_direction(dir);
        let local_support = self.shape.support(local_dir);
        self.isometry.apply(local_support)
    }
}
