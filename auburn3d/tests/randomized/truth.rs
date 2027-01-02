//! Exact ground truth, computed in f64 without the library: no support functions, no GJK.
//!
//! Spheres (and points, as spheres of radius 0), oriented boxes, capsules (and segments, as
//! capsules of radius 0) and convex polyhedra have closed forms: sphere against sphere by the
//! distance between centers, sphere against box in the box's frame, sphere against capsule by the
//! distance from its segment, sphere against polyhedron by the distance from its faces, capsule
//! against capsule by the distance between their segments, and the others, flat shapes and
//! segments, by the separating axis theorem, on their faces' normals and their edges' cross
//! products: 15 axes for two boxes, and 6 for a box and a segment. That is exact for overlap depth
//! and for whether they overlap; for separated shapes it gives no more than the distance, which
//! keeps "too close to call" conservative. A capsule that rounds its segment needs the distance
//! itself: the segment's from the box, by where along it that is least, or from the polyhedron's
//! ends and edges.
//!
//! A ball or a capsule that an uneven scale stretches, an ellipsoid swept along a segment, has no
//! closed form, but in the frame where it is round, a flat shape is still flat, and a rounded one is
//! stretched instead: so whether two overlap is one of the above, or how far a segment is from an
//! ellipsoid. How deep isn't, as lengths differ between the frames: it is the least that the set of the
//! moves that put one onto the other reaches along any way, found by a search, each way's reach
//! being exact ([`Truth::least_reach`]).
//!
//! A polyhedron's faces are found by brute force, once for each in its own frame. Where its points are all
//! in a plane, it is a polygon with a face on either side, and a prism of no height to the separating axes.
//!
//! Two shapes with no inside, as two panes or a pane and a point, overlap no deeper than a rounding, and go
//! through each other at one moment, which is where the path crosses the set of the moves that put one onto
//! the other ([`flat_sweep`]).

use glam::{DQuat, DVec2, DVec3};
use std::rc::Rc;

/// A shape in world space.
#[derive(Clone, Debug)]
pub enum Geometry {
    Sphere {
        center: DVec3,
        radius: f64,
    },
    Box {
        center: DVec3,
        /// Unit axes of the box's frame.
        axes: [DVec3; 3],
        half: [f64; 3],
    },
    /// The points within `radius` of the segment from `a` to `b`: a segment if it is 0.
    Capsule {
        a: DVec3,
        b: DVec3,
        radius: f64,
    },
    /// The points of an ellipsoid put about each point of the segment from `a` to `b`: a capsule that
    /// an uneven scale stretches, or a ball, whose `a` is its `b`.
    Stretched {
        a: DVec3,
        b: DVec3,
        round: Ellipsoid,
    },
    /// A convex polyhedron: see [`Polyhedron`].
    Polyhedron(Polyhedron),
    /// The disks of `radius` about each point of the segment from `a` to `b`, square on to it.
    Cylinder {
        a: DVec3,
        b: DVec3,
        radius: f64,
    },
}

/// An ellipsoid about the origin: the unit ball, stretched.
#[derive(Clone, Copy, Debug)]
pub struct Ellipsoid {
    /// Unit vectors along its axes, square on to each other.
    axes: [DVec3; 3],
    /// How far it reaches along each.
    half: [f64; 3],
}

impl Ellipsoid {
    /// The unit ball, by the linear map that takes x, y and z to `columns`. A turn of the ball before
    /// the map changes nothing, so it is turned until they are square on to each other, by Jacobi's
    /// rotations, two at a time.
    pub fn new(mut columns: [DVec3; 3]) -> Self {
        for (i, j) in [(0, 1), (0, 2), (1, 2)].into_iter().cycle().take(36) {
            let (p, q) = (columns[i], columns[j]);
            let dot = p.dot(q);
            if dot != 0.0 {
                let zeta = (q.length_squared() - p.length_squared()) / (2.0 * dot);
                let tan = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                let cos = 1.0 / (1.0 + tan * tan).sqrt();
                (columns[i], columns[j]) = ((p - q * tan) * cos, (q + p * tan) * cos);
            }
        }
        Self {
            axes: columns.map(DVec3::normalize),
            half: columns.map(DVec3::length),
        }
    }

    /// Where `v` is in the frame where it is the unit ball.
    fn unstretch(&self, v: DVec3) -> DVec3 {
        DVec3::from(std::array::from_fn(|i| v.dot(self.axes[i]) / self.half[i]))
    }

    /// Where `v`, in the frame where it is the unit ball, is.
    fn stretch(&self, v: DVec3) -> DVec3 {
        let v = v.to_array();
        (0..3).map(|i| self.axes[i] * (self.half[i] * v[i])).sum()
    }

    /// The least it reaches along any way.
    fn least(&self) -> f64 {
        DVec3::from(self.half).min_element()
    }

    /// The most it reaches along any way.
    fn most(&self) -> f64 {
        DVec3::from(self.half).max_element()
    }

    /// How far it reaches along the unit vector `n`.
    pub fn reach_along(&self, n: DVec3) -> f64 {
        DVec3::from(std::array::from_fn(|i| self.half[i] * self.axes[i].dot(n))).length()
    }

    /// Its point nearest to `x`: `x` itself if it is inside.
    ///
    /// The way from the nearest point to `x` goes along the normal there, by some `t` times the
    /// gradient, which puts the point at `h² y / (h² + t)` along each axis, for `y` of `x` and a half
    /// length `h`. It is on the surface at the one `t` above zero where the sum of the squares of
    /// `h y / (h² + t)` is 1. That sum falls ever slower as `t` grows, so Newton's method goes up to
    /// it from below, from where its largest term is 1.
    fn nearest(&self, x: DVec3) -> DVec3 {
        let (h, y) = (self.half, self.axes.map(|axis| x.dot(axis)));
        let terms =
            |t: f64| -> [f64; 3] { std::array::from_fn(|i| h[i] * y[i] / (h[i] * h[i] + t)) };
        if terms(0.0).iter().map(|q| q * q).sum::<f64>() <= 1.0 {
            return x;
        }
        let mut t = (0..3).fold(0.0, |t: f64, i| t.max(h[i] * y[i].abs() - h[i] * h[i]));
        for _ in 0..50 {
            let q = terms(t);
            let over = q.iter().map(|q| q * q).sum::<f64>() - 1.0;
            let slope: f64 = (0..3).map(|i| 2.0 * q[i] * q[i] / (h[i] * h[i] + t)).sum();
            let next = t + over / slope;
            if over <= 0.0 || next == t {
                break;
            }
            t = next;
        }
        let q = terms(t);
        (0..3).map(|i| self.axes[i] * (h[i] * q[i])).sum()
    }

    /// How far along the segment from `p` to `q`, from 0 to 1, it is nearest: its distance from a
    /// point is convex along it, and grows as the way out of the nearest point to it goes along it.
    fn nearest_along(&self, (p, q): (DVec3, DVec3)) -> f64 {
        let e = q - p;
        if e == DVec3::ZERO {
            return 0.0;
        }
        let grows = |s: f64| {
            let x = p + e * s;
            (x - self.nearest(x)).dot(e)
        };
        least_along(grows)
    }

    /// How far it is from the segment from `p` to `q`: 0 if they meet.
    fn segment_distance(&self, (p, q): (DVec3, DVec3)) -> f64 {
        let x = p + (q - p) * self.nearest_along((p, q));
        (x - self.nearest(x)).length()
    }

    /// How far it, put about each point of the segment from `a` to `b`, is from the segment from `p`
    /// to `q`: 0 if they meet. As far as it is, about the origin, from the parallelogram of the moves
    /// from a point of the first segment to one of the second: from a side of it, or from inside it,
    /// where the way there is square on to both segments.
    fn swept_distance(&self, (a, b): (DVec3, DVec3), (p, q): (DVec3, DVec3)) -> f64 {
        let corners = [p - a, q - a, q - b, p - b];
        if a == b || p == q {
            return self.segment_distance((corners[0], corners[2]));
        }
        let (e, f) = (corners[1] - corners[0], corners[3] - corners[0]);
        let n = e.cross(f);
        // Parallel segments' parallelogram is one of its sides.
        if n.length() > 1e-9 * e.length() * f.length() {
            let n = n.normalize();
            let n = if n.dot(corners[0]) < 0.0 { -n } else { n };
            let (plane, reach) = (n.dot(corners[0]), self.reach_along(n));
            // The point of the ellipsoid furthest along the normal, across from the plane, or where the
            // plane cuts it, the middle of the cut.
            let furthest = (0..3)
                .map(|i| self.axes[i] * (self.half[i] * self.half[i] * self.axes[i].dot(n)))
                .sum::<DVec3>()
                / reach;
            let foot = if plane > reach {
                furthest + n * (plane - reach)
            } else {
                furthest * (plane / reach)
            };
            let d = foot - corners[0];
            let area = e.cross(f).dot(n);
            let (s, t) = (d.cross(f).dot(n) / area, e.cross(d).dot(n) / area);
            if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) {
                return (plane - reach).max(0.0);
            }
        }
        (0..4)
            .map(|i| self.segment_distance((corners[i], corners[(i + 1) % 4])))
            .fold(f64::INFINITY, f64::min)
    }
}

thread_local! {
    /// The cube from -1 to 1 along each axis, its corners in the order of [`box_corners`].
    static CUBE: Polyhedron = Polyhedron::new(box_corners(DVec3::ZERO, &DVec3::AXES, &[1.0; 3]));
}

/// The corners of a box.
fn box_corners(center: DVec3, axes: &[DVec3; 3], half: &[f64; 3]) -> Vec<DVec3> {
    (0..8)
        .map(|i| {
            (0..3).fold(center, |p, k| {
                let sign = if i >> k & 1 == 0 { -1.0 } else { 1.0 };
                p + axes[k] * (sign * half[k])
            })
        })
        .collect()
}

/// A convex polyhedron, by its faces: each one the points in a plane that has all the others
/// behind it, a convex polygon, and each edge between two of them once.
#[derive(Clone, Debug)]
pub struct Polyhedron {
    points: Vec<DVec3>,
    /// Each face's unit normal, out of it, and how far along it the face is, as `faces` has them.
    planes: Vec<(DVec3, f64)>,
    /// Its faces and edges, by its points' indices, which stay as a transformation moves them.
    faces: Rc<[Face]>,
    edges: Rc<[Edge]>,
    /// How far from a face's plane a point is in it: 1e-9 of how far the points reach from the
    /// origin.
    eps: f64,
}

/// A face of a [`Polyhedron`], by its points' indices.
#[derive(Debug)]
struct Face {
    /// Its corners, in order around it.
    corners: Vec<usize>,
    /// The largest triangle of its corners, whose normal is the face's.
    triangle: [usize; 3],
}

/// An edge of a [`Polyhedron`]: its ends, by their indices, and the faces it is a side of.
#[derive(Debug)]
struct Edge {
    ends: (usize, usize),
    faces: Vec<usize>,
}

impl Polyhedron {
    /// The hull of `points`, by brute force: each triangle of them with all the others behind it,
    /// or in its plane, is in a face, and the face is the points in its plane, as the corners of
    /// their hull in it, with the normal of its largest triangle. Points in general position, as
    /// no four in a plane, make no other faces than those triangles.
    ///
    /// A point is in a triangle's plane within 1e-9 of how far the points reach from the origin,
    /// a rounding of the corners of a face in a plane exactly in a shape's own frame, once they
    /// are put in the world. Strictly, rounding left out such faces of the benchmarks' ramps, and
    /// had their casts 1.07 off (#120).
    ///
    /// Points all in a plane are a polygon, with a face on either side. In a line, they have none.
    pub fn new(points: Vec<DVec3>) -> Self {
        let n = points.len();
        let eps = 1e-9 * reach(&points);
        if let Some(polygon) = polygon(&points, eps) {
            let ends = |c: usize| (polygon[c], polygon[(c + 1) % polygon.len()]);
            let edges = (0..polygon.len()).map(|c| Edge {
                ends: ends(c),
                faces: vec![0, 1],
            });
            let edges: Vec<Edge> = edges.collect();
            let (triangle, _) = largest_triangle(&points);
            let [i, j, k] = triangle;
            let sides = [[i, j, k], [i, k, j]].map(|triangle| Face {
                corners: polygon.clone(),
                triangle,
            });
            return Self::with_faces(points, sides.into(), edges.into());
        }
        // Each face by the points in its plane, with its largest triangle's normal, not yet
        // normalized.
        let mut planes: Vec<(Vec<usize>, [usize; 3], DVec3)> = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    let cross = (points[j] - points[i]).cross(points[k] - points[i]);
                    let normal = cross.normalize();
                    // Whether a point is behind the plane, and one beyond it: most triangles have
                    // both, which a few points show.
                    let (mut behind, mut beyond) = (false, false);
                    for l in 0..n {
                        let b = (points[l] - points[i]).dot(normal);
                        behind |= b < -eps;
                        beyond |= b > eps;
                        if behind && beyond {
                            break;
                        }
                    }
                    if behind == beyond {
                        continue;
                    }
                    let in_plane: Vec<usize> = (0..n)
                        .filter(|&l| (points[l] - points[i]).dot(normal).abs() <= eps)
                        .collect();
                    match planes.iter_mut().find(|(face, ..)| *face == in_plane) {
                        Some((_, largest, normal)) if normal.length() < cross.length() => {
                            (*largest, *normal) = ([i, j, k], cross);
                        }
                        Some(_) => {}
                        None => planes.push((in_plane, [i, j, k], cross)),
                    }
                }
            }
        }
        let faces: Vec<Face> = (planes.into_iter())
            .map(|(in_plane, triangle, cross)| Face {
                corners: match in_plane.len() {
                    3 => triangle.to_vec(),
                    _ => hull_in_plane(&points, &in_plane, cross.normalize()),
                },
                triangle,
            })
            .collect();
        let mut edges: Vec<Edge> = Vec::new();
        for (f, face) in faces.iter().enumerate() {
            let corners = &face.corners;
            for (c, &a) in corners.iter().enumerate() {
                let b = corners[(c + 1) % corners.len()];
                let ends = (a.min(b), a.max(b));
                match edges.iter_mut().find(|edge| edge.ends == ends) {
                    Some(edge) => edge.faces.push(f),
                    None => edges.push(Edge {
                        ends,
                        faces: vec![f],
                    }),
                }
            }
        }
        Self::with_faces(points, faces.into(), edges.into())
    }

    /// The same polyhedron, its points moved to `points`, as a shape's transformation moves them,
    /// which keeps it convex, and its faces and edges.
    ///
    /// The randomized suite finds each polyhedron's faces once, in its own frame, and places them
    /// for each scene: found by brute force in each, they took most of `penetrates`' time, which
    /// draws up to 50 scenes for each that overlaps, 17 µs a scene in a debug build, and 79 for a
    /// prism of six sides.
    pub fn placed(&self, points: Vec<DVec3>) -> Self {
        Self::with_faces(points, self.faces.clone(), self.edges.clone())
    }

    /// Whether it has no inside: it is a polygon, or if it has no faces, a segment or a point.
    fn is_flat(&self) -> bool {
        self.faces.len() < 4
    }

    /// The polyhedron of `points` with `faces` and `edges`: each face's normal is its largest
    /// triangle's, away from the middle of the points, which is inside, but for a polygon's, whose
    /// triangles go round its two sides the one way and the other.
    fn with_faces(points: Vec<DVec3>, faces: Rc<[Face]>, edges: Rc<[Edge]>) -> Self {
        let middle = points.iter().sum::<DVec3>() / points.len() as f64;
        let solid = faces.len() >= 4;
        let planes = (faces.iter())
            .map(|face| {
                let [a, b, c] = face.triangle.map(|i| points[i]);
                let normal = (b - a).cross(c - a).normalize();
                let normal = if solid && normal.dot(a - middle) < 0.0 {
                    -normal
                } else {
                    normal
                };
                (normal, normal.dot(a))
            })
            .collect();
        Self {
            eps: 1e-9 * reach(&points),
            points,
            planes,
            faces,
            edges,
        }
    }

    /// The least and the greatest corners of the box along the axes that holds it.
    pub fn bounds(&self) -> (DVec3, DVec3) {
        (self.points.iter()).fold((self.points[0], self.points[0]), |(lo, hi), &p| {
            (lo.min(p), hi.max(p))
        })
    }

    /// Whether it has `n` vertices, each at least `margin` from the plane of each face it isn't
    /// a corner of, as it isn't once four of them are close to a plane, and each face a triangle.
    pub fn is_in_general_position(&self, n: usize, margin: f64) -> bool {
        let corners: Vec<usize> = (0..self.points.len())
            .filter(|i| self.faces.iter().any(|f| f.corners.contains(i)))
            .collect();
        corners.len() == n
            && (self.faces.iter().zip(&self.planes)).all(|(f, &(normal, d))| {
                f.corners.len() == 3
                    && (0..self.points.len())
                        .filter(|i| !f.corners.contains(i))
                        .all(|i| normal.dot(self.points[i]) - d <= -margin)
            })
    }

    /// How far beyond the furthest of its faces' planes `x` is: minus how deep it is if it is
    /// inside.
    fn beyond(&self, x: DVec3) -> f64 {
        (self.planes.iter())
            .map(|&(normal, d)| normal.dot(x) - d)
            .fold(f64::NEG_INFINITY, f64::max)
    }

    /// Its point nearest to `x`: `x` itself if it is inside, and outside, the nearest of the
    /// faces whose plane `x` is beyond, within `eps`. The nearest point is on one: `x` less it is
    /// in the cone of the normals of the faces it is on, so it goes along one of them.
    fn nearest(&self, x: DVec3) -> DVec3 {
        if self.beyond(x) <= 0.0 && !self.is_flat() {
            return x;
        }
        (self.faces.iter().zip(&self.planes))
            .filter(|&(_, &(normal, d))| normal.dot(x) - d >= -self.eps)
            .map(|(face, &plane)| self.nearest_on_face(x, face, plane))
            .min_by(|p, q| (*p - x).length().total_cmp(&(*q - x).length()))
            .expect("a point outside is beyond a face")
    }

    /// The point of `face`, in `plane`, nearest to `x`: where `x` is across it, if that is in it,
    /// and if not, on a side of it.
    fn nearest_on_face(&self, x: DVec3, face: &Face, (normal, d): (DVec3, f64)) -> DVec3 {
        let on_plane = x - normal * (normal.dot(x) - d);
        let corners = &face.corners;
        let sides = (0..corners.len()).map(|c| {
            let next = corners[(c + 1) % corners.len()];
            (self.points[corners[c]], self.points[next])
        });
        // On the same side of each side, whichever way round they go.
        let mut turns = (sides.clone()).map(|(p, q)| (q - p).cross(on_plane - p).dot(normal));
        if turns.clone().all(|t| t >= 0.0) || turns.all(|t| t <= 0.0) {
            return on_plane;
        }
        sides
            .map(|(p, q)| nearest_on_segment(x, p, q))
            .min_by(|p, q| (*p - x).length().total_cmp(&(*q - x).length()))
            .expect("a face has sides")
    }

    /// How far `x` is inside it: negative outside it.
    fn depth_of(&self, x: DVec3) -> f64 {
        let beyond = self.beyond(x);
        if beyond <= 0.0 && !self.is_flat() {
            -beyond
        } else {
            -(self.nearest(x) - x).length()
        }
    }

    /// The directions of its edges, each once, either way round.
    fn edge_directions(&self) -> Vec<DVec3> {
        let mut directions: Vec<DVec3> = Vec::new();
        for edge in self.edges.iter() {
            let (a, b) = edge.ends;
            let u = (self.points[b] - self.points[a]).normalize();
            if directions.iter().all(|v| u.cross(*v).length() > 1e-9) {
                directions.push(u);
            }
        }
        directions
    }

    /// How far the segment from `p` to `q`, apart from it, is from it: the nearest point of the
    /// segment is an end, or the segment is nearest to an edge, as where it is parallel to a face,
    /// it is as near to a side of it. That edge is a side of a face whose plane the segment's
    /// nearest point is beyond, as [`Self::nearest`] has it, and so an end, within `eps`: only
    /// those edges count.
    fn segment_distance(&self, (p, q): (DVec3, DVec3)) -> f64 {
        let facing: Vec<bool> = (self.planes.iter())
            .map(|&(normal, d)| normal.dot(p).max(normal.dot(q)) - d >= -self.eps)
            .collect();
        let ends = [p, q].map(|x| (self.nearest(x) - x).length());
        (self.edges.iter())
            .filter(|edge| edge.faces.iter().any(|&f| facing[f]))
            .map(|edge| {
                let (a, b) = edge.ends;
                segment_distance((p, q), (self.points[a], self.points[b]))
            })
            .fold(ends[0].min(ends[1]), f64::min)
    }
}

/// How far `points` reach from the origin along any axis.
fn reach(points: &[DVec3]) -> f64 {
    (points.iter()).fold(0.0, |reach, p| reach.max(p.abs().max_element()))
}

/// The largest triangle of `points`, by their indices, and the cross product of its sides: 0 if the
/// points are in a line.
fn largest_triangle(points: &[DVec3]) -> ([usize; 3], DVec3) {
    let n = points.len();
    let mut largest = ([0; 3], DVec3::ZERO);
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let cross = (points[j] - points[i]).cross(points[k] - points[i]);
                if cross.length_squared() > largest.1.length_squared() {
                    largest = ([i, j, k], cross);
                }
            }
        }
    }
    largest
}

/// The corners of the hull of `points` if they are all within `eps` of a plane, and not in a line.
fn polygon(points: &[DVec3], eps: f64) -> Option<Vec<usize>> {
    let ([i, ..], cross) = largest_triangle(points);
    let normal = cross.try_normalize()?;
    (points.iter())
        .all(|p| (*p - points[i]).dot(normal).abs() <= eps)
        .then(|| hull_in_plane(points, &(0..points.len()).collect::<Vec<_>>(), normal))
}

/// The corners of the hull of the points `in_plane` of `points`, seen along the unit vector `normal`,
/// counterclockwise from where it points: Andrew's monotone chain, in the plane across it, which leaves
/// out a point on a side.
fn hull_in_plane(points: &[DVec3], in_plane: &[usize], normal: DVec3) -> Vec<usize> {
    let u = normal.any_orthonormal_vector();
    let w = normal.cross(u);
    // With 0.0 added, as the order below has -0.0 before it, and of points in a line would lose an end.
    let mut flat: Vec<(DVec2, usize)> = (in_plane.iter())
        .map(|&i| {
            (
                DVec2::new(points[i].dot(u), points[i].dot(w)) + DVec2::ZERO,
                i,
            )
        })
        .collect();
    flat.sort_by(|(p, _), (q, _)| p.x.total_cmp(&q.x).then(p.y.total_cmp(&q.y)));
    let turns_left = |o: DVec2, a: DVec2, b: DVec2| (a - o).perp_dot(b - o) > 0.0;
    let mut hull: Vec<(DVec2, usize)> = Vec::new();
    for pass in [flat.clone(), flat.into_iter().rev().collect()] {
        let start = hull.len();
        for p in pass {
            while hull.len() >= start + 2
                && !turns_left(hull[hull.len() - 2].0, hull[hull.len() - 1].0, p.0)
            {
                hull.pop();
            }
            hull.push(p);
        }
        // The last point of each half is the first of the other.
        hull.pop();
    }
    hull.into_iter().map(|(_, i)| i).collect()
}

/// A shape as the separating axis theorem takes it: its points, which its span along an axis is
/// between, and the directions of its faces' normals and of its edges.
struct Hull {
    points: Vec<DVec3>,
    faces: Vec<DVec3>,
    edges: Vec<DVec3>,
}

impl Hull {
    fn of(shape: &Geometry) -> Option<Self> {
        match shape {
            Geometry::Box { center, axes, half } => Some(Self {
                points: box_corners(*center, axes, half),
                faces: axes.to_vec(),
                edges: axes.to_vec(),
            }),
            Geometry::Polyhedron(poly) => {
                let mut faces: Vec<DVec3> = poly.planes.iter().map(|&(normal, _)| normal).collect();
                let mut edges = poly.edge_directions();
                // A polygon is a prism of no height, whose sides' normals are in its plane.
                if poly.is_flat() {
                    let normal = faces[0];
                    faces.extend(edges.iter().map(|edge| normal.cross(*edge)));
                    edges.push(normal);
                }
                Some(Self {
                    points: poly.points.clone(),
                    faces,
                    edges,
                })
            }
            // A segment, which has no faces, and a point, which has no edges either.
            Geometry::Capsule { a, b, .. } | Geometry::Stretched { a, b, .. } => Some(Self {
                points: vec![*a, *b],
                faces: Vec::new(),
                edges: (*b - *a).try_normalize().into_iter().collect(),
            }),
            Geometry::Sphere { .. } | Geometry::Cylinder { .. } => None,
        }
    }

    fn span(&self, l: DVec3) -> (f64, f64) {
        (self.points.iter()).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.dot(l)), hi.max(p.dot(l)))
        })
    }
}

/// The separating axes of two shapes, each with both shapes' spans along it: their faces'
/// normals, and their edges' cross products, but for those of parallel edges.
fn separating_axes(a: &Hull, b: &Hull) -> Vec<Axis> {
    let mut axes: Vec<DVec3> = a.faces.iter().chain(&b.faces).copied().collect();
    for u in &a.edges {
        for v in &b.edges {
            let c = u.cross(*v);
            if c.length() > 1e-9 {
                axes.push(c.normalize());
            }
        }
    }
    (axes.into_iter())
        .map(|l| Axis {
            l,
            a: a.span(l),
            b: b.span(l),
        })
        .collect()
}

/// A separating axis, `l`, and the spans along it of the first shape, at rest, and the second.
#[derive(Clone, Copy)]
struct Axis {
    l: DVec3,
    a: (f64, f64),
    b: (f64, f64),
}

/// The smallest overlap along `axes` once the first shape is moved by `offset`; negative when
/// one separates them.
fn overlap(axes: &[Axis], offset: DVec3) -> f64 {
    (axes.iter())
        .map(|axis| {
            let shift = offset.dot(axis.l);
            (axis.a.1 + shift - axis.b.0).min(axis.b.1 - axis.a.0 - shift)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Two shapes, ready to answer depth and sweep questions about moving the first one.
pub struct Truth {
    a: Geometry,
    b: Geometry,
    /// Their separating axes, if one is a polyhedron and the other has flat faces or is a
    /// segment.
    axes: Vec<Axis>,
    /// What finds how deep they are if either is stretched.
    stretched: Option<Stretched>,
    /// What finds how deep they are if either is a cylinder.
    cylinders: Option<Cylinders>,
}

/// What [`Truth`] takes two shapes by where either is a cylinder.
struct Cylinders {
    ways: Ways,
    /// Whether both are, so that a rim can touch a rim along any way.
    both: bool,
}

/// The ways along which two shapes can be the least deep, but for those where both are round every
/// way: across a face of either, or a circle square on to an edge.
struct Ways {
    /// The unit normals of the faces of the two shapes' cores, and the cross products of their edges.
    normals: Vec<DVec3>,
    /// The directions of the edges.
    edges: Vec<DVec3>,
}

impl Ways {
    fn new(faces: Vec<DVec3>, edges: [&[DVec3]; 2]) -> Self {
        let [a, b] = edges;
        let crosses = a.iter().flat_map(|u| b.iter().map(move |v| u.cross(*v)));
        let crosses = crosses.filter(|c| c.length() > 1e-9).map(DVec3::normalize);
        Self {
            normals: faces.into_iter().chain(crosses).collect(),
            edges: a.iter().chain(b).copied().collect(),
        }
    }
}

/// What [`Truth`] takes two shapes by where either is stretched.
struct Stretched {
    /// The frame where one of them is round, and the two in it, where neither of them is round as
    /// they are.
    frame: Option<(Ellipsoid, Box<Truth>)>,
    /// The least that a length of 1 in the frame can be out of it.
    least: f64,
    /// The most that it can be.
    most: f64,
    /// The radius there of the one that is round.
    radius: f64,
    ways: Ways,
}

/// What happens when the first shape moves along a line, over all of time.
pub struct Sweep {
    /// The deepest overlap along the line; negative when the shapes never touch.
    pub max_depth: f64,
    /// When the shapes overlap, as `(entry, exit)`.
    pub overlap: Option<(f64, f64)>,
}

impl Geometry {
    /// Its middle: a ball's or a box's center, the middle of a capsule's segment, and the mean of a
    /// polyhedron's points.
    pub fn center(&self) -> DVec3 {
        match self {
            Geometry::Sphere { center, .. } | Geometry::Box { center, .. } => *center,
            Geometry::Capsule { a, b, .. }
            | Geometry::Stretched { a, b, .. }
            | Geometry::Cylinder { a, b, .. } => 0.5 * (*a + *b),
            Geometry::Polyhedron(poly) => {
                poly.points.iter().sum::<DVec3>() / poly.points.len() as f64
            }
        }
    }

    /// The least and the greatest corner of the box around it, along the world's axes.
    pub fn bounds(&self) -> (DVec3, DVec3) {
        match self {
            Geometry::Sphere { center, radius } => (*center - *radius, *center + *radius),
            Geometry::Box { center, axes, half } => {
                let reach = (0..3).fold(DVec3::ZERO, |sum, i| sum + axes[i].abs() * half[i]);
                (*center - reach, *center + reach)
            }
            Geometry::Capsule { a, b, radius } => (a.min(*b) - *radius, a.max(*b) + *radius),
            Geometry::Stretched { a, b, round } => {
                let reach = DVec3::from(DVec3::AXES.map(|axis| round.reach_along(axis)));
                (a.min(*b) - reach, a.max(*b) + reach)
            }
            Geometry::Polyhedron(poly) => poly.bounds(),
            Geometry::Cylinder { a, b, radius } => {
                let axis = (*b - *a).normalize();
                let reach = DVec3::from(DVec3::AXES.map(|way| radius * across(way, axis)));
                (a.min(*b) - reach, a.max(*b) + reach)
            }
        }
    }

    /// How far it reaches from its [`center`](Self::center).
    pub fn reach(&self) -> f64 {
        match self {
            Geometry::Sphere { radius, .. } => *radius,
            Geometry::Box { half, .. } => DVec3::from(*half).length(),
            Geometry::Capsule { a, b, radius } => 0.5 * (*b - *a).length() + radius,
            Geometry::Stretched { a, b, round } => 0.5 * (*b - *a).length() + round.most(),
            Geometry::Cylinder { a, b, radius } => (0.5 * (*b - *a).length()).hypot(*radius),
            Geometry::Polyhedron(poly) => (poly.points.iter())
                .map(|p| (*p - self.center()).length())
                .fold(0.0, f64::max),
        }
    }

    /// How far it reaches along the unit vector `n` from its center.
    fn reach_along(&self, n: DVec3) -> f64 {
        match self {
            Geometry::Sphere { radius, .. } => *radius,
            Geometry::Box { axes, half, .. } => {
                (0..3).map(|i| half[i] * axes[i].dot(n).abs()).sum()
            }
            Geometry::Capsule { a, b, radius } => 0.5 * (*b - *a).dot(n).abs() + radius,
            Geometry::Stretched { a, b, round } => {
                0.5 * (*b - *a).dot(n).abs() + round.reach_along(n)
            }
            Geometry::Polyhedron(poly) => {
                let center = self.center();
                (poly.points.iter())
                    .map(|p| (*p - center).dot(n))
                    .fold(f64::NEG_INFINITY, f64::max)
            }
            Geometry::Cylinder { a, b, radius } => {
                let e = *b - *a;
                0.5 * e.dot(n).abs() + radius * across(n, e.normalize())
            }
        }
    }

    /// How far it is rounded, the same every way: a sphere's or a capsule's radius.
    pub fn radius(&self) -> f64 {
        match self {
            Geometry::Sphere { radius, .. } | Geometry::Capsule { radius, .. } => *radius,
            Geometry::Box { .. }
            | Geometry::Polyhedron(_)
            | Geometry::Stretched { .. }
            | Geometry::Cylinder { .. } => 0.0,
        }
    }

    /// The radius of what of it curves without being stretched: how far it is rounded, or a cylinder's
    /// side.
    pub fn curve(&self) -> f64 {
        match self {
            Geometry::Cylinder { radius, .. } => *radius,
            _ => self.radius(),
        }
    }

    /// The largest radius that a stretched shape curves by, across its shortest axis along its longest:
    /// 0 if it isn't stretched.
    pub fn flattest(&self) -> f64 {
        self.ellipsoid()
            .map_or(0.0, |round| round.most().powi(2) / round.least())
    }

    /// What rounds it, if it is stretched.
    pub fn ellipsoid(&self) -> Option<Ellipsoid> {
        match self {
            Geometry::Stretched { round, .. } => Some(*round),
            _ => None,
        }
    }

    /// The same shape, stretched by `round`, in the frame where `round` is the unit ball: a ball or a
    /// capsule of radius 1.
    fn rounded(&self, round: &Ellipsoid) -> Self {
        let Geometry::Stretched { a, b, .. } = self else {
            unreachable!("a shape that isn't stretched");
        };
        let (a, b) = (round.unstretch(*a), round.unstretch(*b));
        if a == b {
            Geometry::Sphere {
                center: a,
                radius: 1.0,
            }
        } else {
            Geometry::Capsule { a, b, radius: 1.0 }
        }
    }

    /// The same shape in the frame where `round` is the unit ball: a rounded one is stretched there.
    fn in_frame_of(&self, round: &Ellipsoid) -> Self {
        let to = |p: DVec3| round.unstretch(p);
        let stretched = |a: DVec3, b: DVec3, columns: [DVec3; 3]| Geometry::Stretched {
            a: to(a),
            b: to(b),
            round: Ellipsoid::new(columns.map(to)),
        };
        match self {
            Geometry::Sphere { center, radius } if *radius > 0.0 => {
                stretched(*center, *center, DVec3::AXES.map(|axis| axis * *radius))
            }
            Geometry::Capsule { a, b, radius } if *radius > 0.0 => {
                stretched(*a, *b, DVec3::AXES.map(|axis| axis * *radius))
            }
            Geometry::Stretched { a, b, round } => {
                let columns = std::array::from_fn(|i| round.axes[i] * round.half[i]);
                stretched(*a, *b, columns)
            }
            Geometry::Sphere { center, .. } => Geometry::Sphere {
                center: to(*center),
                radius: 0.0,
            },
            Geometry::Capsule { a, b, .. } => Geometry::Capsule {
                a: to(*a),
                b: to(*b),
                radius: 0.0,
            },
            Geometry::Box { center, axes, half } => {
                let corners = box_corners(*center, axes, half);
                let corners = corners.into_iter().map(to).collect();
                Geometry::Polyhedron(CUBE.with(|cube| cube.placed(corners)))
            }
            Geometry::Polyhedron(poly) => {
                Geometry::Polyhedron(poly.placed(poly.points.iter().map(|&p| to(p)).collect()))
            }
            Geometry::Cylinder { .. } => unreachable!("no check stretches a cylinder's pair"),
        }
    }

    /// The corners of its core: a ball's center, a capsule's ends, or its own.
    pub fn corners(&self) -> Vec<DVec3> {
        match self {
            Geometry::Sphere { center, .. } => vec![*center],
            Geometry::Box { center, axes, half } => box_corners(*center, axes, half),
            Geometry::Capsule { a, b, .. }
            | Geometry::Stretched { a, b, .. }
            | Geometry::Cylinder { a, b, .. } => vec![*a, *b],
            Geometry::Polyhedron(poly) => poly.points.clone(),
        }
    }

    /// The edges of its core, by their ends.
    pub fn edges(&self) -> Vec<(DVec3, DVec3)> {
        let ends = |pairs: &[(usize, usize)]| {
            let corners = self.corners();
            pairs
                .iter()
                .map(|&(i, j)| (corners[i], corners[j]))
                .collect()
        };
        match self {
            Geometry::Sphere { .. } => Vec::new(),
            // Two corners that differ by one bit are an edge apart: see `box_corners`.
            Geometry::Box { .. } => ends(
                &(0..8)
                    .flat_map(|i: usize| [1, 2, 4].map(|bit| (i, i | bit)))
                    .filter(|(i, j)| i != j)
                    .collect::<Vec<_>>(),
            ),
            Geometry::Capsule { .. } | Geometry::Stretched { .. } | Geometry::Cylinder { .. } => {
                ends(&[(0, 1)])
            }
            Geometry::Polyhedron(poly) => {
                ends(&poly.edges.iter().map(|edge| edge.ends).collect::<Vec<_>>())
            }
        }
    }

    /// The normals of its faces, out of it: none for a rounded shape.
    pub fn normals(&self) -> Vec<DVec3> {
        match self {
            Geometry::Box { axes, .. } => axes.iter().flat_map(|&n| [n, -n]).collect(),
            Geometry::Polyhedron(poly) => poly.planes.iter().map(|&(n, _)| n).collect(),
            Geometry::Cylinder { a, b, .. } => {
                let axis = (*b - *a).normalize();
                vec![axis, -axis]
            }
            _ => Vec::new(),
        }
    }

    /// Where the line through `p` along the unit vector `n` goes into a box or a polyhedron and where it
    /// comes out, from `p`, or `None` if it misses it by more than `slack`. A plane that the line goes
    /// along is as much as `slack` further out.
    pub fn through(&self, p: DVec3, n: DVec3, slack: f64) -> Option<(f64, f64)> {
        let planes: Vec<(DVec3, f64)> = match self {
            Geometry::Box { center, axes, half } => (0..3)
                .flat_map(|i| {
                    let at = axes[i].dot(*center);
                    [(axes[i], at + half[i]), (-axes[i], half[i] - at)]
                })
                .collect(),
            Geometry::Polyhedron(poly) => poly.planes.clone(),
            _ => unreachable!("a rounded shape has no faces"),
        };
        let (mut entry, mut exit) = (f64::NEG_INFINITY, f64::INFINITY);
        for (normal, d) in planes {
            let along = normal.dot(n);
            let room = d - normal.dot(p) + slack * (1.0 - along.abs());
            if along > 1e-12 {
                exit = exit.min(room / along);
            } else if along < -1e-12 {
                entry = entry.max(room / along);
            } else if room < 0.0 {
                return None;
            }
        }
        (entry <= exit).then_some((entry, exit))
    }

    /// How far apart the cores of two shapes that don't overlap are: from a corner of one to the other,
    /// or from an edge of one to one of the other.
    pub fn core_distance(&self, other: &Self) -> f64 {
        let to = |of: &Self, from: &Self| {
            (from.corners().into_iter())
                .map(|p| (p - of.nearest_on_core(p)).length())
                .fold(f64::INFINITY, f64::min)
        };
        let (edges, others) = (self.edges(), other.edges());
        (edges.iter())
            .flat_map(|&e| others.iter().map(move |&f| segment_distance(e, f)))
            .fold(to(self, other).min(to(other, self)), f64::min)
    }

    /// Its point furthest along the unit vector `n`, but for a stretched shape's: any of them where there are
    /// several.
    pub fn support(&self, n: DVec3) -> DVec3 {
        let Geometry::Cylinder { a, b, radius } = self else {
            let corners = self.corners().into_iter();
            let furthest = corners.max_by(|p, q| p.dot(n).total_cmp(&q.dot(n)));
            return furthest.expect("a core has a corner") + n * self.radius();
        };
        let axis = (*b - *a).normalize();
        let end = if n.dot(axis) > 0.0 { *b } else { *a };
        // Along the axis but for a rounding, any point of the flat side is.
        let out = n.reject_from_normalized(axis);
        if out.length() <= 1e-12 {
            return end;
        }
        end + out.normalize() * *radius
    }

    /// Whether it has neither an inside nor a radius.
    fn is_flat(&self) -> bool {
        match self {
            Geometry::Sphere { radius, .. } | Geometry::Capsule { radius, .. } => *radius == 0.0,
            Geometry::Box { half, .. } => half.contains(&0.0),
            Geometry::Polyhedron(poly) => poly.is_flat(),
            Geometry::Stretched { .. } | Geometry::Cylinder { .. } => false,
        }
    }

    /// A box or a polyhedron, as a polyhedron.
    fn as_polyhedron(&self) -> std::borrow::Cow<'_, Polyhedron> {
        use std::borrow::Cow;
        match self {
            Geometry::Polyhedron(poly) => Cow::Borrowed(poly),
            Geometry::Box { center, axes, half } => {
                let corners = box_corners(*center, axes, half);
                Cow::Owned(if self.is_flat() {
                    Polyhedron::new(corners)
                } else {
                    CUBE.with(|cube| cube.placed(corners))
                })
            }
            _ => unreachable!("a shape with no flat faces"),
        }
    }

    /// The same shape, translated by `offset`.
    pub fn shifted(&self, offset: DVec3) -> Self {
        let mut shape = self.clone();
        match &mut shape {
            Geometry::Sphere { center, .. } | Geometry::Box { center, .. } => *center += offset,
            Geometry::Capsule { a, b, .. }
            | Geometry::Stretched { a, b, .. }
            | Geometry::Cylinder { a, b, .. } => {
                *a += offset;
                *b += offset;
            }
            Geometry::Polyhedron(poly) => {
                for p in &mut poly.points {
                    *p += offset;
                }
                for (normal, d) in &mut poly.planes {
                    *d += normal.dot(offset);
                }
            }
        }
        shape
    }

    /// The point of its core nearest to `x`: a sphere's center, or a box's or a capsule's
    /// segment's nearest point. A stretched shape is all core.
    pub fn nearest_on_core(&self, x: DVec3) -> DVec3 {
        match self {
            Geometry::Sphere { center, .. } => *center,
            Geometry::Box { center, axes, half } => {
                let d = x - *center;
                (0..3).fold(*center, |q, i| {
                    q + axes[i] * d.dot(axes[i]).clamp(-half[i], half[i])
                })
            }
            Geometry::Capsule { a, b, .. } => nearest_on_segment(x, *a, *b),
            Geometry::Stretched { a, b, round } => {
                let p = *a + (*b - *a) * round.nearest_along((x - *a, x - *b));
                p + round.nearest(x - p)
            }
            Geometry::Polyhedron(poly) => poly.nearest(x),
            Geometry::Cylinder { a, b, radius } => nearest_in_cylinder(x, *a, *b, *radius),
        }
    }

    /// Its point nearest to `x`, outside it: out from its core's by its radius.
    pub fn nearest(&self, x: DVec3) -> DVec3 {
        let core = self.nearest_on_core(x);
        core + (x - core).normalize_or_zero() * self.radius()
    }
}

/// How far `p` is inside `shape`: negative outside it. A stretched shape's is 0 anywhere inside it.
pub fn depth_of(p: DVec3, shape: &Geometry) -> f64 {
    match shape {
        Geometry::Sphere { center, radius } => radius - (p - *center).length(),
        Geometry::Box { center, axes, half } => -box_distance(p, *center, axes, half),
        Geometry::Capsule { a, b, radius } => radius - (p - nearest_on_segment(p, *a, *b)).length(),
        Geometry::Stretched { .. } => -(p - shape.nearest_on_core(p)).length(),
        Geometry::Polyhedron(poly) => poly.depth_of(p),
        Geometry::Cylinder { a, b, radius } => {
            let outside = (p - nearest_in_cylinder(p, *a, *b, *radius)).length();
            if outside > 0.0 {
                return -outside;
            }
            let axis = (*b - *a).normalize();
            let from_side = radius - (p - *a).reject_from(axis).length();
            from_side
                .min((p - *a).dot(axis))
                .min((*b - p).dot(axis))
                .max(0.0)
        }
    }
}

/// How much of the unit vector `n` is across the unit vector `axis`: the sine of their angle.
fn across(n: DVec3, axis: DVec3) -> f64 {
    n.reject_from_normalized(axis).length()
}

/// The point nearest to `x` of the cylinder of `radius` from the middle of one flat side, `a`, to that
/// of the other, `b`: `x` itself if it is inside.
fn nearest_in_cylinder(x: DVec3, a: DVec3, b: DVec3, radius: f64) -> DVec3 {
    let e = b - a;
    let length = e.length();
    let axis = e / length;
    let d = x - a;
    let along = d.dot(axis);
    let out = d - axis * along;
    let far = out.length();
    if (0.0..=length).contains(&along) && far <= radius {
        return x;
    }
    let out = if far > radius {
        out * (radius / far)
    } else {
        out
    };
    a + axis * along.clamp(0.0, length) + out
}

/// The point of the segment from `a` to `b` nearest to `p`.
fn nearest_on_segment(p: DVec3, a: DVec3, b: DVec3) -> DVec3 {
    let e = b - a;
    let squared = e.length_squared();
    if squared == 0.0 {
        return a;
    }
    a + e * ((p - a).dot(e) / squared).clamp(0.0, 1.0)
}

/// The distance between the segments from `p` to `q` and from `r` to `s`: between an end of one
/// and the other, or between the lines where both are nearest within both.
fn segment_distance((p, q): (DVec3, DVec3), (r, s): (DVec3, DVec3)) -> f64 {
    let ends = [
        (p - nearest_on_segment(p, r, s)).length(),
        (q - nearest_on_segment(q, r, s)).length(),
        (r - nearest_on_segment(r, p, q)).length(),
        (s - nearest_on_segment(s, p, q)).length(),
    ];
    let mut distance = ends.into_iter().fold(f64::INFINITY, f64::min);
    let (e, f, w) = (q - p, s - r, p - r);
    let (a, b, c) = (e.dot(e), e.dot(f), f.dot(f));
    let (d, g) = (e.dot(w), f.dot(w));
    let denominator = a * c - b * b;
    if denominator > 1e-12 * a * c {
        let (t, u) = ((b * g - c * d) / denominator, (a * g - b * d) / denominator);
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            distance = distance.min((w + e * t - f * u).length());
        }
    }
    distance
}

/// Where touching shapes touch, if that is a single point, as it is when either is a point or a
/// ball, stretched or not: a single point with a radius, or in the frame where it is round.
pub fn contact(a: &Geometry, b: &Geometry) -> Option<DVec3> {
    match (a, b) {
        // From `b`'s center out towards `a`'s core by its radius.
        (_, Geometry::Sphere { center, radius }) => {
            let towards = a.nearest_on_core(*center) - *center;
            Some(*center + towards.normalize_or_zero() * *radius)
        }
        (Geometry::Sphere { center, .. }, _) => Some(b.nearest(*center)),
        (ball @ Geometry::Stretched { a, b, round }, other)
        | (other, ball @ Geometry::Stretched { a, b, round })
            if a == b =>
        {
            let (ball, other) = (ball.rounded(round), other.in_frame_of(round));
            contact(&ball, &other).map(|p| round.stretch(p))
        }
        _ => None,
    }
}

/// Signed distance from `p` to a box; negative inside.
fn box_distance(p: DVec3, center: DVec3, axes: &[DVec3; 3], half: &[f64; 3]) -> f64 {
    let d: [f64; 3] = std::array::from_fn(|i| (p - center).dot(axes[i]).abs() - half[i]);
    let outside = DVec3::from(d).max(DVec3::ZERO).length();
    let inside = d[0].max(d[1]).max(d[2]).min(0.0);
    outside + inside
}

/// How far the segment from `p` to `q` is from a box: 0 if it is in it.
///
/// The square of the distance from a point of the segment to the box is convex along it, and a
/// quadratic between the places where the point crosses a plane of one of the box's faces: the
/// least of each quadratic, within its stretch, and the least of those.
fn segment_box_distance((p, q): (DVec3, DVec3), b: (DVec3, &[DVec3; 3], &[f64; 3])) -> f64 {
    let (center, axes, half) = b;
    // In the box's frame: from `m` along `e`, for `s` from 0 to 1.
    let m: [f64; 3] = std::array::from_fn(|i| (p - center).dot(axes[i]));
    let e: [f64; 3] = std::array::from_fn(|i| (q - p).dot(axes[i]));
    let mut cuts = vec![0.0, 1.0];
    for i in 0..3 {
        if e[i] != 0.0 {
            for side in [-half[i], half[i]] {
                let s = (side - m[i]) / e[i];
                if 0.0 < s && s < 1.0 {
                    cuts.push(s);
                }
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    let at = |s: f64| box_distance(p + (q - p) * s, center, axes, half).max(0.0);
    let mut least = at(0.0).min(at(1.0));
    for pair in cuts.windows(2) {
        let (lo, hi) = (pair[0], pair[1]);
        let mid = 0.5 * (lo + hi);
        // Along each axis where the middle is beyond a face, the square of how far: `(c + e s)²`.
        let (mut a, mut b) = (0.0, 0.0);
        for i in 0..3 {
            let x = m[i] + e[i] * mid;
            if x.abs() > half[i] {
                let c = m[i] - half[i].copysign(x);
                a += e[i] * e[i];
                b += c * e[i];
            }
        }
        if a > 0.0 {
            least = least.min(at((-b / a).clamp(lo, hi)));
        }
    }
    least
}

impl Truth {
    /// The two shapes, and their separating axes, found once, if one is a box or a polyhedron and
    /// the other is too, or a capsule: worked out again for each depth, two boxes' casts took 8
    /// times as long.
    pub fn new(a: &Geometry, b: &Geometry) -> Self {
        let flat =
            |shape: &Geometry| matches!(shape, Geometry::Box { .. } | Geometry::Polyhedron(_));
        let axes = match (Hull::of(a), Hull::of(b)) {
            (Some(ha), Some(hb)) if flat(a) || flat(b) => separating_axes(&ha, &hb),
            _ => Vec::new(),
        };
        Self {
            a: a.clone(),
            b: b.clone(),
            axes,
            stretched: Stretched::new(a, b),
            cylinders: Cylinders::new(a, b),
        }
    }

    /// The two shapes, the one that moves first.
    pub fn shapes(&self) -> (&Geometry, &Geometry) {
        (&self.a, &self.b)
    }

    /// The truth about moving the second shape.
    pub fn reversed(&self) -> Self {
        Self {
            a: self.b.clone(),
            b: self.a.clone(),
            axes: (self.axes.iter())
                .map(|axis| Axis {
                    l: axis.l,
                    a: axis.b,
                    b: axis.a,
                })
                .collect(),
            stretched: Stretched::new(&self.b, &self.a),
            cylinders: Cylinders::new(&self.b, &self.a),
        }
    }

    /// Signed depth after translating the first shape by `offset`.
    pub fn depth(&self, offset: DVec3) -> f64 {
        use Geometry::{Box, Capsule, Polyhedron, Sphere};
        if let Some(stretched) = &self.stretched {
            let depth = self.framed_depth(offset, stretched);
            return if depth > 0.0 {
                self.least_reach(offset, &stretched.ways, true).0
            } else {
                depth * stretched.least
            };
        }
        if let Some(cylinders) = &self.cylinders {
            return self.cores_apart(offset, cylinders).map_or_else(
                || self.least_reach(offset, &cylinders.ways, cylinders.both).0,
                |(distance, _)| self.a.radius() + self.b.radius() - distance,
            );
        }
        match (&self.a, &self.b) {
            (Sphere { center, radius }, Polyhedron(poly)) => {
                radius + poly.depth_of(*center + offset)
            }
            (Polyhedron(poly), Sphere { center, radius }) => {
                radius + poly.depth_of(*center - offset)
            }
            (Capsule { a, b, radius }, flat @ (Box { .. } | Polyhedron(_))) => {
                self.capsule_depth(offset, *radius, flat, (*a + offset, *b + offset))
            }
            (flat @ (Box { .. } | Polyhedron(_)), Capsule { a, b, radius }) => {
                self.capsule_depth(offset, *radius, flat, (*a - offset, *b - offset))
            }
            (Box { .. } | Polyhedron(_), Box { .. } | Polyhedron(_)) => overlap(&self.axes, offset),
            (
                Sphere {
                    center: c1,
                    radius: r1,
                },
                Sphere {
                    center: c2,
                    radius: r2,
                },
            ) => r1 + r2 - (*c1 + offset - *c2).length(),
            (
                Sphere { center, radius },
                Box {
                    center: cb,
                    axes,
                    half,
                },
            ) => radius - box_distance(*center + offset, *cb, axes, half),
            (
                Box {
                    center: cb,
                    axes,
                    half,
                },
                Sphere { center, radius },
            ) => radius - box_distance(*center - offset, *cb, axes, half),
            (Sphere { center, radius }, Capsule { .. }) => {
                depth_of(*center + offset, &self.b) + radius
            }
            (Capsule { .. }, Sphere { center, radius }) => {
                depth_of(*center - offset, &self.a) + radius
            }
            (
                Capsule {
                    a: p,
                    b: q,
                    radius: r,
                },
                Capsule {
                    a: u,
                    b: v,
                    radius: s,
                },
            ) => r + s - segment_distance((*p + offset, *q + offset), (*u, *v)),
            (Geometry::Stretched { .. }, _) | (_, Geometry::Stretched { .. }) => {
                unreachable!("two shapes, one stretched, by its frame")
            }
            (Geometry::Cylinder { .. }, _) | (_, Geometry::Cylinder { .. }) => {
                unreachable!("two shapes, one a cylinder, by how far apart they are")
            }
        }
    }

    /// [`depth`](Self::depth), or a bound of it that is on the same side of `limit`, which takes no
    /// search: a way out is as long in the frame where one of the two is round as out of it, but for
    /// how far that one is stretched, at least and at most.
    pub fn depth_or_bound(&self, offset: DVec3, limit: f64) -> f64 {
        if let Some(stretched) = &self.stretched {
            let depth = self.framed_depth(offset, stretched);
            if depth * stretched.least > limit.max(0.0) {
                return depth * stretched.least;
            }
            // From the round one's radius on, by a rounding or more, the frame has it less deep than
            // it is.
            let round = 0.0..0.99 * stretched.radius;
            if round.contains(&depth) && depth * stretched.most <= limit {
                return depth * stretched.most;
            }
        }
        self.depth(offset)
    }

    /// Signed depth after translating the first shape by `offset`, in the frame where one of the two
    /// is round, `stretched`'s: above zero where they overlap, as out of the frame, and concave in
    /// `offset`.
    fn framed_depth(&self, offset: DVec3, stretched: &Stretched) -> f64 {
        use Geometry::{Capsule, Sphere, Stretched};
        if let Some((round, truth)) = &stretched.frame {
            let offset = round.unstretch(offset);
            return match &truth.stretched {
                Some(stretched) => truth.framed_depth(offset, stretched),
                None => truth.depth(offset),
            };
        }
        let segment = |shape: &Geometry| match shape {
            Sphere { center, .. } => (*center, *center),
            Capsule { a, b, .. } => (*a, *b),
            _ => unreachable!("neither shape is round in the frame"),
        };
        match (&self.a, &self.b) {
            (Stretched { a, b, round }, core) => {
                let swept = (*a + offset, *b + offset);
                core.radius() - round.swept_distance(swept, segment(core))
            }
            (core, Stretched { a, b, round }) => {
                let swept = (*a - offset, *b - offset);
                core.radius() - round.swept_distance(swept, segment(core))
            }
            _ => unreachable!("neither shape is stretched"),
        }
    }

    /// How deep the shapes are in each other once the first is translated by `offset`: the least that
    /// the set of the moves that put the first onto the second reaches along any way.
    ///
    /// How far it reaches along a way is exact, by [`gap`](Self::gap), so a search can only take the
    /// shapes for deeper than they are, never for less deep. The least is along the normal of a face of
    /// the two cores' set, square on to an edge of it, or at a corner of it, where the reach is as
    /// smooth as an ellipsoid's: so it tries each normal, goes round the circle square on to each
    /// edge, and goes down from 26 ways.
    ///
    /// The way is the second it gives. A corner is tried only with `corners`, as one can be only where
    /// each shape is round there.
    fn least_reach(&self, offset: DVec3, ways: &Ways, corners: bool) -> (f64, DVec3) {
        let reach = |n: DVec3| -self.gap(n, offset);
        let least =
            |(r, n): (f64, DVec3), (s, m): (f64, DVec3)| if s < r { (s, m) } else { (r, n) };
        let normals = (ways.normals.iter())
            .flat_map(|&n| [n, -n])
            .map(|n| (reach(n), n));
        let circles = ways.edges.iter().map(|edge| {
            let (u, w) = edge.any_orthonormal_pair();
            let way = |cos, sin| u * cos + w * sin;
            let (r, (cos, sin)) = least_on_circle(|cos, sin| reach(way(cos, sin)));
            (r, way(cos, sin))
        });
        let found = normals
            .chain(circles)
            .fold((f64::INFINITY, DVec3::X), least);
        if !corners {
            return found;
        }
        let mut ends = Vec::new();
        for i in (0..27).filter(|&i| i != 13) {
            let way = [i % 3, i / 3 % 3, i / 9].map(|k| f64::from(k) - 1.0);
            ends.push(down(&reach, DVec3::from(way).normalize(), 0.4, 0.05));
        }
        ends.sort_by(|(_, r), (_, s)| r.total_cmp(s));
        // One of those that came to the same place.
        let mut apart: Vec<DVec3> = Vec::new();
        for (n, _) in ends {
            if apart.iter().all(|m| m.dot(n) < 0.98) {
                apart.push(n);
            }
        }
        let corners = apart.into_iter().map(|n| {
            let (n, r) = down(&reach, n, 0.05, 1e-5);
            (r, n)
        });
        corners.fold(found, least)
    }

    /// How far apart the shapes' cores are once the first is translated by `offset`, and the unit vector
    /// from the second's towards it: `None` if they overlap. The shapes are as deep as the radius that
    /// rounds one is more than that.
    ///
    /// A cylinder's distance from a point is a formula, and convex, so its distance from a segment is
    /// where that is least along it. From a flat shape, it is as far as from an edge of it, or as its
    /// own point furthest towards a face, if that is over the face: where more than one is, as where its
    /// side lies along the face, they are all over it, or go over an edge.
    ///
    /// Two cylinders are as far apart as the plane that keeps them the furthest apart does: the
    /// [`least_reach`](Self::least_reach), below 0.
    fn cores_apart(&self, offset: DVec3, cylinders: &Cylinders) -> Option<(f64, DVec3)> {
        if cylinders.both {
            let (reach, n) = self.least_reach(offset, &cylinders.ways, true);
            return (reach < 0.0).then_some((-reach, n));
        }
        let (cylinder, other, sign) = match (&self.a, &self.b) {
            (cylinder @ Geometry::Cylinder { .. }, other) => (cylinder, other, 1.0),
            (other, cylinder) => (cylinder, other, -1.0),
        };
        // Where the other one is moved to, for the cylinder to stay where it is.
        let by = -offset * sign;
        let from = |p: DVec3| p - cylinder.nearest_on_core(p);
        // From the nearest point of the cylinder to that of the other one.
        let mut way = DVec3::INFINITY;
        let mut take = |found: DVec3| {
            if found.length() < way.length() {
                way = found;
            }
        };
        match other {
            Geometry::Sphere { center, .. } => take(from(*center + by)),
            _ => {
                let nearest = |(p, q): (DVec3, DVec3)| {
                    let (p, q) = (p + by, q + by);
                    from(p + (q - p) * least_along(|s| from(p + (q - p) * s).dot(q - p)))
                };
                other.edges().into_iter().map(nearest).for_each(&mut take);
            }
        }
        if let Geometry::Box { .. } | Geometry::Polyhedron(_) = other {
            let poly = other.as_polyhedron();
            if poly.beyond(cylinder.center() - by) <= 0.0 && !poly.is_flat() {
                return None;
            }
            for (face, &(n, d)) in poly.faces.iter().zip(&poly.planes) {
                let furthest = |n: DVec3| cylinder.support(n) - by;
                let (low, high) = (furthest(-n), furthest(n));
                let (below, above) = (n.dot(low) - d, n.dot(high) - d);
                if above < 0.0 {
                    continue;
                }
                // The nearest to the face's plane, or if that cuts the cylinder, any point of the cut:
                // it is all in the face, or all out of it, or goes over an edge.
                let p = if below > 0.0 {
                    low
                } else {
                    low + (high - low) * (-below / (above - below))
                };
                let on_face = poly.nearest_on_face(p, face, (n, d));
                if (p - n * below.max(0.0) - on_face).length() <= poly.eps {
                    take(n * -below.max(0.0));
                }
            }
        }
        // An end on the cylinder's surface is a rounding off it, though the rest may go through.
        let distance = way.length();
        let rounding = 1e-11 * (cylinder.reach() + other.reach());
        (distance > rounding).then(|| (distance, way.normalize() * -sign))
    }

    /// How deep a capsule of `radius` is in a box or a polyhedron, `flat`, once the first shape is
    /// translated by `offset`, which puts the capsule's segment at `segment`: the segment's depth
    /// by the separating axes, and `radius` more, or if the segment is apart from it, `radius` less
    /// its distance. A segment, of radius 0, takes the separating axes' bound apart, too, as two
    /// boxes do.
    fn capsule_depth(
        &self,
        offset: DVec3,
        radius: f64,
        flat: &Geometry,
        segment: (DVec3, DVec3),
    ) -> f64 {
        let depth = overlap(&self.axes, offset);
        if depth >= 0.0 || radius == 0.0 {
            return depth + radius;
        }
        radius
            - match flat {
                Geometry::Box { center, axes, half } => {
                    segment_box_distance(segment, (*center, axes, half))
                }
                Geometry::Polyhedron(poly) => poly.segment_distance(segment),
                _ => unreachable!("a capsule's depth in a flat shape"),
            }
    }

    /// How deep the shapes get in each other as the first goes from `offset` to `offset + path`: the
    /// depth is concave along it, so a golden-section search finds the deepest point.
    pub fn deepest_along(&self, offset: DVec3, path: DVec3) -> f64 {
        let depth = |t: f64| self.depth(offset + path * t);
        let ratio = 0.5 * (5f64.sqrt() - 1.0);
        let (mut lo, mut hi) = (0.0, 1.0);
        let mut deepest = depth(lo).max(depth(hi));
        let mut inner = [hi - ratio * (hi - lo), lo + ratio * (hi - lo)];
        let mut depths = inner.map(depth);
        for _ in 0..40 {
            deepest = deepest.max(depths[0]).max(depths[1]);
            if depths[0] < depths[1] {
                lo = inner[0];
                inner = [inner[1], lo + ratio * (hi - lo)];
                depths = [depths[1], depth(inner[1])];
            } else {
                hi = inner[1];
                inner = [hi - ratio * (hi - lo), inner[0]];
                depths = [depth(inner[0]), depths[0]];
            }
        }
        deepest
    }

    /// How far apart the plane across the unit vector `n` keeps the shapes, once the first is
    /// translated by `offset`: negative if it can't, by as much as the plane cuts into them.
    /// The first shape is on the side `n` points to.
    pub fn gap(&self, n: DVec3, offset: DVec3) -> f64 {
        let least_a = (self.a.center() + offset).dot(n) - self.a.reach_along(-n);
        let most_b = self.b.center().dot(n) + self.b.reach_along(n);
        least_a - most_b
    }

    /// The shortest way out near the unit vector `n`, to within 1e-4 rad: the way along which the
    /// moves that put the first shape onto the second reach least, down from `n`, by steps across
    /// it that halve once none goes down.
    pub fn shortest_near(&self, n: DVec3) -> DVec3 {
        down(&|n| -self.gap(n, DVec3::ZERO), n, 0.05, 1e-4).0
    }

    /// Moves the first shape with velocity `vel` over all of time.
    ///
    /// The depth is concave in time, so a golden-section search finds the deepest point and two
    /// bisections find where the depth crosses zero on either side of it, each to within 1e-12 of
    /// `horizon`, where the casts' slack is about 1e-4 of it: 147 depths at most. A ternary search
    /// and bisections to within 1e-18, finer than an `f64` time, took 328, and most of 3D's suite's
    /// time (seventh review).
    pub fn sweep(&self, vel: DVec3) -> Sweep {
        if let Some(cylinders) = &self.cylinders {
            return self.cylinders_sweep(vel, cylinders);
        }
        if let Some((corners, normal)) = self.flat_set() {
            return flat_sweep(&corners, normal, vel);
        }
        if let Some(stretched) = &self.stretched {
            let sweep = self.sweep_by(|offset| self.framed_depth(offset, stretched), vel);
            return Sweep {
                max_depth: sweep.max_depth * stretched.least,
                ..sweep
            };
        }
        self.sweep_by(|offset| self.depth(offset), vel)
    }

    /// The set of the moves that put the first shape onto the second, by points whose hull it is, and the
    /// unit vector across it, where it is flat: two segments', or a pane's and a point's, or those of two
    /// panes that are parallel, within a rounding of how they are turned. `None` if it isn't, or is a line.
    fn flat_set(&self) -> Option<(Vec<DVec3>, DVec3)> {
        if !self.a.is_flat() || !self.b.is_flat() {
            return None;
        }
        let (a, b) = (self.a.corners(), self.b.corners());
        let moves = a.iter().flat_map(|p| b.iter().map(move |q| *p - *q));
        let moves: Vec<DVec3> = moves.collect();
        let ways = moves.iter().map(|p| *p - moves[0]);
        let cross = (ways.clone())
            .flat_map(|e| ways.clone().map(move |f| e.cross(f)))
            .max_by(|c, d| c.length_squared().total_cmp(&d.length_squared()))?;
        let normal = cross.try_normalize()?;
        let thin = 1e-6 * (self.a.reach() + self.b.reach());
        (ways.clone().all(|p| p.dot(normal).abs() <= thin)).then_some((moves, normal))
    }

    /// [`sweep`](Self::sweep) where either shape is a cylinder, whose depth takes a search: from well
    /// apart on either side, on by how long the shapes take to where a plane between them has them meet,
    /// until it keeps them no more than 1e-12 of how far they reach apart. By no plane is that later than
    /// they do, and it is Newton's method, on a convex distance. `max_depth` is how deep they are half-way
    /// through, no more than they get.
    fn cylinders_sweep(&self, vel: DVec3, cylinders: &Cylinders) -> Sweep {
        let extent = (self.a.center() - self.b.center()).length() + self.a.reach() + self.b.reach();
        let horizon = 4.0 * extent / vel.length();
        let radius = self.a.radius() + self.b.radius();
        let apart = |t: f64| {
            let (distance, n) = self.cores_apart(vel * t, cylinders)?;
            (distance > radius).then_some((distance - radius, n))
        };
        // When they meet, coming from `start` at `vel`, or where they stop coming nearer.
        let meet = |start: f64, sign: f64| {
            let mut t = start;
            for _ in 0..200 {
                let Some((_, n)) = apart(t) else {
                    break;
                };
                // By the plane's own gap: within 1e-9 of where they touch, the way between the two nearest
                // points found can be any.
                let gap = self.gap(n, vel * t);
                if gap <= 1e-12 * extent {
                    break;
                }
                let closing = -sign * n.dot(vel);
                if closing <= 0.0 {
                    return Err(t);
                }
                t += sign * gap / closing;
            }
            Ok(t)
        };
        match (meet(-horizon, 1.0), meet(horizon, -1.0)) {
            (Ok(entry), Ok(exit)) if entry <= exit => Sweep {
                max_depth: self.depth(vel * (0.5 * (entry + exit))).max(0.0),
                overlap: Some((entry, exit)),
            },
            _ => {
                let (mut lo, mut hi) = (-horizon, horizon);
                for _ in 0..45 {
                    let mid = 0.5 * (lo + hi);
                    match apart(mid) {
                        Some((_, n)) if n.dot(vel) < 0.0 => lo = mid,
                        _ => hi = mid,
                    }
                }
                Sweep {
                    max_depth: apart(lo).map_or(0.0, |(d, _)| -d),
                    overlap: None,
                }
            }
        }
    }

    /// [`sweep`](Self::sweep), by the depth once the first shape is translated by an offset.
    fn sweep_by(&self, depth: impl Fn(DVec3) -> f64, vel: DVec3) -> Sweep {
        let depth_at = |t: f64| depth(vel * t);
        let extent = (self.a.center() - self.b.center()).length() + self.a.reach() + self.b.reach();
        let horizon = 4.0 * extent.max(1e-30) / vel.length();
        // Each step keeps the part of the bracket that holds the deepest point, by the depths at
        // two points within it, one of which it had already.
        let ratio = 0.5 * (5f64.sqrt() - 1.0);
        let (mut lo, mut hi) = (-horizon, horizon);
        let mut inner = [hi - ratio * (hi - lo), lo + ratio * (hi - lo)];
        let mut depths = inner.map(depth_at);
        for _ in 0..60 {
            if depths[0] < depths[1] {
                lo = inner[0];
                inner = [inner[1], lo + ratio * (hi - lo)];
                depths = [depths[1], depth_at(inner[1])];
            } else {
                hi = inner[1];
                inner = [hi - ratio * (hi - lo), inner[0]];
                depths = [depth_at(inner[0]), depths[0]];
            }
        }
        let deepest = 0.5 * (lo + hi);
        let max_depth = depth_at(deepest);
        if max_depth < 0.0 {
            return Sweep {
                max_depth,
                overlap: None,
            };
        }
        let crossing = |mut outside: f64, mut inside: f64| {
            for _ in 0..42 {
                let mid = 0.5 * (outside + inside);
                if depth_at(mid) >= 0.0 {
                    inside = mid;
                } else {
                    outside = mid;
                }
            }
            0.5 * (outside + inside)
        };
        Sweep {
            max_depth,
            overlap: Some((crossing(-horizon, deepest), crossing(horizon, deepest))),
        }
    }
}

impl Stretched {
    /// `None` if neither shape is stretched.
    fn new(a: &Geometry, b: &Geometry) -> Option<Self> {
        let round = a.ellipsoid().or(b.ellipsoid())?;
        // A shape that is rounded and not stretched is round as they are.
        let frame = (a.radius() + b.radius() == 0.0).then(|| {
            let (a, b) = if a.ellipsoid().is_some() {
                (a.rounded(&round), b.in_frame_of(&round))
            } else {
                (a.in_frame_of(&round), b.rounded(&round))
            };
            (round, Box::new(Truth::new(&a, &b)))
        });
        let [ha, hb] = [a, b].map(|shape| {
            Hull::of(shape).map_or((Vec::new(), Vec::new()), |hull| (hull.faces, hull.edges))
        });
        Some(Self {
            least: if frame.is_some() { round.least() } else { 1.0 },
            most: if frame.is_some() { round.most() } else { 1.0 },
            radius: if frame.is_some() {
                1.0
            } else {
                a.radius() + b.radius()
            },
            frame,
            ways: Ways::new([ha.0, hb.0].concat(), [&ha.1, &hb.1]),
        })
    }
}

impl Cylinders {
    /// `None` if neither shape is a cylinder.
    fn new(a: &Geometry, b: &Geometry) -> Option<Self> {
        let is = |shape: &Geometry| matches!(shape, Geometry::Cylinder { .. });
        if !is(a) && !is(b) {
            return None;
        }
        // A cylinder's one face, either way round, is across its axis, and its side is straight along it.
        let [ha, hb] = [a, b].map(|shape| match shape {
            Geometry::Cylinder { a, b, .. } => {
                let axis = (*b - *a).normalize();
                (vec![axis], vec![axis])
            }
            _ => Hull::of(shape).map_or((Vec::new(), Vec::new()), |hull| (hull.faces, hull.edges)),
        });
        Some(Self {
            ways: Ways::new([ha.0, hb.0].concat(), [&ha.1, &hb.1]),
            both: is(a) && is(b),
        })
    }
}

/// Where along the way from 0 to 1 a convex function is least, by the sign of how it `grows`.
fn least_along(grows: impl Fn(f64) -> f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    let (mut falls, mut rises) = (grows(lo), grows(hi));
    if falls >= 0.0 {
        return lo;
    }
    if rises <= 0.0 {
        return hi;
    }
    // By a secant, with the end that it keeps twice counted for half as much, and every fourth step
    // halved, so that it takes no more than four times the steps of halving alone, mostly a fifth.
    let mut kept_lo = None;
    for step in 1..180 {
        let width: f64 = hi - lo;
        if width <= 1e-14 {
            break;
        }
        let mid = if step % 4 == 0 {
            lo + 0.5 * width
        } else {
            (lo + width * (falls / (falls - rises))).clamp(lo + 5e-15, hi - 5e-15)
        };
        let slope = grows(mid);
        if slope == 0.0 {
            return mid;
        }
        if slope < 0.0 {
            (lo, falls) = (mid, slope);
            if kept_lo == Some(false) {
                rises *= 0.5;
            }
            kept_lo = Some(false);
        } else {
            (hi, rises) = (mid, slope);
            if kept_lo == Some(true) {
                falls *= 0.5;
            }
            kept_lo = Some(true);
        }
    }
    0.5 * (lo + hi)
}

/// Goes down from the unit vector `n` to a way along which `reach` is least near it, by steps across
/// it, from `first` radians, that halve once none goes down, until they are no more than `last`: the
/// way, and `reach` there.
fn down(reach: &impl Fn(DVec3) -> f64, n: DVec3, first: f64, last: f64) -> (DVec3, f64) {
    let (mut shortest, mut least) = (n, reach(n));
    let mut step = first;
    while step > last {
        let (u, w) = shortest.any_orthonormal_pair();
        let ways = [u, -u, w, -w, u + w, u - w, w - u, -u - w];
        let mut moved = false;
        for way in ways {
            let next = (shortest + way * step).normalize();
            let r = reach(next);
            if r < least {
                (shortest, least, moved) = (next, r, true);
            }
        }
        if !moved {
            step *= 0.5;
        }
    }
    (shortest, least)
}

/// The least of `reach` round a circle, by an angle's cosine and sine: near each of 48 angles that is
/// less than those beside it, by a golden-section search.
fn least_on_circle(reach: impl Fn(f64, f64) -> f64) -> (f64, (f64, f64)) {
    const ANGLES: usize = 48;
    let step = std::f64::consts::TAU / ANGLES as f64;
    let at = |angle: f64| {
        let (sin, cos) = angle.sin_cos();
        reach(cos, sin)
    };
    let around: [f64; ANGLES] = std::array::from_fn(|i| at(i as f64 * step));
    let ratio = 0.5 * (5f64.sqrt() - 1.0);
    let mut least = (f64::INFINITY, 0.0);
    for i in 0..ANGLES {
        let (before, after) = (around[(i + ANGLES - 1) % ANGLES], around[(i + 1) % ANGLES]);
        if around[i] > before || around[i] > after {
            continue;
        }
        let (mut lo, mut hi) = ((i as f64 - 1.0) * step, (i as f64 + 1.0) * step);
        let [mut p, mut q] = [hi - ratio * (hi - lo), lo + ratio * (hi - lo)];
        let [mut at_p, mut at_q] = [at(p), at(q)];
        for _ in 0..30 {
            if at_p < at_q {
                (hi, q, at_q) = (q, p, at_p);
                p = hi - ratio * (hi - lo);
                at_p = at(p);
            } else {
                (lo, p, at_p) = (p, q, at_q);
                q = lo + ratio * (hi - lo);
                at_q = at(q);
            }
        }
        let angle = 0.5 * (lo + hi);
        let r = at(angle);
        if r < least.0 {
            least = (r, angle);
        }
    }
    let (sin, cos) = least.1.sin_cos();
    (least.0, (cos, sin))
}

/// [`Truth::sweep`] where the set of the moves that put the first shape onto the second, the hull of
/// `moves`, is flat, across `normal`: the first shape, moved by `offset`, overlaps the second where
/// `-offset` is in it, so moving at `vel`, it touches it only as `-vel * t` crosses it, at one moment,
/// and its depth is never above zero.
///
/// Instead, `max_depth` is how far the line of `-vel * t` is inside the set's edges, looking along it:
/// positive if it crosses the set within them, and minus how far it misses them otherwise. Within that,
/// the cast could graze an edge, or pass it by rounding.
fn flat_sweep(moves: &[DVec3], normal: DVec3, vel: DVec3) -> Sweep {
    let along = vel.normalize();
    let all: Vec<usize> = (0..moves.len()).collect();
    let hull = hull_in_plane(moves, &all, along);
    let (u, w) = along.any_orthonormal_pair();
    let seen = |c: usize| {
        let p = moves[hull[c % hull.len()]];
        DVec2::new(p.dot(u), p.dot(w))
    };
    let edges = (0..hull.len()).map(|c| (seen(c), seen(c + 1)));
    let size = moves
        .iter()
        .fold(0.0, |most: f64, p| most.max((*p - moves[0]).length()));
    // How far inside each edge the line is, where the set is seen as more than a line. Two moves a
    // rounding apart, as of a segment along a pane's edge, have an edge between them that runs any way.
    let area: f64 = edges.clone().map(|(p, q)| p.perp_dot(q)).sum();
    let inside = (edges.clone())
        .filter(|(p, q)| (*q - *p).length() > 1e-9 * size)
        .map(|(p, q)| p.perp_dot(q - p) * area.signum() / (q - p).length())
        .fold(f64::INFINITY, f64::min);
    if area.abs() > 1e-12 * size * size && inside > 0.0 {
        let time = -moves[0].dot(normal) / vel.dot(normal);
        return Sweep {
            max_depth: inside,
            overlap: Some((time, time)),
        };
    }
    let distance = |(p, q): (DVec2, DVec2)| {
        let e = q - p;
        let squared = e.length_squared();
        let t = if squared > 0.0 {
            (-p.dot(e) / squared).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (p + e * t).length()
    };
    Sweep {
        max_depth: -edges.map(distance).fold(f64::INFINITY, f64::min),
        overlap: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(center: DVec3, half: f64) -> Geometry {
        Geometry::Box {
            center,
            axes: [DVec3::X, DVec3::Y, DVec3::Z],
            half: [half; 3],
        }
    }

    #[test]
    fn depth_of_a_polyhedron() {
        // The corner of a cube, from the origin to the plane x + y + z = 1.
        let corner = Geometry::Polyhedron(Polyhedron::new(vec![
            DVec3::ZERO,
            DVec3::X,
            DVec3::Y,
            DVec3::Z,
        ]));
        let Geometry::Polyhedron(poly) = &corner else {
            unreachable!()
        };
        assert_eq!((poly.faces.len(), poly.edges.len()), (4, 6));
        // A sphere beyond the slanted face, and one inside it, nearest to the face at x = 0.
        let sphere = |center, radius| Geometry::Sphere { center, radius };
        let t = Truth::new(&sphere(DVec3::ONE, 1.0), &corner);
        assert!((t.depth(DVec3::ZERO) - (1.0 - 2.0 / 3f64.sqrt())).abs() < 1e-12);
        let t = Truth::new(&sphere(DVec3::new(0.1, 0.2, 0.3), 0.5), &corner);
        assert!((t.depth(DVec3::ZERO) - 0.6).abs() < 1e-12);
        // Beyond an edge, the one along x, it is as far as from the edge.
        let t = Truth::new(&sphere(DVec3::new(0.5, -1.0, -1.0), 2.0), &corner);
        assert!((t.depth(DVec3::ZERO) - (2.0 - 2f64.sqrt())).abs() < 1e-12);
        // A unit cube from x = 2, by the separating axes, and moved back to x = 0.75, where its
        // corner on the x axis is a quarter inside the slanted face along x, and less along its
        // normal.
        let t = Truth::new(&cube(DVec3::new(2.5, 0.5, 0.5), 0.5), &corner);
        assert!((t.depth(DVec3::ZERO) + 1.0).abs() < 1e-12);
        let depth = t.depth(DVec3::new(-1.25, 0.0, 0.0));
        assert!((depth - 0.25 / 3f64.sqrt()).abs() < 1e-12, "{depth}");
    }

    /// The square of half side 1 about `center`, across z, as a polyhedron and as a box.
    fn squares(center: DVec3) -> [Geometry; 2] {
        let corners = [
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (1.0, -1.0),
            (0.0, 1.0),
        ];
        let corners = corners.map(|(x, y)| center + DVec3::new(x, y, 0.0));
        [
            Geometry::Polyhedron(Polyhedron::new(corners.into())),
            Geometry::Box {
                center,
                axes: DVec3::AXES,
                half: [1.0, 1.0, 0.0],
            },
        ]
    }

    #[test]
    fn depth_at_a_flat_shape() {
        for flat in squares(DVec3::ZERO) {
            let square = flat.as_polyhedron();
            assert_eq!((square.faces.len(), square.edges.len()), (2, 4));
            let ball = |x, y, z| Geometry::Sphere {
                center: DVec3::new(x, y, z),
                radius: 0.5,
            };
            // Over either side, within it, and beyond an edge and a corner.
            for (ball, want) in [
                (ball(0.5, 0.5, 2.0), -1.5),
                (ball(0.5, 0.5, -0.25), 0.25),
                (ball(0.5, 0.5, 0.0), 0.5),
                (ball(4.0, 0.5, 4.0), 0.5 - 5.0),
                (ball(2.0, -2.0, 0.0), 0.5 - 2f64.sqrt()),
            ] {
                let depth = Truth::new(&ball, &flat).depth(DVec3::ZERO);
                assert!(
                    (depth - want).abs() < 1e-12,
                    "{depth}, not {want}, of {ball:?}"
                );
            }
            // A cube's side is half a unit into it, or as far along its plane, whichever is less.
            let cube = |x| cube(DVec3::new(x, 0.0, 0.5), 1.0);
            let depth = |x| Truth::new(&cube(x), &flat).depth(DVec3::ZERO);
            assert!((depth(0.0) - 0.5).abs() < 1e-12);
            assert!((depth(1.75) - 0.25).abs() < 1e-12);
            assert!((depth(3.0) + 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn two_flat_shapes_meet_at_one_moment() {
        let [square, pane] = squares(DVec3::ZERO);
        let rod = Geometry::Capsule {
            a: DVec3::NEG_X,
            b: DVec3::X,
            radius: 0.0,
        };
        let point = Geometry::Sphere {
            center: DVec3::ZERO,
            radius: 0.0,
        };
        // Down by 4 in 2, along x, past the middle of the square below by `x`: how far each is from there
        // within the edges of the moves that put it onto the square, or beyond them, is along x, seen along
        // the path, or along y.
        let crosses = |flat: &Geometry, x: f64, [along_x, along_y]: [f64; 2]| {
            let seen = 4.0 / 4f64.hypot(x);
            let want = f64::min((along_x - x) * seen, along_y);
            for below in squares(DVec3::new(0.0, 0.0, -4.0)) {
                let sweep = Truth::new(flat, &below).sweep(DVec3::new(0.5 * x, 0.0, -2.0));
                let meets = sweep.overlap.map_or(f64::NAN, |(entry, exit)| {
                    assert_eq!(entry, exit);
                    entry
                });
                assert_eq!(sweep.overlap.is_some(), want > 0.0, "{x} along, {flat:?}");
                assert!(
                    want < 0.0 || (meets - 2.0).abs() < 1e-12,
                    "{meets}, {flat:?}"
                );
                let off = (sweep.max_depth - want).abs();
                assert!(
                    off < 1e-12,
                    "{} deep, not {want}, {flat:?}",
                    sweep.max_depth
                );
            }
        };
        for x in [0.5, 3.0] {
            crosses(&square, x, [2.0, 2.0]);
            crosses(&pane, x, [2.0, 2.0]);
            crosses(&rod, x, [2.0, 1.0]);
            crosses(&point, x, [1.0, 1.0]);
        }
        // Along the square's plane, 4 above it.
        for below in squares(DVec3::new(0.0, 0.0, -4.0)) {
            let sweep = Truth::new(&pane, &below).sweep(DVec3::X);
            assert!(sweep.overlap.is_none() && (sweep.max_depth + 4.0).abs() < 1e-12);
        }
        // A pane a quarter turn round, whose edges go along a rod but for a rounding: the moves of its corners
        // onto the rod's ends are in pairs a rounding apart.
        let turn = DQuat::from_xyzw(0.5f64.sqrt(), 0.0, 0.0, 0.5f64.sqrt()).normalize();
        let pane = Geometry::Box {
            center: DVec3::new(3.0, 0.5, -3.0),
            axes: DVec3::AXES.map(|axis| turn * axis),
            half: [1.0, 2.0, 0.0],
        };
        let rod = Geometry::Capsule {
            a: DVec3::new(0.0, -2.0, -1.0),
            b: DVec3::new(0.0, -2.0, 3.0),
            radius: 0.0,
        };
        let sweep = Truth::new(&pane, &rod).sweep(DVec3::new(-6.0, -7.0, 6.0));
        let (entry, exit) = sweep.overlap.expect("the pane goes onto the rod");
        assert!(exit == entry && (entry - 2.5 / 7.0).abs() < 1e-6, "{entry}");
    }

    #[test]
    fn depth_of_known_pairs() {
        let ball = |center, radius| Geometry::Sphere { center, radius };
        let t = Truth::new(
            &ball(DVec3::ZERO, 1.0),
            &ball(DVec3::new(3.0, 0.0, 0.0), 1.0),
        );
        assert!((t.depth(DVec3::ZERO) + 1.0).abs() < 1e-12);
        let t = Truth::new(
            &cube(DVec3::ZERO, 1.0),
            &cube(DVec3::new(1.5, 0.25, 0.0), 1.0),
        );
        assert!((t.depth(DVec3::ZERO) - 0.5).abs() < 1e-12);
        let t = Truth::new(
            &ball(DVec3::new(2.0, 2.0, 2.0), 0.5),
            &cube(DVec3::ZERO, 1.0),
        );
        assert!((t.depth(DVec3::ZERO) - (0.5 - 3f64.sqrt())).abs() < 1e-12);
        // Rotated 45° about z, the cube reaches √2 along x.
        let h = 0.5f64.sqrt();
        let diamond = Geometry::Box {
            center: DVec3::new(3.0, 0.0, 0.0),
            axes: [DVec3::new(h, h, 0.0), DVec3::new(-h, h, 0.0), DVec3::Z],
            half: [1.0; 3],
        };
        let t = Truth::new(&cube(DVec3::ZERO, 1.0), &diamond);
        assert!((t.depth(DVec3::ZERO) - (2f64.sqrt() - 2.0)).abs() < 1e-12);
    }

    #[test]
    fn shortest_way_out_near_another() {
        // A ball whose middle is 0.5 beyond another's along x goes out along x.
        let ball = |x| Geometry::Sphere {
            center: DVec3::X * x,
            radius: 1.0,
        };
        let t = Truth::new(&ball(0.5), &ball(0.0));
        let n = DVec3::new(0.8, 0.36, -0.48);
        assert!(t.shortest_near(n).angle_between(DVec3::X) < 2e-4);
        // Out of a cube, the shortest near a face's normal is that normal, though another face is
        // nearer: 1.5 out along x, and 2.25 along y.
        let t = Truth::new(&ball(0.5), &cube(DVec3::Y * 0.25, 1.0));
        let n = DVec3::new(0.1, 1.0, 0.2).normalize();
        assert!(t.shortest_near(n).angle_between(DVec3::Y) < 2e-4);
        assert!(t.shortest_near(DVec3::X).angle_between(DVec3::X) < 2e-4);
    }

    #[test]
    fn depth_and_sweep_of_segments() {
        let pole = Geometry::Capsule {
            a: DVec3::new(2.0, -1.0, 0.0),
            b: DVec3::new(2.0, 1.0, 0.0),
            radius: 0.0,
        };
        let rod = Geometry::Capsule {
            a: DVec3::new(5.0, 0.5, -1.0),
            b: DVec3::new(5.0, 0.5, 1.0),
            radius: 0.0,
        };
        let t = Truth::new(&rod, &pole);
        assert!((t.depth(DVec3::ZERO) + 3.0).abs() < 1e-12);
        // Moving along -x, the rod crosses the pole at t = 3, 0.5 inside the ends of both.
        let sweep = t.sweep(DVec3::new(-1.0, 0.0, 0.0));
        let (entry, exit) = sweep.overlap.unwrap();
        assert!((entry - 3.0).abs() < 1e-9 && (exit - 3.0).abs() < 1e-9);
        assert!((sweep.max_depth - 0.5).abs() < 1e-9, "{}", sweep.max_depth);
        // Raised by 1, it passes 0.5 above the pole's end.
        let raised = Truth::new(&rod.shifted(DVec3::Y), &pole);
        let sweep = raised.sweep(DVec3::new(-1.0, 0.0, 0.0));
        assert!(sweep.overlap.is_none() && (sweep.max_depth + 0.5).abs() < 1e-9);
        // A box 2 wide centered at the origin, and the pole: 1 apart along x.
        let t = Truth::new(&pole, &cube(DVec3::ZERO, 1.0));
        assert!((t.depth(DVec3::ZERO) + 1.0).abs() < 1e-12);
        let ball = Geometry::Sphere {
            center: DVec3::new(2.5, 1.0, 0.0),
            radius: 1.0,
        };
        assert!((Truth::new(&ball, &pole).depth(DVec3::ZERO) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn depth_of_capsules() {
        // Upright, its segment from y = 2 to 4 above a cube 2 wide at the origin, 0.5 round.
        let capsule = |a: DVec3, b: DVec3| Geometry::Capsule { a, b, radius: 0.5 };
        let upright = capsule(DVec3::new(0.0, 2.0, 0.0), DVec3::new(0.0, 4.0, 0.0));
        let t = Truth::new(&upright, &cube(DVec3::ZERO, 1.0));
        assert!((t.depth(DVec3::ZERO) + 0.5).abs() < 1e-12);
        // Beside the cube's edge along z, 1 out along x and y from it: √2 from it.
        let beside = capsule(DVec3::new(2.0, 2.0, -5.0), DVec3::new(2.0, 2.0, 5.0));
        let t = Truth::new(&beside, &cube(DVec3::ZERO, 1.0));
        assert!((t.depth(DVec3::ZERO) - (0.5 - 2f64.sqrt())).abs() < 1e-12);
        // Across that edge, along (1, -1, 0), through (2, 2, 0): √2 from it at its middle.
        let across = capsule(DVec3::new(3.0, 1.0, 0.0), DVec3::new(1.0, 3.0, 0.0));
        let t = Truth::new(&across, &cube(DVec3::ZERO, 1.0));
        assert!((t.depth(DVec3::ZERO) - (0.5 - 2f64.sqrt())).abs() < 1e-12);
        // Through it, its segment 1 deep from its top face: 1.5 to go up.
        let through = capsule(DVec3::new(-3.0, 0.0, 0.0), DVec3::new(3.0, 0.0, 0.0));
        let t = Truth::new(&through, &cube(DVec3::ZERO, 1.0));
        assert!((t.depth(DVec3::ZERO) - 1.5).abs() < 1e-12);
        // Two crossed at right angles, 0.6 apart: 0.4 deep.
        let other = capsule(DVec3::new(-1.0, 0.6, 2.0), DVec3::new(1.0, 0.6, 2.0));
        let along_z = capsule(DVec3::new(0.0, 0.0, 0.0), DVec3::new(0.0, 0.0, 4.0));
        assert!((Truth::new(&other, &along_z).depth(DVec3::ZERO) - 0.4).abs() < 1e-12);
    }

    #[test]
    fn sweep_of_known_pair() {
        let ball = Geometry::Sphere {
            center: DVec3::ZERO,
            radius: 1.0,
        };
        let t = Truth::new(&ball, &cube(DVec3::new(5.0, 0.0, 0.0), 1.0));
        let sweep = t.sweep(DVec3::new(2.0, 0.0, 0.0));
        let (entry, exit) = sweep.overlap.unwrap();
        assert!((entry - 1.5).abs() < 1e-9 && (exit - 3.5).abs() < 1e-9);
        assert!((sweep.max_depth - 2.0).abs() < 1e-9);
    }

    /// Points from a seeded xorshift, in the box `[-1, 1]³` scaled by `size` about `center`.
    fn scattered(seed: u64, size: f64, center: DVec3) -> impl FnMut() -> DVec3 {
        let mut state = seed;
        let mut unit = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
        };
        move || center + DVec3::new(unit(), unit(), unit()) * size
    }

    /// A prism of six sides along z, of 12 vertices, and the hull of 8 points.
    fn polyhedra() -> [Polyhedron; 2] {
        let prism = (0..6)
            .flat_map(|i| {
                let (sin, cos) = (f64::from(i) * std::f64::consts::TAU / 6.0).sin_cos();
                [-1.0, 1.0].map(|z| DVec3::new(cos, sin, z))
            })
            .collect();
        let mut point = scattered(7, 1.0, DVec3::ZERO);
        let hull = (0..8).map(|_| point().normalize()).collect();
        [Polyhedron::new(prism), Polyhedron::new(hull)]
    }

    #[test]
    fn faces_and_edges_of_a_prism() {
        let [prism, _] = polyhedra();
        assert_eq!((prism.faces.len(), prism.edges.len()), (8, 18));
        assert!(
            prism
                .faces
                .iter()
                .all(|f| f.corners.len() == 4 || f.corners.len() == 6)
        );
        assert!(prism.edges.iter().all(|e| e.faces.len() == 2));
    }

    #[test]
    fn nearest_by_the_faces_and_edges_that_count() {
        let mut point = scattered(11, 3.0, DVec3::ZERO);
        for poly in polyhedra() {
            // How many points outside, and segments apart, it checked.
            let (mut outside, mut apart) = (0, 0);
            for _ in 0..1000 {
                let (p, q) = (point(), point());
                // Of every face, and of every edge and the ends.
                let nearest = |x: DVec3| {
                    (poly.faces.iter().zip(&poly.planes))
                        .map(|(face, &plane)| (poly.nearest_on_face(x, face, plane) - x).length())
                        .fold(f64::INFINITY, f64::min)
                };
                if poly.beyond(p) > 0.0 {
                    assert!(((poly.nearest(p) - p).length() - nearest(p)).abs() < 1e-12);
                    outside += 1;
                }
                let capsule = Geometry::Capsule {
                    a: p,
                    b: q,
                    radius: 0.0,
                };
                let truth = Truth::new(&capsule, &Geometry::Polyhedron(poly.clone()));
                if truth.depth(DVec3::ZERO) < 0.0 {
                    let distance = (poly.edges.iter())
                        .map(|e| {
                            segment_distance((p, q), (poly.points[e.ends.0], poly.points[e.ends.1]))
                        })
                        .fold(nearest(p).min(nearest(q)), f64::min);
                    assert!((poly.segment_distance((p, q)) - distance).abs() < 1e-12);
                    apart += 1;
                }
            }
            assert!(
                outside > 500 && apart > 100,
                "{outside} outside, {apart} apart"
            );
        }
    }

    #[test]
    fn placed_as_found_where_it_is() {
        // Mirrored across x, scaled and moved, and turned by a quarter turn about z.
        let moves: [fn(DVec3) -> DVec3; 2] = [
            |p| DVec3::new(-p.x, p.y, p.z) * 2.5 + DVec3::new(10.0, -3.0, 4.0),
            |p| DVec3::new(-p.y, p.x, p.z) * 0.5 + DVec3::new(-1.0, 2.0, 0.0),
        ];
        for poly in polyhedra() {
            for to in moves {
                let points: Vec<DVec3> = poly.points.iter().map(|&p| to(p)).collect();
                let (placed, found) = (poly.placed(points.clone()), Polyhedron::new(points));
                let mut point = scattered(3, 6.0, to(DVec3::ZERO));
                for _ in 0..1000 {
                    let x = point();
                    assert!((placed.depth_of(x) - found.depth_of(x)).abs() < 1e-12);
                }
            }
        }
    }

    /// A shape of each kind about `center`, half of them stretched or rounded, turned any way.
    fn any_shape(kind: usize, center: DVec3, point: &mut impl FnMut() -> DVec3) -> Geometry {
        let u = point().normalize();
        let w = u.cross(point()).normalize();
        let axes = [u, w, u.cross(w)];
        let half = point().abs() + 0.1;
        let round = Ellipsoid::new([u * half.x, w * half.y, axes[2] * half.z]);
        let e = point();
        let radius = half.x;
        match kind {
            0 => Geometry::Stretched {
                a: center,
                b: center,
                round,
            },
            1 => Geometry::Stretched {
                a: center - e,
                b: center + e,
                round,
            },
            2 => Geometry::Sphere { center, radius },
            3 => Geometry::Capsule {
                a: center - e,
                b: center + e,
                radius,
            },
            4 => Geometry::Sphere {
                center,
                radius: 0.0,
            },
            5 => Geometry::Capsule {
                a: center - e,
                b: center + e,
                radius: 0.0,
            },
            6 => Geometry::Box {
                center,
                axes,
                half: half.to_array(),
            },
            _ => {
                let points = (0..6).map(|_| center + point()).collect();
                Geometry::Polyhedron(Polyhedron::new(points))
            }
        }
    }

    /// The two ways to take a stretched shape agree: where the frame has the shapes touch, moving one
    /// into the other, the search has them no deeper than nothing, and past that, deeper the further.
    #[test]
    fn stretched_shapes_touch_where_no_way_reaches_past_them() {
        let mut point = scattered(5, 1.0, DVec3::ZERO);
        for i in 0..300 {
            let (kind, other) = (i % 2, i / 2 % 8);
            let a = any_shape(kind, DVec3::ZERO, &mut point);
            let b = any_shape(other, point() * 3.0, &mut point);
            let (a, b) = if i % 32 < 16 { (a, b) } else { (b, a) };
            let truth = Truth::new(&a, &b);
            let vel = b.center() - a.center();
            let (entry, exit) = truth
                .sweep(vel)
                .overlap
                .expect("one goes through the other");
            let stretched = truth.stretched.as_ref().unwrap();
            for t in [entry, exit] {
                let (deep, _) = truth.least_reach(vel * t, &stretched.ways, true);
                assert!(deep.abs() < 1e-7, "{deep:e} deep at {t}: {a:?} and {b:?}");
            }
            // A bound is on its side of how deep they are, in passing and just inside.
            for part in [0.5, 0.05, 0.001] {
                let offset = vel * (entry + part * (exit - entry));
                let deep = truth.depth(offset);
                let bound = |limit| truth.depth_or_bound(offset, limit);
                assert!(bound(0.0) <= deep + 1e-9, "{deep:e} deep: {a:?} and {b:?}");
                let most = bound(100.0);
                assert!(
                    most >= deep - 1e-9,
                    "{deep:e} deep, not {most:e}: {a:?} and {b:?}"
                );
            }
            // As deep as the shapes reach apart, moved out along the way it is least.
            if let Some(p) = contact(&a.shifted(vel * entry), &b) {
                for shape in [&a.shifted(vel * entry), &b] {
                    let outside = -depth_of(p, shape);
                    assert!(outside < 1e-7, "{p} is {outside:e} outside {shape:?}");
                }
            }
        }
    }

    /// A cylinder about `center`, turned any way.
    fn any_cylinder(center: DVec3, point: &mut impl FnMut() -> DVec3) -> Geometry {
        let e = point();
        Geometry::Cylinder {
            a: center - e,
            b: center + e,
            radius: point().x.abs() + 0.1,
        }
    }

    /// How far apart a cylinder and another shape are has its proof: the plane across the way between
    /// them keeps them as far apart, and no two shapes are further apart than two points of them. Moving
    /// one into the other, they are as deep as the shortest way out as they touch, not at all.
    #[test]
    fn a_cylinder_is_as_far_as_a_plane_keeps_it() {
        let mut point = scattered(9, 1.0, DVec3::ZERO);
        let (mut apart, mut through) = (0, 0);
        for i in 0..700 {
            let a = any_cylinder(DVec3::ZERO, &mut point);
            let center = point() * 4.0;
            let b = match i % 7 {
                0 => any_cylinder(center, &mut point),
                kind => any_shape(kind + 1, center, &mut point),
            };
            let (a, b) = if i % 14 < 7 { (a, b) } else { (b, a) };
            let truth = Truth::new(&a, &b);
            let cylinders = truth.cylinders.as_ref().unwrap();
            if let Some((_, n)) = truth.cores_apart(DVec3::ZERO, cylinders) {
                let (depth, gap) = (truth.depth(DVec3::ZERO), truth.gap(n, DVec3::ZERO));
                assert!(
                    (gap + depth).abs() < 1e-7,
                    "{depth}, not {gap}: {a:?} and {b:?}"
                );
                apart += 1;
            }
            let vel = b.center() - a.center();
            let sweep = truth.sweep(vel);
            let Some((entry, exit)) = sweep.overlap else {
                panic!("one goes through the other: {a:?} and {b:?}");
            };
            for t in [entry, exit] {
                let deep = truth.depth(vel * t);
                assert!(deep.abs() < 1e-7, "{deep:e} deep at {t}: {a:?} and {b:?}");
            }
            // As deep half-way as by the search along the whole way, or less.
            let deepest = truth.deepest_along(vel * entry, vel * (exit - entry));
            let half_way = sweep.max_depth;
            assert!(
                (-1e-9..=deepest + 1e-7).contains(&half_way),
                "{half_way} of {deepest}: {a:?}, {b:?}"
            );
            through += usize::from(sweep.max_depth > 0.05);
            // One point of both, where one of them is round.
            if let Some(p) = contact(&a.shifted(vel * entry), &b) {
                for shape in [&a.shifted(vel * entry), &b] {
                    let outside = -depth_of(p, shape);
                    assert!(outside < 1e-7, "{p} is {outside:e} outside {shape:?}");
                }
            }
        }
        assert!(
            apart > 200 && through > 200,
            "{apart} apart, {through} through"
        );
    }

    /// A segment that starts on a cylinder's surface and goes into it is as deep as if it started a hair
    /// before: its end, but for a rounding, was all of it that the two had in common, in 1 of 3000.
    #[test]
    fn a_segment_from_a_cylinders_surface_is_in_it() {
        let mut point = scattered(21, 1.0, DVec3::ZERO);
        let mut inside = 0;
        for i in 0..2000 {
            let cylinder = any_cylinder(DVec3::ZERO, &mut point);
            let from = cylinder.nearest_on_core(point() * 9.0);
            let to = from + point() * 2.0;
            let depth = |a: DVec3| {
                let segment = Geometry::Capsule {
                    a,
                    b: to,
                    radius: 0.5,
                };
                let pair = if i % 2 == 0 {
                    (&segment, &cylinder)
                } else {
                    (&cylinder, &segment)
                };
                Truth::new(pair.0, pair.1).depth(DVec3::ZERO)
            };
            let (at, before) = (depth(from), depth(from - (to - from) * 1e-9));
            assert!(
                (at - before).abs() < 1e-7,
                "{at}, {before}: {cylinder:?}, {from} to {to}"
            );
            inside += usize::from(at > 0.51);
        }
        assert!(inside > 400, "{inside} of 2000 go in");
    }

    /// Of many sides, a prism is nearly a cylinder, and its truth is by its faces and edges.
    #[test]
    fn a_cylinder_is_nearly_a_prism_of_many_sides() {
        const SIDES: usize = 24;
        // Its corners on the rim, and its sides off it by this much of the radius.
        let short = 1.0 - (std::f64::consts::PI / SIDES as f64).cos();
        let mut point = scattered(13, 1.0, DVec3::ZERO);
        for i in 0..40 {
            let (e, radius) = (point(), 0.6);
            let (u, w) = e.normalize().any_orthonormal_pair();
            let rim = (0..SIDES).flat_map(|k| {
                let (sin, cos) = (k as f64 / SIDES as f64 * std::f64::consts::TAU).sin_cos();
                let out = (u * cos + w * sin) * radius;
                [out - e, out + e]
            });
            let prism = Geometry::Polyhedron(Polyhedron::new(rim.collect()));
            let cylinder = Geometry::Cylinder {
                a: -e,
                b: e,
                radius,
            };
            let other = any_shape(2 + i % 6, point() * 1.5, &mut point);
            let depth = |a: &Geometry| Truth::new(a, &other).depth(DVec3::ZERO);
            let (round, flat) = (depth(&cylinder), depth(&prism));
            // Two flat shapes apart are as far as their faces and edges say, or further.
            if flat > 0.0 || other.radius() > 0.0 {
                let less = round - flat;
                assert!(
                    (-1e-9..=radius * short + 1e-9).contains(&less),
                    "{round}, {flat}: {other:?}"
                );
            }
        }
    }
}
