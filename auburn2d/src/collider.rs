use crate::Vec2;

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

    /// Whether this collider overlaps another object. Touching counts.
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
    pub fn collides<T>(&self, other: &T) -> bool
    where
        Self: crate::relation::collides::Collides<T>,
    {
        crate::relation::collides::Collides::collides(self, other)
    }

    /// The shortest move of this collider that parts it from another object, so that they
    /// only touch, or `None` if they don't overlap.
    ///
    /// Moving `self` by it resolves the collision. Shapes that only touch give a zero vector.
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
    pub fn penetrates<T>(&self, other: &T) -> Option<Vec2>
    where
        Self: crate::relation::penetrates::Penetrates<T>,
    {
        crate::relation::penetrates::Penetrates::penetrates(self, other)
    }

    /// The first time from now (`t >= 0`) at which this collider, moving at `vel`, touches
    /// `other`: 0 if they overlap already, `None` if they never touch from now on. It has
    /// moved by `t * vel` by then.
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
    pub fn toi<T>(&self, other: &T, vel: Vec2) -> Option<f32>
    where
        Self: crate::relation::cast::TimeOfImpact<T>,
    {
        crate::relation::cast::TimeOfImpact::toi(self, other, vel)
    }

    /// When and how this collider first touches `other` from now on, moving at `vel`: the
    /// time, as [`toi`](Self::toi) gives it, the contact's normal, out of `other`, and a point
    /// where they touch. `None` if they never do. See [`CastHit`](crate::relation::cast::CastHit).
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
    pub fn cast<T>(&self, other: &T, vel: Vec2) -> Option<crate::relation::cast::CastHit>
    where
        Self: crate::relation::cast::Cast<T>,
    {
        crate::relation::cast::Cast::cast(self, other, vel)
    }

    /// When this collider, moving at `vel`, starts and stops overlapping `other` from now on:
    /// the entry as [`toi`](Self::toi) gives it, 0 if they overlap already, and the exit, when
    /// it last touches `other` on its way through. `None` if they never touch from now on.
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
    pub fn toi_and_exit<T>(&self, other: &T, vel: Vec2) -> Option<(f32, f32)>
    where
        Self: crate::relation::cast::TimeOfImpactAndExit<T>,
    {
        crate::relation::cast::TimeOfImpactAndExit::toi_and_exit(self, other, vel)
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
