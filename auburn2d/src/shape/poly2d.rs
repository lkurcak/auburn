use crate::Vec2;
use crate::prelude::Box2d;
use crate::sealed::Flag;
use std::f32::consts::TAU;
use std::sync::Arc;

use super::Shape;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Component))]
/// A convex polygon, by its vertices in its own frame: a ramp, a ship's hull or a rock.
///
/// The vertices go around the polygon in order, either way round. They are shared through an
/// `Arc`, so that a clone of the polygon is cheap.
///
/// With no points, as from [`Default`], the polygon is a single point at its origin.
///
/// # Examples
///
/// ```
/// use auburn2d::prelude::*;
///
/// let poly2d = Poly2d::new([
///     Vec2::new(-1.0, -1.0),
///     Vec2::new(1.0, -1.0),
///     Vec2::new(1.0, 1.0),
///     Vec2::new(-1.0, 1.0),
/// ]);
/// assert_eq!(poly2d.points.len(), 4);
/// assert_eq!(poly2d.area(), 4.0);
/// ```
pub struct Poly2d {
    /// Its vertices, in its frame, in order around it, either way round.
    pub points: Arc<[Vec2]>,
}

impl Default for Poly2d {
    fn default() -> Self {
        Self {
            points: Arc::new([]),
        }
    }
}

impl From<Box2d> for Poly2d {
    /// The box's corners, counterclockwise from the top right.
    fn from(box2d: Box2d) -> Self {
        let Vec2 { x, y } = box2d.half_size;
        Self::new([
            Vec2::new(x, y),
            Vec2::new(-x, y),
            Vec2::new(-x, -y),
            Vec2::new(x, -y),
        ])
    }
}

impl Poly2d {
    /// The polygon of `points`, its vertices in order around it, either way round: a `Vec`, an
    /// array or a slice of them.
    ///
    /// The polygon has to be convex. Debug builds check that it is, allowing for rounding.
    pub fn new(points: impl Into<Arc<[Vec2]>>) -> Self {
        let points = points.into();
        debug_assert!(
            goes_around_convex_polygon(&points),
            "Poly2d::new: the points don't go once around a convex polygon: {points:?}"
        );
        Self { points }
    }

    /// A regular polygon of `sides` sides, its vertices `radius` from its frame's origin, the first
    /// straight above it and the rest counterclockwise from there.
    ///
    /// # Examples
    ///
    /// ```
    /// use auburn2d::prelude::*;
    ///
    /// let hexagon = Poly2d::regular(6, 1.0);
    /// assert_eq!(hexagon.points.len(), 6);
    /// assert_eq!(hexagon.points[0], Vec2::new(0.0, 1.0));
    /// ```
    pub fn regular(sides: u32, radius: f32) -> Self {
        let points: Arc<[Vec2]> = (0..sides)
            .map(|i| {
                let a = TAU * (i as f32) / (sides as f32);
                radius * Vec2::new(-a.sin(), a.cos())
            })
            .collect();

        Self::new(points)
    }

    /// This polygon where `transformation` puts it: a [`Collider`](crate::prelude::Collider), which
    /// borrows both, and which every query takes.
    pub fn at<'a, T: crate::transformation::Transformation2d>(
        &'a self,
        transformation: &'a T,
    ) -> crate::collider::Collider<'a, Self, T> {
        crate::shape::Shape::at(self, transformation)
    }

    /// The polygon's area.
    pub fn area(&self) -> f32 {
        // The shoelace formula, about the first vertex so that the products stay small.
        let Some(&first) = self.points.first() else {
            return 0.0;
        };
        let twice: f32 = self
            .points
            .windows(2)
            .map(|w| (w[0] - first).perp_dot(w[1] - first))
            .sum();
        0.5 * twice.abs()
    }

    /// The vertices that the queries use: the points, or the origin if there are none.
    pub(crate) fn vertices(&self) -> &[Vec2] {
        if self.points.is_empty() {
            &[Vec2::ZERO]
        } else {
            &self.points
        }
    }
}

/// Whether `points` go once around a convex polygon, either way round, allowing for rounding.
/// Fewer than three points count, and so do points on a line.
fn goes_around_convex_polygon(points: &[Vec2]) -> bool {
    let n = points.len();
    if n < 3 {
        return true;
    }
    let (min, max) = points.iter().fold((points[0], points[0]), |(lo, hi), &p| {
        (lo.min(p), hi.max(p))
    });
    let size = (max - min).max_element();
    // A turn this sharp could go either way after rounding the points.
    let tolerance = 16.0 * f32::EPSILON * size * size;
    let edge = |i: usize| points[(i + 1) % n] - points[i % n];
    let (mut left, mut right, mut turned) = (false, false, 0.0f32);
    for i in 0..n {
        let (e, f) = (edge(i), edge(i + 1));
        let turn = e.perp_dot(f);
        left |= turn > tolerance;
        right |= turn < -tolerance;
        turned += turn.atan2(e.dot(f));
    }
    // A star turns the same way at every vertex too, but goes around more than once.
    !(left && right) && turned.abs() < 1.5 * TAU
}

impl Shape for Poly2d {
    fn support(&self, dir: Vec2) -> Vec2 {
        let vertices = self.vertices();
        let mut result = vertices[0];
        let mut best = result.dot(dir);

        for p in &vertices[1..] {
            let score = p.dot(dir);
            if score > best {
                best = score;
                result = *p;
            }
        }

        result
    }

    fn primitive(&self) -> super::Primitive<'_> {
        super::Primitive::Poly2d(self)
    }

    const BOX: Flag = Flag(false);
    const SEGMENT: Flag = Flag(false);
    const CURVED: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}
