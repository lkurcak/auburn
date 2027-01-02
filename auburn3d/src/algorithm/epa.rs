//! Expanding Polytope Algorithm (EPA) for penetration depth calculation.
use super::gjk::Simplex;
use crate::Vec3;
use crate::cast::unit;

/// The most steps EPA takes.
pub(crate) const EPA_MAX_ITERATIONS: usize = 64;
/// The most steps EPA takes for a cast's way out of shapes that can be curved (`way_out`, in
/// `interactions/cast.rs`), which is held to the shortest: a ball or a capsule of a game's own
/// about a box's or a polyhedron's middle makes a set that is nearly a ball about the origin,
/// with a flat on it for each of the other's faces, and where two of those are nearly as near,
/// only EPA tells which is nearer, as the steps after it go down to the nearest face's normal
/// from where it stops, and stay. After 64 steps, it stopped on the further's side in 34 of
/// 400,000 such casts of the randomized suite's `deep` tests, the way out longer than their
/// slack allows, and in none after 128. Two of a game's own balls, whose overlaps come within
/// the tolerance at about 64 steps, take 1.05 times as long with it in `own3d`'s `cast` under a
/// `Transform3d`, and with it for `penetrates` too, which is held to 1% of the depth, 1.09
/// times in `penetrates`.
pub(crate) const EPA_CURVED_ITERATIONS: usize = 128;
/// EPA stops once the penetration it has found is no more than this fraction of the
/// polytope's size longer than the closest face. Being relative, it works the same for tiny
/// and huge shapes.
const EPA_RELATIVE_TOLERANCE: f32 = 1e-5;
/// Where the support functions measure from far away, as those of a game's own shape under a
/// transformation that doesn't say how it turns do, from the world's origin, rounding in their
/// points outweighs that, so EPA also stops at this many units of f32 precision of those points.
const EPA_ROUNDING_TOLERANCE: f32 = 4.0 * f32::EPSILON;

/// A triangle of the polytope.
#[derive(Debug, Clone, Copy)]
struct Face {
    /// Indices of the corners, counter-clockwise seen from outside the polytope.
    vertices: [usize; 3],
    /// `neighbors[k]` is the face across [`Face::edge`] `k`.
    neighbors: [usize; 3],
    /// The unit normal, pointing out of the polytope. Zero if the triangle is too thin to
    /// have a reliable one.
    normal: Vec3,
    /// How far the face's plane is from the origin, negative if the origin is outside it.
    /// Infinite for a degenerate face, or a removed one, so it is never the closest.
    distance: f32,
    removed: bool,
}

impl Face {
    fn new(points: &[Vec3], vertices: [usize; 3], neighbors: [usize; 3]) -> Self {
        let [a, b, c] = vertices.map(|i| points[i]);
        let (ab, ac) = (b - a, c - a);
        let cross = ab.cross(ac);
        let length_squared = cross.length_squared();
        // A cross product no bigger than its rounding error has no direction. NaN fails the
        // comparison too.
        let noise = f32::EPSILON * f32::EPSILON * ab.length_squared() * ac.length_squared();
        let (normal, distance) = if length_squared > noise {
            let normal = cross / length_squared.sqrt();
            (normal, normal.dot(a))
        } else {
            (Vec3::ZERO, f32::INFINITY)
        };
        Self {
            vertices,
            neighbors,
            normal,
            distance,
            removed: false,
        }
    }

    /// Edge `k` runs from corner `k` to the next one.
    fn edge(&self, k: usize) -> (usize, usize) {
        (self.vertices[k], self.vertices[(k + 1) % 3])
    }

    /// Which of its edges runs from vertex `from` to vertex `to`. Neighboring faces always share their edge
    /// in opposite directions.
    fn find_edge(&self, from: usize, to: usize) -> usize {
        (0..3)
            .find(|&k| self.edge(k) == (from, to))
            .expect("neighboring faces share an edge")
    }

    /// Whether `point` is in front of the face, or within `coplanar` of its plane: faces that
    /// have the new point on their plane go too, so that no new face is a sliver. A
    /// degenerate face always goes when its neighbor does.
    fn sees(&self, points: &[Vec3], point: Vec3, coplanar: f32) -> bool {
        self.normal == Vec3::ZERO || self.normal.dot(point - points[self.vertices[0]]) > -coplanar
    }
}

/// An edge on the horizon: the boundary between the faces a new point sees and those it
/// doesn't.
#[derive(Debug, Clone, Copy)]
struct HorizonEdge {
    from: usize,
    to: usize,
    /// The face that stays.
    outside: usize,
    /// The new face, from the edge to the new point, and before that, the removed one.
    inside: usize,
}

/// Run the EPA algorithm to find penetration depth and direction.
///
/// `initial_simplex` is the tetrahedron GJK found around the origin. The result is a
/// direction times how far the Minkowski difference reaches along it, so moving the shapes
/// apart by it leaves them touching. When EPA doesn't converge it is the shortest such vector
/// found so far: slightly longer than the penetration depth, but not shorter.
pub fn epa<F1, F2>(initial_simplex: Simplex, support_a: F1, support_b: F2) -> Vec3
where
    F1: Fn(Vec3) -> Vec3 + Copy,
    F2: Fn(Vec3) -> Vec3 + Copy,
{
    penetration(initial_simplex, support_a, support_b, EPA_MAX_ITERATIONS)
        .map_or(Vec3::ZERO, |(normal, depth)| normal * depth)
}

/// [`epa`]'s direction, as a unit vector, and the depth along it, kept apart so that the
/// direction is there for shapes that only touch, after `steps` steps at most. `None` where
/// GJK's simplex doesn't have a direction: fewer than four points, or four on a plane, which
/// happens only for shapes that touch.
///
/// Where shapes touch, GJK's points can be nearly on a plane, or three of them on a line, and rounding
/// turns the simplex's faces any way: the polytope breaks on its first step, or takes the same one over
/// and over. The way out was then half a cylinder's length along it, for a point that touches its side,
/// and for a pane that stands on a box's edge, 50 of a move's skins. So there, it starts again as
/// [`touching`] does, and the shorter of the two ways is it.
pub(crate) fn penetration<F1, F2>(
    initial_simplex: Simplex,
    support_a: F1,
    support_b: F2,
    steps: usize,
) -> Option<(Vec3, f32)>
where
    F1: Fn(Vec3) -> Vec3 + Copy,
    F2: Fn(Vec3) -> Vec3 + Copy,
{
    // GJK only returns fewer points when its first one is the origin: the shapes touch.
    if initial_simplex.count() < 4 {
        return None;
    }
    let simplex = initial_simplex;
    let corners = [simplex.get(0), simplex.get(1), simplex.get(2), simplex.get(3)];
    let (out, broke) = expand(corners, None, support_a, support_b, steps);
    if !broke {
        return out;
    }
    let again = touching(support_a, support_b, steps);
    match (out, again) {
        (Some((_, depth)), Some((_, less))) if less < depth => again,
        _ => out,
    }
}

/// The way out of shapes that only touch, or that are apart or overlap by a rounding, where GJK's
/// simplex has no direction, or a way between their nearest points is that rounding: a unit normal and
/// the depth along it, as [`penetration`] has them, after `steps` steps at most. `None` where neither
/// shape has any size.
///
/// The origin is then on the Minkowski difference's boundary, and which way is out there is a matter of
/// what the set is like, not of the origin's place in it. So EPA starts from a tetrahedron as thick as
/// the set, by [`thick_tetrahedron`], wherever the origin is. From there it grows toward the origin,
/// though that is outside at first, as each step takes the face that the origin is the furthest out of.
///
/// It was a ray through both shapes' middles, each the mean of its support points along the axes: on a
/// hull of few corners, those can all be on the face that touches, and the ray ran along it.
pub(crate) fn touching<F1, F2>(support_a: F1, support_b: F2, steps: usize) -> Option<(Vec3, f32)>
where
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
{
    let (corners, least) = thick_tetrahedron(&|dir| support_a(dir) - support_b(-dir))?;
    expand(corners, Some(least), support_a, support_b, steps).0
}

/// A tetrahedron of points of the convex set that `support` describes, about as thick as the set: the
/// set's ends along the axis it is widest along, its point furthest from the line through them, of four
/// square on to it, and the one furthest from the plane of those three. Beside it, of the ways it was
/// looked for along, the one along which the set reaches the least far, and how far: where the set is
/// flat, and the tetrahedron with it, that is the way out of it. `None` if the set is one point.
///
/// It takes `support` as a `dyn`, so that a build has one copy of it, not one for each pair, as only
/// shapes that touch take it.
fn thick_tetrahedron(support: &dyn Fn(Vec3) -> Vec3) -> Option<([Vec3; 4], (Vec3, f32))> {
    let mut least = (Vec3::ZERO, f32::INFINITY);
    let mut ends = |dir: Vec3| {
        [dir, -dir].map(|dir| {
            let point = support(dir);
            let reach = point.dot(dir);
            if reach < least.1 {
                least = (dir, reach);
            }
            point
        })
    };
    let further = |by: &dyn Fn(Vec3) -> f32, [p, q]: [Vec3; 2]| if by(p) >= by(q) { p } else { q };

    let along = [Vec3::X, Vec3::Y, Vec3::Z].map(&mut ends);
    let [a, b] = (along.into_iter())
        .max_by(|[a, b], [c, d]| a.distance_squared(*b).total_cmp(&c.distance_squared(*d)))?;
    let line = unit(b - a)?;
    let (u, v) = line.any_orthonormal_pair();
    let off_line = |p: Vec3| (p - a).cross(line).length_squared();
    let across = [u, v].map(|dir| further(&off_line, ends(dir)));
    let c = further(&off_line, across);
    let Some(normal) = unit(line.cross(c - a)) else {
        // A segment.
        return Some(([a, b, a, b], least));
    };
    let d = further(&|p| (p - a).dot(normal).abs(), ends(normal));
    Some(([a, b, c, d], least))
}

/// EPA from the tetrahedron of `corners`, points of the Minkowski difference, as [`penetration`] and
/// [`touching`] have it, with the way out `best` found before it, if any. `best` itself if they are on a
/// plane. Beside it, whether rounding broke the polytope, so that the way out is only the best so far.
fn expand<F1, F2>(
    corners: [Vec3; 4],
    mut best: Option<(Vec3, f32)>,
    support_a: F1,
    support_b: F2,
    steps: usize,
) -> (Option<(Vec3, f32)>, bool)
where
    F1: Fn(Vec3) -> Vec3,
    F2: Fn(Vec3) -> Vec3,
{
    // Minkowski difference support function, and the size of the points it is from
    let support = |dir: Vec3| -> (Vec3, f32) {
        let (a, b) = (support_a(dir), support_b(-dir));
        (a - b, a.abs().max(b.abs()).max_element())
    };
    let Some(mut polytope) = Polytope::new(corners, steps) else {
        // Flat. GJK finds the last corner past the origin, off the others' plane, unless the
        // origin is on the Minkowski difference's boundary: the shapes touch.
        return (best, false);
    };

    // Every vertex is on the Minkowski difference's boundary, so the farthest one bounds the
    // penetration depth from above.
    let size = corners.iter().map(|v| v.length()).fold(0.0, f32::max);
    let relative_tolerance = EPA_RELATIVE_TOLERANCE * size;

    // The closest face's distance is a lower bound on the penetration depth, and the support
    // point in its direction an upper one. EPA stops when they meet.
    let mut best_depth = best.map_or(f32::INFINITY, |(_, depth)| depth);

    for _ in 0..steps {
        let Some(closest) = polytope.closest() else {
            break;
        };
        let face = polytope.faces[closest];

        let (point, size) = support(face.normal);
        let depth = point.dot(face.normal);
        if depth < best_depth {
            best_depth = depth;
            best = Some((face.normal, depth));
        }

        let rounding = EPA_ROUNDING_TOLERANCE * size;
        if best_depth - face.distance <= relative_tolerance.max(rounding) {
            break;
        }
        if !polytope.reach(point, closest, rounding) {
            return (best, true);
        }
    }

    (best, false)
}

/// The polytope that [`expand`] grows inside the Minkowski difference.
///
/// It doesn't depend on the shapes' support functions, so that a build has one copy of it, where it has
/// one of [`expand`] for each pair. Inlined there, it took 1.03 times as long.
struct Polytope {
    points: Vec<Vec3>,
    /// Its faces, and the removed ones whose places are free.
    faces: Vec<Face>,
    /// The places of removed faces, which new ones take, so that [`closest`](Self::closest) looks at the
    /// polytope's own alone. With every face that it ever had, two of a game's own balls took 1.3 times as
    /// long.
    free: Vec<usize>,
    /// The edge of the hole that the newest point makes, before new faces close it.
    horizon: Vec<HorizonEdge>,
}

impl Polytope {
    /// The tetrahedron of `corners`, or `None` if they are on a plane. It has room for `steps` more points,
    /// and for the faces of a polytope of so many: growing its lists took the way out of two of a game's
    /// own boxes 1.2 times as long.
    fn new(corners: [Vec3; 4], steps: usize) -> Option<Self> {
        // Orient the tetrahedron by its corners, not by the origin, which can be on a face's
        // plane: the last corner goes behind the first face.
        let [p0, p1, p2, p3] = corners;
        let orientation = (p1 - p0).cross(p2 - p0).dot(p3 - p0);
        if orientation == 0.0 || orientation.is_nan() {
            return None;
        }
        let mut points = Vec::with_capacity(corners.len() + steps);
        points.extend(corners);
        if orientation > 0.0 {
            points.swap(1, 2);
        }
        let mut faces = Vec::with_capacity(2 * points.capacity());
        faces.extend([
            Face::new(&points, [0, 1, 2], [1, 2, 3]),
            Face::new(&points, [0, 3, 1], [3, 2, 0]),
            Face::new(&points, [1, 3, 2], [1, 3, 0]),
            Face::new(&points, [2, 3, 0], [2, 1, 0]),
        ]);
        Some(Self {
            points,
            faces,
            free: Vec::with_capacity(16),
            horizon: Vec::with_capacity(16),
        })
    }

    /// The face whose plane is closest to the origin, if any face is not degenerate.
    fn closest(&self) -> Option<usize> {
        let mut closest = (f32::INFINITY, None);
        for (i, face) in self.faces.iter().enumerate() {
            if face.distance < closest.0 {
                closest = (face.distance, Some(i));
            }
        }
        closest.1
    }

    /// Grows it to `point`, which is further out than the face at `closest`: removes the faces that see the
    /// point, those within `coplanar` of it too, and closes the hole with faces from its rim to the point.
    /// `false` if rounding broke it.
    fn reach(&mut self, point: Vec3, closest: usize, coplanar: f32) -> bool {
        // One of the face's own corners, and yet further out than the face: its normal is only rounding,
        // as a sliver's can be, and the corner would take its own place, step after step.
        let corners = self.faces[closest].vertices;
        if corners.iter().any(|&i| self.points[i] == point) {
            return false;
        }

        let index = self.points.len();
        self.points.push(point);
        self.horizon.clear();
        self.remove(closest);
        for k in 0..3 {
            self.carve(closest, k, coplanar);
        }
        if !is_loop(&self.horizon) {
            // Rounding made the visible faces something other than a disk. Patching that
            // would break the polytope, so settle for the best answer so far.
            return false;
        }

        // Each edge's new face goes in the place of a removed one, if one is left.
        for edge in &mut self.horizon {
            edge.inside = self.free.pop().unwrap_or_else(|| {
                self.faces.push(self.faces[closest]);
                self.faces.len() - 1
            });
        }
        let n = self.horizon.len();
        for (i, edge) in self.horizon.iter().enumerate() {
            let [next, previous] = [i + 1, i + n - 1].map(|i| self.horizon[i % n].inside);
            let corners = [edge.from, edge.to, index];
            let neighbors = [edge.outside, next, previous];
            self.faces[edge.inside] = Face::new(&self.points, corners, neighbors);
            let outside = &mut self.faces[edge.outside];
            let k = outside.find_edge(edge.to, edge.from);
            outside.neighbors[k] = edge.inside;
        }
        debug_assert!(self.is_closed(), "EPA's polytope has a hole");
        true
    }

    /// Takes the face at `i` out of the polytope, for a new one to take its place.
    fn remove(&mut self, i: usize) {
        self.faces[i].removed = true;
        self.faces[i].distance = f32::INFINITY;
        self.free.push(i);
    }

    /// Across edge `k` of the removed face `from`, removes the faces that see the newest point,
    /// and records the edges where it stops in `horizon`, in order around the hole.
    ///
    /// Each removed face goes on with the edges after the one it was entered by, so the horizon
    /// comes out counter-clockwise, each edge starting where the previous one ends.
    fn carve(&mut self, from: usize, k: usize, coplanar: f32) {
        let (a, b) = self.faces[from].edge(k);
        let next = self.faces[from].neighbors[k];
        if self.faces[next].removed {
            return;
        }
        let point = self.points[self.points.len() - 1];
        if self.faces[next].sees(&self.points, point, coplanar) {
            self.remove(next);
            let entered = self.faces[next].find_edge(b, a);
            self.carve(next, (entered + 1) % 3, coplanar);
            self.carve(next, (entered + 2) % 3, coplanar);
        } else {
            self.horizon.push(HorizonEdge {
                from: a,
                to: b,
                outside: next,
                inside: from,
            });
        }
    }

    /// Whether every face's neighbors are there too and share its edges, the other way round. Checked in
    /// debug builds.
    fn is_closed(&self) -> bool {
        let kept = self.faces.iter().enumerate().filter(|(_, face)| !face.removed);
        kept.into_iter().all(|(i, face)| {
            (0..3).all(|k| {
                let (from, to) = face.edge(k);
                let neighbor = &self.faces[face.neighbors[k]];
                !neighbor.removed
                    && (0..3).any(|j| neighbor.edge(j) == (to, from) && neighbor.neighbors[j] == i)
            })
        })
    }
}

/// Whether the horizon is one closed loop, so that new faces from it to the new point close
/// the polytope.
fn is_loop(horizon: &[HorizonEdge]) -> bool {
    horizon.len() >= 3
        && horizon
            .iter()
            .zip(horizon.iter().cycle().skip(1))
            .all(|(edge, next)| edge.to == next.from)
}

#[cfg(test)]
mod tests {
    use super::super::gjk::gjk;
    use super::*;

    #[test]
    fn test_epa_spheres_overlapping() {
        let center_a = Vec3::new(0.0, 0.0, 0.0);
        let radius_a = 1.0;
        let center_b = Vec3::new(1.0, 0.0, 0.0);
        let radius_b = 1.0;

        let support_a = |dir: Vec3| center_a + dir.normalize_or_zero() * radius_a;
        let support_b = |dir: Vec3| center_b + dir.normalize_or_zero() * radius_b;

        let simplex = gjk(support_a, support_b).expect("Should collide");
        let penetration = epa(simplex, support_a, support_b);

        // Check that penetration is approximately 1.0 in the x direction
        assert!(
            (penetration.length() - 1.0).abs() < 0.1,
            "penetration length: {:?}",
            penetration.length()
        );
        assert!(
            (penetration.normalize().dot(Vec3::X) - 1.0).abs() < 0.1,
            "penetration direction: {:?}",
            penetration
        );
    }
}
