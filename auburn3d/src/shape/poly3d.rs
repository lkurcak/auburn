use crate::Vec3;
use crate::prelude::Box3d;
use crate::sealed::Flag;
use std::sync::Arc;

use super::Shape;

mod hull;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A convex polyhedron, the hull of points in its own frame: a ramp, a rock, a crystal or a ship's
/// hull.
///
/// It is the smallest convex shape that holds every point it is made of, so they come in any order,
/// as a mesh's do, and those inside it, or in a face or on an edge of it, aren't its vertices.
/// Points all in a plane make a flat polygon, as a tile of a floor, and points on a line a
/// segment. With one point it is that point, and with none, as from [`Default`], a point at its
/// origin. Its vertices are shared through an `Arc`, so that a clone of it is cheap.
///
/// Its pairs go through the shapes' support functions, as a shape of the game's own does: see
/// [`Shape`].
///
/// # Examples
///
/// ```
/// use auburn3d::prelude::*;
///
/// // A ramp 2 long, 2 wide and 1 high, rising along +x, by its corners.
/// let ramp = Poly3d::new([
///     Vec3::new(-1.0, 0.0, -1.0),
///     Vec3::new(1.0, 0.0, -1.0),
///     Vec3::new(1.0, 1.0, -1.0),
///     Vec3::new(-1.0, 0.0, 1.0),
///     Vec3::new(1.0, 0.0, 1.0),
///     Vec3::new(1.0, 1.0, 1.0),
/// ]);
/// assert_eq!(ramp.vertices().len(), 6);
/// assert_eq!(ramp.volume(), 2.0);
///
/// // A ball of radius 0.25 that falls from (0, 3, 0) lands on the slope, 0.25 above it along its
/// // normal, (-1, 2, 0) / √5.
/// let ball = Ball::new(0.25);
/// let fall = Vec3::new(0.0, -1.0, 0.0);
/// let hit = ball.at(&Vec3::new(0.0, 3.0, 0.0)).cast(&ramp.at(&Vec3::ZERO), fall).unwrap();
/// let normal = Vec3::new(-1.0, 2.0, 0.0) / 5f32.sqrt();
/// assert!((hit.time - (2.5 - 0.125 * 5f32.sqrt())).abs() < 1e-4);
/// assert!((hit.normal - normal).length() < 1e-4);
/// ```
pub struct Poly3d {
    /// The hull's vertices, in the order its points came in.
    vertices: Arc<[Vec3]>,
    volume: f32,
}

impl Default for Poly3d {
    fn default() -> Self {
        Self {
            vertices: Arc::new([Vec3::ZERO]),
            volume: 0.0,
        }
    }
}

impl From<Box3d> for Poly3d {
    /// The box's corners: from `-half_size`, along +x first, then +y, then +z.
    fn from(box3d: Box3d) -> Self {
        let h = box3d.half_size;
        Self::new(std::array::from_fn::<_, 8, _>(|i| {
            let sign = |bit: usize| if i & bit == 0 { -1.0 } else { 1.0 };
            Vec3::new(sign(1) * h.x, sign(2) * h.y, sign(4) * h.z)
        }))
    }
}

impl Poly3d {
    /// The convex polyhedron around `points`, in any order: a `Vec`, an array or a slice of them.
    /// Those that aren't its vertices are left out, and with none, it is a point at its origin.
    ///
    /// The points have to be finite. Debug builds check that they are.
    ///
    /// It takes far longer than a query, about 2 ms for 10,000 points in a ball, so a game makes
    /// its polyhedra as it loads them, and clones them from there.
    pub fn new(points: impl Into<Arc<[Vec3]>>) -> Self {
        let points = points.into();
        debug_assert!(
            points.iter().all(|p| p.is_finite()),
            "Poly3d::new: a point isn't finite: {points:?}"
        );
        let hull = hull::of(&points);
        let vertices = if hull.vertices.is_empty() {
            return Self::default();
        } else if hull.vertices.len() == points.len() {
            points
        } else {
            hull.vertices.iter().map(|&i| points[i]).collect()
        };
        Self {
            vertices,
            volume: hull.volume as f32,
        }
    }

    /// Its vertices, the points it was made of that are corners of it, in the order they came in.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn3d::prelude::*;
    ///
    /// // A tetrahedron's corners, and a point inside it and one in the middle of an edge, which
    /// // aren't vertices.
    /// let corners = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z];
    /// let inside = Vec3::splat(0.1);
    /// let on_an_edge = Vec3::new(0.5, 0.5, 0.0);
    /// let tetrahedron = Poly3d::new([inside, corners[0], on_an_edge, corners[1], corners[2], corners[3]]);
    /// assert_eq!(tetrahedron.vertices(), corners);
    /// ```
    pub fn vertices(&self) -> &[Vec3] {
        &self.vertices
    }

    /// This polyhedron where `transformation` puts it: a [`Collider`](crate::prelude::Collider),
    /// which borrows both, and which every query takes.
    pub fn at<'a, T: crate::transformation::Transformation3d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }

    /// The polyhedron's volume: 0 if it is flat.
    pub fn volume(&self) -> f32 {
        self.volume
    }
}

impl Shape for Poly3d {
    fn support(&self, dir: Vec3) -> Vec3 {
        let mut result = self.vertices[0];
        let mut best = result.dot(dir);

        for p in &self.vertices[1..] {
            let score = p.dot(dir);
            if score > best {
                best = score;
                result = *p;
            }
        }

        result
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Poly3d(self)
    }

    const BOX: Flag = Flag(false);
    const SEGMENT: Flag = Flag(false);
}

#[cfg(test)]
mod tests;
