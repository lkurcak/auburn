//! Exact ground truth, computed in f64 without the library: no support functions, no GJK.
//!
//! Spheres (and points, as spheres of radius 0), oriented boxes and capsules (and segments, as
//! capsules of radius 0) have closed forms: sphere against sphere by the distance between
//! centers, sphere against box in the box's frame, sphere against capsule by the distance from
//! its segment, capsule against capsule by the distance between their segments, and box against
//! box or capsule by the separating axis theorem, on 15 axes and on 6. That is exact for overlap
//! depth and for whether they overlap; for separated shapes it gives no more than the distance,
//! which keeps "too close to call" conservative. A capsule that rounds its segment needs the
//! distance itself: the segment's from the box, by where along it that is least.
//!
//! A convex polyhedron is its vertices and the triangles of its faces, found by brute force: a
//! sphere against one by the distance from its triangles, and a box, a segment or another
//! polyhedron by the separating axis theorem, on their faces' normals and their edges' cross
//! products, and a capsule apart from one by the distance from its ends and its edges.

use bevy_math::{DVec2, DVec3};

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
    /// A convex polyhedron: see [`Polyhedron`].
    Polyhedron(Polyhedron),
}

/// A convex polyhedron, by triangles of its points: a face of more than three corners is each
/// triangle of them.
#[derive(Clone, Debug)]
pub struct Polyhedron {
    points: Vec<DVec3>,
    /// The vertices of each face, counterclockwise seen from outside.
    triangles: Vec<[usize; 3]>,
    /// Each face's unit normal, out of it, and how far along it the face is.
    planes: Vec<(DVec3, f64)>,
    /// Each edge's ends.
    edges: Vec<(usize, usize)>,
}

impl Polyhedron {
    /// The hull of `points`, by brute force: each triangle of them with all the others behind it,
    /// or in its plane, is a face. Points in general position, as no four in a plane, make no
    /// other faces, and four corners of a face make four triangles, each of which is in it.
    ///
    /// A point is in a triangle's plane within 1e-9 of how far the points reach from the origin,
    /// a rounding of the corners of a face in a plane exactly in a shape's own frame, once they
    /// are put in the world. Strictly, rounding left out such faces of the benchmarks' ramps, and
    /// had their casts 1.07 off (#120).
    pub fn new(points: Vec<DVec3>) -> Self {
        let n = points.len();
        let reach = (points.iter()).fold(0.0f64, |reach, p| reach.max(p.abs().max_element()));
        let eps = 1e-9 * reach;
        let (mut triangles, mut planes, mut edges) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    let normal = (points[j] - points[i])
                        .cross(points[k] - points[i])
                        .normalize();
                    let beyond = (0..n)
                        .filter(|&l| l != i && l != j && l != k)
                        .map(|l| (points[l] - points[i]).dot(normal))
                        .map(|b| if b.abs() <= eps { 0.0 } else { b });
                    let (lo, hi) =
                        beyond.fold((0.0f64, 0.0f64), |(lo, hi), b| (lo.min(b), hi.max(b)));
                    let (triangle, normal) = match (lo < 0.0, hi > 0.0) {
                        (true, false) => ([i, j, k], normal),
                        (false, true) => ([i, k, j], -normal),
                        _ => continue,
                    };
                    triangles.push(triangle);
                    planes.push((normal, normal.dot(points[i])));
                    for (a, b) in [(i, j), (j, k), (i, k)] {
                        if !edges.contains(&(a, b)) {
                            edges.push((a, b));
                        }
                    }
                }
            }
        }
        Self {
            points,
            triangles,
            planes,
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
    /// a corner of, as it isn't once four of them are close to a plane.
    pub fn is_in_general_position(&self, n: usize, margin: f64) -> bool {
        let corners: Vec<usize> = (0..self.points.len())
            .filter(|i| self.triangles.iter().any(|t| t.contains(i)))
            .collect();
        corners.len() == n
            && (self.triangles.iter().zip(&self.planes)).all(|(t, &(normal, d))| {
                (0..self.points.len())
                    .filter(|i| !t.contains(i))
                    .all(|i| normal.dot(self.points[i]) - d <= -margin)
            })
    }

    /// How far beyond the furthest of its faces' planes `x` is: minus how deep it is if it is
    /// inside.
    fn beyond(&self, x: DVec3) -> f64 {
        (self.planes.iter())
            .map(|&(n, d)| n.dot(x) - d)
            .fold(f64::NEG_INFINITY, f64::max)
    }

    /// Its point nearest to `x`: `x` itself if it is inside, and outside, the nearest of its
    /// faces'. Each face of more than three corners is several triangles, whose planes differ by
    /// a rounding: taken only among the faces whose plane `x` is beyond, as the nearest is on one,
    /// a point on such a face was nearest to the edge of a triangle of it, 0.08 away.
    fn nearest(&self, x: DVec3) -> DVec3 {
        if self.beyond(x) <= 0.0 {
            return x;
        }
        (self.triangles.iter())
            .map(|t| nearest_on_triangle(x, t.map(|i| self.points[i])))
            .min_by(|p, q| (*p - x).length().total_cmp(&(*q - x).length()))
            .expect("a polyhedron has faces")
    }

    /// How far `x` is inside it: negative outside it.
    fn depth_of(&self, x: DVec3) -> f64 {
        let beyond = self.beyond(x);
        if beyond <= 0.0 {
            -beyond
        } else {
            -(self.nearest(x) - x).length()
        }
    }

    /// The directions of its edges.
    fn edge_directions(&self) -> Vec<DVec3> {
        (self.edges.iter())
            .map(|&(a, b)| (self.points[b] - self.points[a]).normalize())
            .collect()
    }

    /// How far the segment from `p` to `q` is from it: 0 if they meet. Apart, the nearest point
    /// of the segment is an end, or the segment is nearest to an edge.
    fn segment_distance(&self, (p, q): (DVec3, DVec3)) -> f64 {
        let ends = [p, q].map(|x| (self.nearest(x) - x).length());
        (self.edges.iter())
            .map(|&(a, b)| segment_distance((p, q), (self.points[a], self.points[b])))
            .fold(ends[0].min(ends[1]), f64::min)
    }
}

/// The point of the triangle through `t` nearest to `x`.
fn nearest_on_triangle(x: DVec3, t: [DVec3; 3]) -> DVec3 {
    let [a, b, c] = t;
    let n = (b - a).cross(c - a);
    let on_plane = x - n * ((x - a).dot(n) / n.length_squared());
    // Inside each edge, seen from outside.
    let inside = [(a, b), (b, c), (c, a)]
        .iter()
        .all(|&(p, q)| (q - p).cross(on_plane - p).dot(n) >= 0.0);
    if inside {
        return on_plane;
    }
    [(a, b), (b, c), (c, a)]
        .map(|(p, q)| nearest_on_segment(x, p, q))
        .into_iter()
        .min_by(|p, q| (*p - x).length().total_cmp(&(*q - x).length()))
        .expect("a triangle has edges")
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
                points: (0..8)
                    .map(|i| {
                        (0..3).fold(*center, |p, k| {
                            let sign = if i >> k & 1 == 0 { -1.0 } else { 1.0 };
                            p + axes[k] * (sign * half[k])
                        })
                    })
                    .collect(),
                faces: axes.to_vec(),
                edges: axes.to_vec(),
            }),
            Geometry::Polyhedron(poly) => Some(Self {
                points: poly.points.clone(),
                faces: poly.planes.iter().map(|&(n, _)| n).collect(),
                edges: poly.edge_directions(),
            }),
            // A segment, which has no faces.
            Geometry::Capsule { a, b, .. } => Some(Self {
                points: vec![*a, *b],
                faces: Vec::new(),
                edges: vec![(*b - *a).normalize()],
            }),
            Geometry::Sphere { .. } => None,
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
}

/// What happens when the first shape moves along a line, over all of time.
pub struct Sweep {
    /// The deepest overlap along the line; negative when the shapes never touch.
    pub max_depth: f64,
    /// When the shapes overlap, as `(entry, exit)`.
    pub overlap: Option<(f64, f64)>,
}

impl Geometry {
    fn center(&self) -> DVec3 {
        match self {
            Geometry::Sphere { center, .. } | Geometry::Box { center, .. } => *center,
            Geometry::Capsule { a, b, .. } => 0.5 * (*a + *b),
            Geometry::Polyhedron(poly) => {
                poly.points.iter().sum::<DVec3>() / poly.points.len() as f64
            }
        }
    }

    fn reach(&self) -> f64 {
        match self {
            Geometry::Sphere { radius, .. } => *radius,
            Geometry::Box { half, .. } => DVec3::from(*half).length(),
            Geometry::Capsule { a, b, radius } => 0.5 * (*b - *a).length() + radius,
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
            Geometry::Polyhedron(poly) => (poly.points.iter())
                .map(|p| (*p - self.center()).dot(n))
                .fold(f64::NEG_INFINITY, f64::max),
        }
    }

    /// How far it is rounded: a sphere's or a capsule's radius.
    fn radius(&self) -> f64 {
        match self {
            Geometry::Sphere { radius, .. } | Geometry::Capsule { radius, .. } => *radius,
            Geometry::Box { .. } | Geometry::Polyhedron(_) => 0.0,
        }
    }

    /// The same shape, translated by `offset`.
    pub fn shifted(&self, offset: DVec3) -> Self {
        let mut shape = self.clone();
        match &mut shape {
            Geometry::Sphere { center, .. } | Geometry::Box { center, .. } => *center += offset,
            Geometry::Capsule { a, b, .. } => {
                *a += offset;
                *b += offset;
            }
            Geometry::Polyhedron(poly) => {
                for p in &mut poly.points {
                    *p += offset;
                }
                for (n, d) in &mut poly.planes {
                    *d += n.dot(offset);
                }
            }
        }
        shape
    }

    /// The point of its core nearest to `x`: a sphere's center, or a box's or a capsule's
    /// segment's nearest point.
    fn nearest_on_core(&self, x: DVec3) -> DVec3 {
        match self {
            Geometry::Sphere { center, .. } => *center,
            Geometry::Box { center, axes, half } => {
                let d = x - *center;
                (0..3).fold(*center, |q, i| {
                    q + axes[i] * d.dot(axes[i]).clamp(-half[i], half[i])
                })
            }
            Geometry::Capsule { a, b, .. } => nearest_on_segment(x, *a, *b),
            Geometry::Polyhedron(poly) => poly.nearest(x),
        }
    }

    /// Its point nearest to `x`, outside it: out from its core's by its radius.
    fn nearest(&self, x: DVec3) -> DVec3 {
        let core = self.nearest_on_core(x);
        core + (x - core).normalize_or_zero() * self.radius()
    }
}

/// How far `p` is inside `shape`: negative outside it.
pub fn depth_of(p: DVec3, shape: &Geometry) -> f64 {
    match shape {
        Geometry::Sphere { center, radius } => radius - (p - *center).length(),
        Geometry::Box { center, axes, half } => -box_distance(p, *center, axes, half),
        Geometry::Capsule { a, b, radius } => radius - (p - nearest_on_segment(p, *a, *b)).length(),
        Geometry::Polyhedron(poly) => poly.depth_of(p),
    }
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
/// ball: a single point with a radius.
pub fn contact(a: &Geometry, b: &Geometry) -> Option<DVec3> {
    match (a, b) {
        // From `b`'s center out towards `a`'s core by its radius.
        (_, Geometry::Sphere { center, radius }) => {
            let towards = a.nearest_on_core(*center) - *center;
            Some(*center + towards.normalize_or_zero() * *radius)
        }
        (Geometry::Sphere { center, .. }, _) => Some(b.nearest(*center)),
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

/// The smallest overlap of the segment from `p` to `q` and a box over the separating axes: the
/// box's three, and the segment crossed with each of them. Negative when one separates.
fn segment_box_depth((p, q): (DVec3, DVec3), b: (DVec3, &[DVec3; 3], &[f64; 3])) -> f64 {
    let (cb, axb, hb) = b;
    let (middle, half) = (0.5 * (p + q), 0.5 * (q - p));
    let mut axes: Vec<DVec3> = axb.to_vec();
    for v in axb {
        let c = half.cross(*v);
        // Parallel, it adds nothing the face axes don't already cover.
        if c.length() > 1e-9 * half.length() {
            axes.push(c.normalize());
        }
    }
    axes.iter()
        .map(|&l| {
            let reach_b: f64 = (0..3).map(|i| hb[i] * axb[i].dot(l).abs()).sum();
            reach_b + half.dot(l).abs() - (cb - middle).dot(l).abs()
        })
        .fold(f64::INFINITY, f64::min)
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

/// The smallest overlap of two boxes over the separating axes; negative when one separates.
fn box_box_depth(a: (DVec3, &[DVec3; 3], &[f64; 3]), b: (DVec3, &[DVec3; 3], &[f64; 3])) -> f64 {
    let ((ca, axa, ha), (cb, axb, hb)) = (a, b);
    let mut axes: Vec<DVec3> = axa.iter().chain(axb).copied().collect();
    for u in axa {
        for v in axb {
            let c = u.cross(*v);
            // Parallel edges add nothing the face axes don't already cover.
            if c.length() > 1e-9 {
                axes.push(c.normalize());
            }
        }
    }
    let radius = |axes: &[DVec3; 3], half: &[f64; 3], l: DVec3| -> f64 {
        (0..3).map(|i| half[i] * axes[i].dot(l).abs()).sum()
    };
    axes.iter()
        .map(|&l| radius(axa, ha, l) + radius(axb, hb, l) - (cb - ca).dot(l).abs())
        .fold(f64::INFINITY, f64::min)
}

/// How deep a capsule around the segment from `p` to `q`, of `radius`, is in a box: the
/// segment's depth by the separating axes, and `radius` more, or if the segment is apart from
/// the box, `radius` less its distance. A segment, of radius 0, takes the separating axes'
/// bound apart, too, as two boxes do.
fn capsule_box_depth(
    (p, q): (DVec3, DVec3),
    radius: f64,
    b: (DVec3, &[DVec3; 3], &[f64; 3]),
) -> f64 {
    let depth = segment_box_depth((p, q), b);
    if depth >= 0.0 || radius == 0.0 {
        depth + radius
    } else {
        radius - segment_box_distance((p, q), b)
    }
}

impl Truth {
    pub fn new(a: &Geometry, b: &Geometry) -> Self {
        let polyhedron =
            matches!(a, Geometry::Polyhedron(_)) || matches!(b, Geometry::Polyhedron(_));
        let axes = match (Hull::of(a), Hull::of(b)) {
            (Some(ha), Some(hb)) if polyhedron => separating_axes(&ha, &hb),
            _ => Vec::new(),
        };
        Self {
            a: a.clone(),
            b: b.clone(),
            axes,
        }
    }

    /// Signed depth after translating the first shape by `offset`.
    pub fn depth(&self, offset: DVec3) -> f64 {
        use Geometry::{Box, Capsule, Polyhedron, Sphere};
        match (&self.a, &self.b) {
            (Sphere { center, radius }, Polyhedron(poly)) => {
                radius + poly.depth_of(*center + offset)
            }
            (Polyhedron(poly), Sphere { center, radius }) => {
                radius + poly.depth_of(*center - offset)
            }
            // A segment's depth by the separating axes, and a capsule's radius more, or less its
            // distance if the segment is apart.
            (Capsule { a, b, radius }, Polyhedron(poly)) => {
                let depth = overlap(&self.axes, offset);
                if depth >= 0.0 || *radius == 0.0 {
                    depth + radius
                } else {
                    radius - poly.segment_distance((*a + offset, *b + offset))
                }
            }
            (Polyhedron(poly), Capsule { a, b, radius }) => {
                let depth = overlap(&self.axes, offset);
                if depth >= 0.0 || *radius == 0.0 {
                    depth + radius
                } else {
                    radius - poly.segment_distance((*a - offset, *b - offset))
                }
            }
            (Polyhedron(_), _) | (_, Polyhedron(_)) => overlap(&self.axes, offset),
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
            (
                Box {
                    center: ca,
                    axes: aa,
                    half: ha,
                },
                Box {
                    center: cb,
                    axes: ab,
                    half: hb,
                },
            ) => box_box_depth((*ca + offset, aa, ha), (*cb, ab, hb)),
            (Sphere { center, radius }, Capsule { .. }) => {
                depth_of(*center + offset, &self.b) + radius
            }
            (Capsule { .. }, Sphere { center, radius }) => {
                depth_of(*center - offset, &self.a) + radius
            }
            (Capsule { a, b, radius }, Box { center, axes, half }) => {
                capsule_box_depth((*a + offset, *b + offset), *radius, (*center, axes, half))
            }
            (Box { center, axes, half }, Capsule { a, b, radius }) => {
                capsule_box_depth((*a - offset, *b - offset), *radius, (*center, axes, half))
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
        }
    }

    /// How far apart the plane across the unit vector `n` keeps the shapes, once the first is
    /// translated by `offset`: negative if it can't, by as much as the plane cuts into them.
    /// The first shape is on the side `n` points to.
    pub fn gap(&self, n: DVec3, offset: DVec3) -> f64 {
        let least_a = (self.a.center() + offset).dot(n) - self.a.reach_along(-n);
        let most_b = self.b.center().dot(n) + self.b.reach_along(n);
        least_a - most_b
    }

    /// Moves the first shape with velocity `vel` over all of time.
    ///
    /// The depth is concave in time, so a ternary search finds the deepest point and two
    /// bisections find where the depth crosses zero on either side of it.
    pub fn sweep(&self, vel: DVec3) -> Sweep {
        if let (
            Geometry::Capsule {
                a: p,
                b: q,
                radius: 0.0,
            },
            Geometry::Capsule {
                a: r,
                b: s,
                radius: 0.0,
            },
        ) = (&self.a, &self.b)
        {
            return flat_sweep([*p - *r, *q - *r, *q - *s, *p - *s], vel);
        }
        let depth_at = |t: f64| self.depth(vel * t);
        let extent = (self.a.center() - self.b.center()).length() + self.a.reach() + self.b.reach();
        let horizon = 4.0 * extent.max(1e-30) / vel.length();
        let (mut lo, mut hi) = (-horizon, horizon);
        for _ in 0..100 {
            let m1 = lo + (hi - lo) / 3.0;
            let m2 = hi - (hi - lo) / 3.0;
            if depth_at(m1) < depth_at(m2) {
                lo = m1;
            } else {
                hi = m2;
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
            for _ in 0..64 {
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

/// [`Truth::sweep`] for two segments, whose Minkowski difference, the parallelogram through
/// `corners`, is flat: the first shape, moved by `offset`, overlaps the second where `-offset` is
/// in it, so moving at `vel`, it touches it only as `-vel * t` crosses it, at one moment, and
/// its depth is never above zero.
///
/// Instead, `max_depth` is how far the line of `-vel * t` is inside the parallelogram's edges,
/// looking along it: positive if it crosses the parallelogram within them, and minus how far it
/// misses them otherwise. Within that, the cast could graze an edge, or pass it by rounding.
fn flat_sweep(corners: [DVec3; 4], vel: DVec3) -> Sweep {
    let along = vel.normalize();
    let (u, w) = along.any_orthonormal_pair();
    let flat = corners.map(|c| DVec2::new(c.dot(u), c.dot(w)));
    let edges = [0, 1, 2, 3].map(|i| (flat[i], flat[(i + 1) % 4]));
    // From the origin to an edge, the line along `vel` looked along.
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
    let missing = || Sweep {
        max_depth: -edges
            .into_iter()
            .map(distance)
            .fold(f64::INFINITY, f64::min),
        overlap: None,
    };
    let (e, f) = (flat[1] - flat[0], flat[3] - flat[0]);
    let area = e.perp_dot(f);
    let size = (corners[1] - corners[0]).length() * (corners[3] - corners[0]).length();
    if area.abs() <= 1e-12 * size {
        return missing();
    }
    // How far inside each edge the origin is, on the parallelogram's side of it.
    let inside = edges.map(|(p, q)| {
        let e = q - p;
        p.perp_dot(e) * area.signum() / e.length()
    });
    let margin = inside.into_iter().fold(f64::INFINITY, f64::min);
    if margin <= 0.0 {
        return missing();
    }
    // `flat[0] + e s + f t = 0`, then where that is along `vel`.
    let (s, t) = (f.perp_dot(flat[0]) / area, -e.perp_dot(flat[0]) / area);
    let x = corners[0] + (corners[1] - corners[0]) * s + (corners[3] - corners[0]) * t;
    let time = -x.dot(vel) / vel.length_squared();
    Sweep {
        max_depth: margin,
        overlap: Some((time, time)),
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
        assert_eq!((poly.triangles.len(), poly.edges.len()), (4, 6));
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
}
