use crate::Vec3;

use crate::cast::CastHit;
use crate::{prelude::Support, shape::Shape, transformation::Transformation3d};

#[derive(Debug)]
/// A collision primitive consisting of a shape and a transformation (isometry).
///
/// The `Collider` struct combines a geometric shape (like a `Ball` or `Box3d`) with a
/// transformation (position and orientation) to define a physical object in space.
///
/// # Examples
///
/// ```
/// use auburn3d::prelude::*;
/// use auburn3d::Vec3;
///
/// let ball = Ball::new(1.0);
/// let position = ScaleTranslate3d::from_translation(Vec3::new(10.0, 0.0, 0.0));
/// // You can create a collider directly:
/// let collider = Collider::new(&ball, &position);
/// // Or use the more ergonomic `.at()` method on the shape:
/// let collider_at = ball.at(&position);
/// ```
pub struct Collider<'a, S: Shape, I: Transformation3d> {
    pub shape: &'a S,
    pub isometry: &'a I,
}

impl<S: Shape, I: Transformation3d> Clone for Collider<'_, S, I> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Shape, I: Transformation3d> Copy for Collider<'_, S, I> {}

impl<'a, S: Shape, I: Transformation3d> Collider<'a, S, I> {
    /// Creates a new `Collider` from a shape and a transformation.
    pub const fn new(shape: &'a S, isometry: &'a I) -> Self {
        Self { shape, isometry }
    }

    /// Whether this collider overlaps `other`. Touching counts, as in the casts: shapes that
    /// only touch collide.
    ///
    /// Points, balls and boxes have exact formulas against each other, under the crate's
    /// transformations, but for a ball that one stretches and two boxes turned different ways.
    /// For those pairs, [`penetrates`](Self::penetrates) gives a vector exactly when `collides`
    /// is true.
    #[inline]
    pub fn collides<S2, T2>(&self, other: &Collider<'_, S2, T2>) -> bool
    where
        S: Support,
        S2: Shape + Support,
        T2: Transformation3d,
    {
        crate::interactions::generic::collides(self, other)
    }

    /// The shortest move of this collider that parts it from `other`, so that they only touch,
    /// or `None` if they don't overlap.
    ///
    /// Moving `self` by it resolves the collision. Shapes that only touch give a zero vector:
    /// touching counts, as in [`collides`](Self::collides).
    #[inline]
    pub fn penetrates<S2, T2>(&self, other: &Collider<'_, S2, T2>) -> Option<Vec3>
    where
        S: Support,
        S2: Shape + Support,
        T2: Transformation3d,
    {
        crate::interactions::generic::penetrates(self, other)
    }

    /// The first time from now (`t >= 0`) at which this collider, moving at `vel`, touches
    /// `other`: 0 if they overlap already, `None` if they never touch from now on. It has
    /// moved by `t * vel` by then. See [the `cast` module](crate::cast) for the conventions.
    #[inline(always)]
    pub fn toi<S2, T2>(&self, other: &Collider<'_, S2, T2>, vel: Vec3) -> Option<f32>
    where
        S: Support,
        S2: Shape + Support,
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
    /// use auburn3d::Vec3;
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
    pub fn cast<S2, T2>(&self, other: &Collider<'_, S2, T2>, vel: Vec3) -> Option<CastHit>
    where
        S: Support,
        S2: Shape + Support,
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
    /// use auburn3d::Vec3;
    ///
    /// // A bullet moving right at 10 a step, and a wall 2 thick whose left side is at x = 5.
    /// let wall = Box3d::new(Vec3::new(1.0, 5.0, 5.0));
    /// let wall_at = Vec3::new(6.0, 0.0, 0.0);
    /// let vel = Vec3::new(10.0, 0.0, 0.0);
    /// let (entry, exit) = Point.at(&Vec3::ZERO).toi_and_exit(&wall.at(&wall_at), vel).unwrap();
    /// assert_eq!((entry, exit), (0.5, 0.7));
    ///
    /// // It is out the other side within the step, at x = 7.
    /// assert!(exit <= 1.0);
    /// assert_eq!(exit * vel, Vec3::new(7.0, 0.0, 0.0));
    /// ```
    pub fn toi_and_exit<S2, T2>(
        &self,
        other: &Collider<'_, S2, T2>,
        vel: Vec3,
    ) -> Option<(f32, f32)>
    where
        S: Support,
        S2: Shape + Support,
        T2: Transformation3d,
    {
        crate::interactions::cast::toi_and_exit(self, other, vel)
    }
}

impl<S: Shape, I: Transformation3d> Support for Collider<'_, S, I>
where
    S: Support,
{
    fn support(&self, dir: Vec3) -> Vec3 {
        let local_dir = self.isometry.support_direction(dir);
        let local_support = self.shape.support(local_dir);
        self.isometry.apply(local_support)
    }
}
