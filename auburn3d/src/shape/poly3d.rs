use crate::prelude::Box3d;
use crate::{DVec3, Vec3};
use crate::sealed::Flag;
use std::collections::HashMap;
use std::sync::Arc;

use super::Shape;

mod hull;

#[derive(Clone)]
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
/// Against a point, a box, a segment or another polyhedron, its queries take the separating axis
/// test, along its faces' normals and its edges' directions, which it keeps beside its vertices.
/// Its work grows with the pairs of an edge of each shape, so it takes a box against a polyhedron
/// of up to about 30 vertices, as a level's rocks, and two of up to about 7 each, as its ramps and
/// crates. Against a ball or a capsule, its queries take the test of the ball's center or the
/// capsule's segment: `collides` and `penetrates` with their distance from it where that is outside
/// it, and the casts by when it comes within the radius of a face, an edge or a corner, as
/// `move_and_slide` does too. Larger pairs go through the shapes' support functions, as a shape of
/// the game's own does: see [`Shape`].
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
    /// What the separating axis test takes of it: none for a flat one.
    features: Option<Arc<Features>>,
}

impl std::fmt::Debug for Poly3d {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Poly3d")
            .field("vertices", &self.vertices)
            .field("volume", &self.volume)
            .finish_non_exhaustive()
    }
}

impl Default for Poly3d {
    fn default() -> Self {
        Self {
            vertices: Arc::new([Vec3::ZERO]),
            volume: 0.0,
            features: None,
        }
    }
}

/// How many of a polyhedron's vertices the separating axis test takes at a time: their
/// coordinates are padded to a multiple of it.
pub(crate) const LANES: usize = 8;

/// What the separating axis test takes of a polyhedron with volume, in its own frame: its faces'
/// normals and its edges' directions, the axes along which it can be apart from another shape, and
/// its vertices, by their coordinates.
#[derive(Debug)]
pub(crate) struct Features {
    /// Its vertices' x, y and z, each padded to a multiple of [`LANES`] with the first vertex's,
    /// so that its span along an axis is found that many at a time.
    pub(crate) xs: Box<[f32]>,
    pub(crate) ys: Box<[f32]>,
    pub(crate) zs: Box<[f32]>,
    /// How many vertices it has, before the padding.
    pub(crate) count: usize,
    /// Its faces' normals, each plane once, either way round, as two parallel faces make one
    /// axis.
    pub(crate) faces: Box<[Face]>,
    /// Its edges' directions, each line once, either way round.
    pub(crate) edges: Box<[Edge]>,
    /// Its faces, as `faces` has them, by coordinate, for a ball's and a capsule's casts.
    pub(crate) face_lanes: FaceLanes,
    /// Its edges, each once, as segments: where a ball and a capsule meet it rounded, at an edge or
    /// a corner, in their casts.
    pub(crate) segments: Segments,
    /// How far it reaches along the axis it spreads most along: what a rounding is in proportion
    /// to.
    pub(crate) size: f32,
}

/// A polyhedron's faces, as [`Face`] has them, by their normals' x, y and z, and how far the
/// polyhedron reaches along each, its least and its greatest, so that a ball's and a capsule's
/// casts take them [`LANES`] at a time, as [`span`] takes the vertices. Each is padded to a multiple
/// of that by a slab that holds everything, so that the padding's place is no face's.
#[derive(Debug)]
pub(crate) struct FaceLanes {
    pub(crate) normal: [Box<[f32]>; 3],
    pub(crate) lo: Box<[f32]>,
    pub(crate) hi: Box<[f32]>,
}

impl FaceLanes {
    fn of(faces: &[Face]) -> Self {
        let padded = faces.len().next_multiple_of(LANES);
        // A slab across no direction, which holds everything: its normal is zero, and it reaches
        // from minus infinity to infinity, either way round.
        let none = Face {
            normal: Vec3::ZERO,
            lo: f32::NEG_INFINITY,
            hi: f32::INFINITY,
            bend: 0.0,
        };
        let face = |i: usize| *faces.get(i).unwrap_or(&none);
        let lanes = |f: &dyn Fn(Face) -> f32| -> Box<[f32]> {
            (0..padded).map(|i| f(face(i))).collect()
        };
        Self {
            normal: [0, 1, 2].map(|k| lanes(&|face| face.normal[k])),
            lo: lanes(&|face| face.lo),
            hi: lanes(&|face| face.hi),
        }
    }
}

/// A polyhedron's edges, each once, by their first ends' x, y and z, and their vectors' to their
/// second ends, each padded to a multiple of [`LANES`] with the first edge's, so that a cast takes
/// them that many at a time, as [`span`] takes the vertices.
#[derive(Debug)]
pub(crate) struct Segments {
    pub(crate) from: [Box<[f32]>; 3],
    pub(crate) along: [Box<[f32]>; 3],
    /// One over the square of each one's length.
    pub(crate) inverse_length_squared: Box<[f32]>,
    /// How many edges it has, before the padding.
    pub(crate) count: usize,
}

impl Segments {
    /// The edges from `ends`, each a first end and a second.
    fn of(ends: &[[Vec3; 2]]) -> Self {
        let padded = ends.len().next_multiple_of(LANES);
        let edge = |i: usize| *ends.get(i).unwrap_or(&ends[0]);
        let lanes = |f: &dyn Fn([Vec3; 2]) -> f32| -> Box<[f32]> {
            (0..padded).map(|i| f(edge(i))).collect()
        };
        Self {
            from: [0, 1, 2].map(|k| lanes(&|[p, _]| p[k])),
            along: [0, 1, 2].map(|k| lanes(&|[p, q]| (q - p)[k])),
            inverse_length_squared: lanes(&|[p, q]| 1.0 / (q - p).length_squared()),
            count: ends.len(),
        }
    }

    /// Edge `k`: its first end, and the vector to its second.
    pub(crate) fn get(&self, k: usize) -> (Vec3, Vec3) {
        let [x, y, z] = &self.from;
        let [u, v, w] = &self.along;
        (Vec3::new(x[k], y[k], z[k]), Vec3::new(u[k], v[k], w[k]))
    }
}

/// A face's unit normal, either way round, and how far along it the polyhedron reaches, its
/// least and greatest: the second is the face's, if the normal points out of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Face {
    pub(crate) normal: Vec3,
    pub(crate) lo: f32,
    pub(crate) hi: f32,
    /// One less the cosine of the angle between its plane and the other face's plane nearest to
    /// parallel to it, either way round, or of [`NEAR`] if none is that near: how far a ball, or
    /// a capsule's segment, rounded by a radius and as far out from either, is from the other
    /// plane past that radius, times it, where they meet. A ball's and a capsule's casts look
    /// across the other only where that is within their tolerance (`touches_across_tied`).
    pub(crate) bend: f32,
}

/// The angle within which two faces' planes count as nearly parallel, for [`Face::bend`].
const NEAR: f64 = 1.0 / 16.0;

/// How many faces or edges a polyhedron's features compare with each other, pair by pair, before
/// they go by a hash, which costs more to build than it saves while they are few, as most
/// polyhedra's are: by a hash alone, a hull of 6 points on a sphere took 1.07 times as long.
const FEW: usize = 64;

/// Directions, each once, by the bits of their components, but for -0, which is 0, as `==` has
/// it: compared with each other while they are [`FEW`], and by a hash once there are more. By
/// comparison alone, a hull of 100,000 points on a sphere took 40 s, where it takes 14.6.
#[derive(Default)]
struct Directions {
    keys: Vec<[u32; 3]>,
    /// Each key's place in `keys`, once there are more than [`FEW`].
    index: HashMap<[u32; 3], usize>,
}

impl Directions {
    /// Where `v` is among them, or `None`, and then it is kept, as the last of them.
    fn find_or_keep(&mut self, v: Vec3) -> Option<usize> {
        let key = v.to_array().map(|x| if x == 0.0 { 0 } else { x.to_bits() });
        if self.keys.len() > FEW && self.index.is_empty() {
            self.index = (self.keys.iter().enumerate()).map(|(i, &k)| (k, i)).collect();
        }
        let found = if self.index.is_empty() {
            self.keys.iter().position(|&k| k == key)
        } else {
            self.index.get(&key).copied()
        };
        if found.is_none() {
            if !self.index.is_empty() {
                self.index.insert(key, self.keys.len());
            }
            self.keys.push(key);
        }
        found
    }
}

/// Each face's [`bend`](Face::bend): pair by pair while they are few, and otherwise by a grid of
/// the normals' directions, with cells as wide as [`NEAR`], so that a plane within that angle of a
/// face's, either way round, is in a cell next to the cell of its normal, or of its opposite.
fn bends(faces: &mut [Face]) {
    let wide = |v: Vec3| DVec3::new(v.x.into(), v.y.into(), v.z.into());
    let near = libm::cos(NEAR);
    // Pair by pair while they are few: every plane within `NEAR` is among them, as in the grid,
    // and any other is further than `NEAR`, so the bend is the same. A dot product costs less
    // than a cell's lookup, of which each face takes 54: by the grid alone, a hull of 100 points
    // on a sphere took 1.7 times as long, and of 6 points 2.1 times.
    if faces.len() <= 8 * FEW {
        let bends: Vec<f32> = (0..faces.len())
            .map(|i| {
                let n = wide(faces[i].normal);
                let most = (0..faces.len())
                    .filter(|&k| k != i)
                    .fold(near, |most, k| most.max(n.dot(wide(faces[k].normal)).abs()));
                (1.0 - most).max(0.0) as f32
            })
            .collect();
        for (face, bend) in faces.iter_mut().zip(bends) {
            face.bend = bend;
        }
        return;
    }
    let cell = |n: DVec3| {
        let c = (n / NEAR).floor();
        (c.x as i32, c.y as i32, c.z as i32)
    };
    let mut grid: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    for (i, face) in faces.iter().enumerate() {
        grid.entry(cell(wide(face.normal))).or_default().push(i);
    }
    // The cell and the 26 around it.
    let around = |(x, y, z): (i32, i32, i32)| {
        let step = [-1, 0, 1];
        let row = move |i, j| step.map(|k| (x + i, y + j, z + k));
        step.into_iter().flat_map(move |i| step.into_iter().flat_map(move |j| row(i, j)))
    };
    let bends: Vec<f32> = (faces.iter().enumerate())
        .map(|(i, face)| {
            let n = wide(face.normal);
            let mut most = near;
            for c in [cell(n), cell(-n)] {
                for c in around(c) {
                    for &k in grid.get(&c).into_iter().flatten() {
                        if k != i {
                            most = most.max(n.dot(wide(faces[k].normal)).abs());
                        }
                    }
                }
            }
            (1.0 - most).max(0.0) as f32
        })
        .collect();
    for (face, bend) in faces.iter_mut().zip(bends) {
        face.bend = bend;
    }
}

/// An edge's unit direction, either way round, and the unit normals of the faces on either side of
/// it: where they meet the edge, as an arc of the great circle square on to it. Zeros where several
/// edges are parallel, as a box's are, as if the arc were the whole circle.
///
/// Two shapes' edges make a face of the set of the moves that put one onto the other only where
/// their arcs cross, or one crosses the other's opposite (Gregorius, "The Separating Axis Test
/// between Convex Polyhedra", GDC 2013), so only those edges' cross product is an axis: see
/// [`crosses`](Edge::crosses).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Edge {
    pub(crate) dir: Vec3,
    pub(crate) arc: [Vec3; 2],
}

impl Edge {
    /// Whether the edges along `self.dir` and `dir`, whose arcs are `self.arc` and `arc`, make a
    /// face of the set of the moves that put one shape onto the other, either way round: whether
    /// each arc meets the great circle of the other's, at the same point or at opposite ones. An
    /// arc meets a great circle where its ends are on either side of it, or on it.
    #[inline]
    pub(crate) fn crosses(&self, dir: Vec3, arc: [Vec3; 2]) -> bool {
        let [n1, n2] = arc;
        self.meets(dir) && n1.dot(self.dir) * n2.dot(self.dir) <= 0.0
    }

    /// [`crosses`](Self::crosses) for an edge along `dir` whose arc is the whole circle: whether
    /// this one's arc meets the great circle square on to `dir`.
    #[inline]
    pub(crate) fn meets(&self, dir: Vec3) -> bool {
        let [m1, m2] = self.arc;
        m1.dot(dir) * m2.dot(dir) <= 0.0
    }
}

impl Features {
    /// The features of the polyhedron of `vertices`, the points at `points`' indices in `hull`.
    fn of(points: &[Vec3], vertices: &[Vec3], hull: &hull::Hull) -> Option<Self> {
        if hull.normals.is_empty() {
            return None;
        }
        let narrow = |v: DVec3| Vec3::new(v.x as f32, v.y as f32, v.z as f32);
        // The way round of a direction with its first component that isn't 0 positive, so that
        // a direction and its opposite are the same.
        let canonical = |v: Vec3| {
            let first = if v.x != 0.0 {
                v.x
            } else if v.y != 0.0 {
                v.y
            } else {
                v.z
            };
            if first < 0.0 { -v } else { v }
        };
        let padded = vertices.len().next_multiple_of(LANES);
        let coordinate = |k: usize| -> Box<[f32]> {
            (0..padded)
                .map(|i| vertices.get(i).unwrap_or(&vertices[0])[k])
                .collect()
        };
        let (xs, ys, zs) = (coordinate(0), coordinate(1), coordinate(2));
        let mut faces: Vec<Face> = Vec::new();
        let mut planes = Directions::default();
        for &n in &hull.normals {
            let normal = canonical(narrow(n).normalize());
            if planes.find_or_keep(normal).is_some() {
                continue;
            }
            let (lo, hi) = span(&xs, &ys, &zs, normal);
            faces.push(Face {
                normal,
                lo,
                hi,
                bend: 0.0,
            });
        }
        bends(&mut faces);
        let ends: Vec<_> = (hull.edges.iter()).map(|&[p, q, ..]| [points[p], points[q]]).collect();
        let mut edges: Vec<Edge> = Vec::new();
        let mut lines = Directions::default();
        for &[p, q, left, right] in &hull.edges {
            let wide = |v: Vec3| DVec3::new(v.x.into(), v.y.into(), v.z.into());
            let dir = canonical(narrow((wide(points[q]) - wide(points[p])).normalize()));
            if let Some(i) = lines.find_or_keep(dir) {
                edges[i].arc = [Vec3::ZERO; 2];
                continue;
            }
            let arc = [left, right].map(|f| narrow(hull.normals[f]).normalize());
            edges.push(Edge { dir, arc });
        }
        let (min, max) = (vertices.iter()).fold((vertices[0], vertices[0]), |(lo, hi), &v| {
            (lo.min(v), hi.max(v))
        });
        Some(Self {
            xs,
            ys,
            zs,
            count: vertices.len(),
            face_lanes: FaceLanes::of(&faces),
            faces: faces.into(),
            edges: edges.into(),
            segments: Segments::of(&ends),
            size: (max - min).max_element(),
        })
    }

    /// Its vertex `i`.
    pub(crate) fn vertex(&self, i: usize) -> Vec3 {
        Vec3::new(self.xs[i], self.ys[i], self.zs[i])
    }

    /// The least and the greatest of its vertices' dot products with `axis`: how far it reaches
    /// along it, times its length, in its own frame.
    #[inline]
    pub(crate) fn span(&self, axis: Vec3) -> (f32, f32) {
        span(&self.xs, &self.ys, &self.zs, axis)
    }
}

/// The least and the greatest dot product with `axis` of the points whose coordinates are `xs`,
/// `ys` and `zs`, of a length that is a multiple of [`LANES`]: worked out [`LANES`] points at a
/// time, so that the compiler can keep each lane in a vector register.
#[inline]
pub(crate) fn span(xs: &[f32], ys: &[f32], zs: &[f32], axis: Vec3) -> (f32, f32) {
    let mut lo = [f32::INFINITY; LANES];
    let mut hi = [f32::NEG_INFINITY; LANES];
    let chunks = <[f32]>::as_chunks::<LANES>;
    for ((x, y), z) in (chunks(xs).0.iter()).zip(chunks(ys).0).zip(chunks(zs).0) {
        for k in 0..LANES {
            let d = x[k] * axis.x + y[k] * axis.y + z[k] * axis.z;
            lo[k] = if d < lo[k] { d } else { lo[k] };
            hi[k] = if d > hi[k] { d } else { hi[k] };
        }
    }
    let lo = lo.into_iter().fold(f32::INFINITY, f32::min);
    let hi = hi.into_iter().fold(f32::NEG_INFINITY, f32::max);
    (lo, hi)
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
        let vertices: Arc<[Vec3]> = if hull.vertices.is_empty() {
            return Self::default();
        } else if hull.vertices.len() == points.len() {
            points.clone()
        } else {
            hull.vertices.iter().map(|&i| points[i]).collect()
        };
        let features = Features::of(&points, &vertices, &hull).map(Arc::new);
        Self {
            vertices,
            volume: hull.volume as f32,
            features,
        }
    }

    /// What the separating axis test takes of it: `None` if it is flat.
    pub(crate) fn features(&self) -> Option<&Features> {
        self.features.as_deref()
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
    const CAPSULE: Flag = Flag(false);
    const CURVED: Flag = Flag(false);
    const CYLINDER: Flag = Flag(false);
    const OWN: Flag = Flag(false);
}

#[cfg(test)]
mod tests;
