//! Expanding Polytope Algorithm (EPA) for penetration depth calculation.
//!
//! It extends GJK: starting from GJK's triangle around the origin, it grows a convex polygon
//! inside the Minkowski difference towards the origin's nearest boundary.
use super::gjk::Simplex;
use crate::Vec2;
use crate::cast::unit;

const EPA_MAX_ITERATIONS: usize = 64;
/// EPA stops once the penetration it has found is no more than this fraction of the
/// polytope's size longer than the closest edge. Being relative, it works the same for tiny
/// and huge shapes.
const EPA_RELATIVE_TOLERANCE: f32 = 1e-5;
/// Where the support functions measure from far away, as those of a game's own shape under a
/// transformation that doesn't say how it turns do, from the world's origin, rounding in their
/// points outweighs that, so EPA also stops at this many units of f32 precision of those points.
const EPA_ROUNDING_TOLERANCE: f32 = 4.0 * f32::EPSILON;

/// An edge of the polytope, from its vertex of the same index to the next one.
#[derive(Debug, Clone, Copy)]
struct Edge {
    /// The unit normal, pointing out of the polytope.
    normal: Vec2,
    /// How far the edge's line is from the origin, negative if the origin is outside it.
    /// Infinite for an edge too short to have a direction, so it is never the closest.
    distance: f32,
}

impl Edge {
    fn new(from: Vec2, to: Vec2) -> Self {
        let edge = to - from;
        // The polytope is counter-clockwise, so its outside is on the edge's right.
        let normal = Vec2::new(edge.y, -edge.x);
        let length = normal.length();
        if length > 0.0 {
            let normal = normal / length;
            Self {
                normal,
                distance: normal.dot(from),
            }
        } else {
            Self {
                normal: Vec2::ZERO,
                distance: f32::INFINITY,
            }
        }
    }
}

/// Run the EPA algorithm to find penetration depth and direction.
///
/// `initial_simplex` is the triangle GJK found around the origin. The result is a direction
/// times how far the Minkowski difference reaches along it, so moving the shapes apart by it
/// leaves them touching. When EPA doesn't converge it is the shortest such vector found so
/// far: slightly longer than the penetration depth, but not shorter.
pub fn epa<F1, F2>(initial_simplex: Simplex, support_a: F1, support_b: F2) -> Vec2
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    penetration(initial_simplex, support_a, support_b)
        .map_or(Vec2::ZERO, |(normal, depth)| normal * depth)
}

/// [`epa`]'s direction, as a unit vector, and the depth along it, kept apart so that the
/// direction is there for shapes that only touch. `None` where GJK's simplex doesn't have a
/// direction: a single point, or three on a line, which happens only for shapes that touch.
pub(crate) fn penetration<F1, F2>(
    initial_simplex: Simplex,
    support_a: F1,
    support_b: F2,
) -> Option<(Vec2, f32)>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    // GJK only returns fewer points when its first one is the origin: the shapes touch.
    if initial_simplex.count() < 3 {
        return None;
    }
    let simplex = initial_simplex;
    let corners = [simplex.get(0), simplex.get(1), simplex.get(2)];
    expand(corners, None, support_a, support_b)
}

/// The way out of shapes that only touch, or that are apart or overlap by a rounding, where GJK's
/// simplex has no direction, or a way between their nearest points is that rounding: a unit normal and
/// the depth along it, as [`penetration`] has them. `None` where neither shape has any size.
///
/// As in 3D, EPA starts from a triangle as thick as the Minkowski difference, by [`thick_triangle`],
/// wherever the origin is. From there it grows toward the origin, though that is outside at first, as
/// each step takes the edge that the origin is the furthest out of.
pub(crate) fn touching<F1, F2>(support_a: F1, support_b: F2) -> Option<(Vec2, f32)>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    let (corners, least) = thick_triangle(&|dir| support_a(dir) - support_b(-dir))?;
    expand(corners, Some(least), support_a, support_b)
}

/// A triangle of points of the convex set that `support` describes, about as thick as the set: the
/// set's ends along the axis it is widest along, and its point furthest from the line through them.
/// Beside it, of the ways it was looked for along, the one along which the set reaches the least far,
/// and how far: where the set is flat, and the triangle with it, that is the way out of it. `None` if
/// the set is one point.
///
/// It takes `support` as a `dyn`, so that a build has one copy of it, not one for each pair, as only
/// shapes that touch take it.
fn thick_triangle(support: &dyn Fn(Vec2) -> Vec2) -> Option<([Vec2; 3], (Vec2, f32))> {
    let mut least = (Vec2::ZERO, f32::INFINITY);
    let mut ends = |dir: Vec2| {
        [dir, -dir].map(|dir| {
            let point = support(dir);
            let reach = point.dot(dir);
            if reach < least.1 {
                least = (dir, reach);
            }
            point
        })
    };
    let along = [Vec2::X, Vec2::Y].map(&mut ends);
    let [a, b] = (along.into_iter())
        .max_by(|[a, b], [c, d]| a.distance_squared(*b).total_cmp(&c.distance_squared(*d)))?;
    let normal = unit(b - a)?.perp();
    let [c, d] = ends(normal);
    let off = |p: Vec2| (p - a).dot(normal).abs();
    Some(([a, b, if off(c) >= off(d) { c } else { d }], least))
}

/// EPA from the triangle of `corners`, points of the Minkowski difference, as [`penetration`] and
/// [`touching`] have it, with the way out `best` found before it, if any. `best` itself if they are on a
/// line.
fn expand<F1, F2>(
    corners: [Vec2; 3],
    mut best: Option<(Vec2, f32)>,
    support_a: F1,
    support_b: F2,
) -> Option<(Vec2, f32)>
where
    F1: Fn(Vec2) -> Vec2,
    F2: Fn(Vec2) -> Vec2,
{
    // Minkowski difference support function, and the size of the points it is from
    let support = |dir: Vec2| -> (Vec2, f32) {
        let (a, b) = (support_a(dir), support_b(-dir));
        (a - b, a.abs().max(b.abs()).max_element())
    };
    let Some(mut polygon) = Polygon::new(corners) else {
        // Flat. GJK finds the last corner past the origin, off the others' line, unless the
        // origin is on the Minkowski difference's boundary: the shapes touch.
        return best;
    };

    // Every vertex is on the Minkowski difference's boundary, so the farthest one bounds the
    // penetration depth from above.
    let size = corners.iter().map(|v| v.length()).fold(0.0, f32::max);
    let relative_tolerance = EPA_RELATIVE_TOLERANCE * size;

    // The closest edge's distance is a lower bound on the penetration depth, and the support
    // point in its direction an upper one. EPA stops when they meet.
    let mut best_depth = best.map_or(f32::INFINITY, |(_, depth)| depth);

    for _ in 0..EPA_MAX_ITERATIONS {
        let Some(closest) = polygon.closest() else {
            break;
        };
        let edge = polygon.edges[closest];

        let (point, size) = support(edge.normal);
        let depth = point.dot(edge.normal);
        if depth < best_depth {
            best_depth = depth;
            best = Some((edge.normal, depth));
        }

        if best_depth - edge.distance <= relative_tolerance.max(EPA_ROUNDING_TOLERANCE * size) {
            break;
        }
        polygon.split(closest, point);
    }

    best
}

/// The polygon that [`expand`] grows inside the Minkowski difference, counter-clockwise.
///
/// It doesn't depend on the shapes' support functions, so that a build has one copy of it, where it has
/// one of [`expand`] for each pair. A release build has it inlined there even so: by calls, the way out of
/// two of a game's own boxes took 1.07 times as long.
struct Polygon {
    vertices: Vec<Vec2>,
    /// Each from the vertex of the same index to the next one.
    edges: Vec<Edge>,
}

impl Polygon {
    /// The triangle of `corners`, or `None` if they are on a line. It has room for every step's vertex, as
    /// growing its lists took the way out of two of a game's own boxes 1.3 times as long.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(corners: [Vec2; 3]) -> Option<Self> {
        // Wind the triangle counter-clockwise, judging by its corners.
        let [p0, p1, p2] = corners;
        let orientation = (p1 - p0).perp_dot(p2 - p0);
        if orientation == 0.0 || orientation.is_nan() {
            return None;
        }
        let mut vertices = Vec::with_capacity(corners.len() + EPA_MAX_ITERATIONS);
        vertices.extend(corners);
        if orientation < 0.0 {
            vertices.swap(1, 2);
        }
        let mut edges = Vec::with_capacity(vertices.capacity());
        edges.extend((0..3).map(|i| Edge::new(vertices[i], vertices[(i + 1) % 3])));
        Some(Self { vertices, edges })
    }

    /// The index of the edge closest to the origin, if any edge has a direction.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn closest(&self) -> Option<usize> {
        let mut closest = (f32::INFINITY, None);
        for (i, edge) in self.edges.iter().enumerate() {
            if edge.distance < closest.0 {
                closest = (edge.distance, Some(i));
            }
        }
        closest.1
    }

    /// Splits the edge at `closest` at the new vertex `point`.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn split(&mut self, closest: usize, point: Vec2) {
        let next = (closest + 1) % self.vertices.len();
        let (from, to) = (self.vertices[closest], self.vertices[next]);
        self.vertices.insert(closest + 1, point);
        self.edges[closest] = Edge::new(from, point);
        self.edges.insert(closest + 1, Edge::new(point, to));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithm::gjk::gjk;

    #[test]
    fn test_epa_circles_overlapping() {
        // Two circles with centers 1 unit apart, each with radius 1
        // Penetration should be ~1 unit
        let center_a = Vec2::new(0.0, 0.0);
        let radius_a = 1.0;
        let center_b = Vec2::new(1.0, 0.0);
        let radius_b = 1.0;

        let support_a = |dir: Vec2| center_a + dir.normalize_or_zero() * radius_a;
        let support_b = |dir: Vec2| center_b + dir.normalize_or_zero() * radius_b;

        let simplex = gjk(support_a, support_b).expect("Should collide");
        let penetration = epa(simplex, support_a, support_b);

        // Check that penetration is approximately 1.0 in the x direction
        assert!((penetration.length() - 1.0).abs() < 0.1);
        assert!((penetration.normalize().dot(Vec2::X) - 1.0).abs() < 0.1);
    }

    #[test]
    fn a_side_too_short_to_have_a_direction_is_never_the_closest() {
        // The square of the first side's length is less than an `f32` can be. The origin is on
        // the last one.
        let corners = [Vec2::ZERO, Vec2::new(1e-25, 0.0), Vec2::new(-1.0, 1.0)];
        let furthest = |dir: Vec2| {
            (corners.into_iter()).max_by(|p, q| p.dot(dir).total_cmp(&q.dot(dir)))
        };
        let support = |dir: Vec2| furthest(dir).expect("a triangle has corners");
        let (normal, depth) = expand(corners, None, support, |_| Vec2::ZERO).unwrap();
        assert!(depth.abs() < 1e-6, "{depth}");
        assert!(normal.dot(corners[2]).abs() < 1e-6, "{normal}");
        assert!((normal.length() - 1.0).abs() < 1e-6, "{normal}");
    }
}
