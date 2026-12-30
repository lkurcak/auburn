//! The convex hull of a polyhedron's points: which of them are its vertices, and its volume.
//!
//! The points are snapped to a grid of integers, about the middle of their bounding box, up to
//! 2²⁵ from it where they spread most, finer than a rounding of their coordinates, and far finer
//! than how far from the hull a point counts as on it: on the grid, whether a point is beyond a
//! face is exact, as a determinant in `i128`, so the hull's surface is always convex, and the
//! faces a new point sees are always a disk.
//!
//! From a tetrahedron of four of the points, the hull takes in, one at a time, the point furthest
//! beyond one of its faces, as Quickhull does: each point outside is kept with the face it is
//! furthest beyond, and when that face goes, it is tested against the new faces alone. A point
//! within a rounding of the hull isn't taken in, but one taken in can end up within a rounding of
//! the corners taken in after it, as a point of a face does that is out of it only by the
//! rounding of its coordinates. So of the vertices, those exactly in a face or on an edge go, and
//! then, one at a time, each within a rounding of the hull of the corners around it. Points all
//! within a rounding of a plane make a polygon, by Andrew's monotone chain in that plane, of a
//! line a segment, and of a point that point.
//!
//! In a release build, 10,000 points in a ball take about 2 ms, and 10,000 on a sphere, every one
//! of them a vertex, 36 ms: a game builds its polyhedra as it loads them.

use crate::dynamics::between;
use crate::{DVec3, Vec3};
use std::collections::{HashMap, HashSet};

/// The convex hull of some points.
#[derive(Debug)]
pub(super) struct Hull {
    /// The indices of the points that are its vertices, in the order the points come in.
    pub(super) vertices: Vec<usize>,
    /// Its volume: 0 for a polygon, a segment or a point.
    pub(super) volume: f64,
    /// Its faces' outward unit normals, of the points as they are, each face once: the triangles
    /// of its surface that are in one plane, within `eps`, make one face. None for a hull with no
    /// volume.
    pub(super) normals: Vec<DVec3>,
    /// Its edges, each between two faces in different planes: the indices of the points at its
    /// ends, and of the faces on either side, in `normals`.
    pub(super) edges: Vec<[usize; 4]>,
}

/// The convex hull of `points`, which are finite: none for no points.
pub(super) fn of(points: &[Vec3]) -> Hull {
    let Some(&first) = points.first() else {
        return flat(Vec::new());
    };
    let (min, max) = points
        .iter()
        .fold((first, first), |(lo, hi), &q| (lo.min(q), hi.max(q)));
    let wide = |v: Vec3| DVec3::new(f64::from(v.x), f64::from(v.y), f64::from(v.z));
    let extent = wide(max) - wide(min);
    // How far from the hull a point counts as on it: as many roundings of the largest
    // coordinate as a point that a game turned and placed is off by, in f32.
    let eps = 16.0 * f64::from(f32::EPSILON) * f64::from(min.abs().max(max.abs()).max_element());
    if extent.max_element() <= eps {
        return flat(vec![0]);
    }
    let middle = 0.5 * (wide(min) + wide(max));
    let scale = libm::ldexp(1.0, 25 - libm::log2(0.5 * extent.max_element()).ceil() as i32);
    let q: Vec<[i64; 3]> = (points.iter())
        .map(|&p| ((wide(p) - middle) * scale).round().to_array().map(|c| c as i64))
        .collect();
    let x = q.iter().map(|c| DVec3::from(c.map(|c| c as f64))).collect();
    let grid = Grid {
        q,
        x,
        eps: eps * scale,
    };

    let all: Vec<usize> = (0..points.len()).collect();
    let hull = match grid.tetrahedron(&all) {
        Ok(tetrahedron) => grid.surface(&all, tetrahedron),
        Err(flat_hull) => return flat(flat_hull),
    };
    // The tetrahedra from the middle to each face, by their triple products, of the points as
    // they are, as the grid is coarse across a thin polyhedron.
    let six_times: f64 = hull
        .faces()
        .map(|face| {
            let [a, b, c] = face.v.map(|i| wide(points[i]) - middle);
            a.dot(b.cross(c))
        })
        .sum();
    let vertices = grid.corners(&hull);
    // The faces and the edges of the hull of the corners alone, the surface so far if it has no
    // other vertices.
    let on_surface: HashSet<usize> = hull.faces().flat_map(|face| face.v).collect();
    let surface = if on_surface.len() == vertices.len() {
        Some(hull)
    } else {
        (grid.tetrahedron(&vertices).ok()).map(|tetrahedron| grid.surface(&vertices, tetrahedron))
    };
    let from_middle: Vec<DVec3> = points.iter().map(|&p| wide(p) - middle).collect();
    let (normals, edges) = surface.map_or_else(Default::default, |surface| {
        grid.features(&surface, &from_middle)
    });
    Hull {
        vertices,
        volume: six_times / 6.0,
        normals,
        edges,
    }
}

/// A hull with no volume, of `vertices`.
fn flat(vertices: Vec<usize>) -> Hull {
    Hull {
        vertices,
        volume: 0.0,
        normals: Vec::new(),
        edges: Vec::new(),
    }
}

/// The points, snapped to the grid.
struct Grid {
    /// Each point, exactly.
    q: Vec<[i64; 3]>,
    /// Each point, as floats.
    x: Vec<DVec3>,
    /// How far from the hull a point counts as on it.
    eps: f64,
}

impl Grid {
    /// The determinant of `b - a`, `c - a` and `d - a`, exactly: positive if `d` is beyond the
    /// triangle `a`, `b`, `c`, counterclockwise seen from beyond it, and 0 if it is in its plane.
    fn orient(&self, [a, b, c]: [usize; 3], d: usize) -> i128 {
        let [a, b, c, d] = [a, b, c, d].map(|i| self.q[i]);
        let [u, v, w] = [b, c, d].map(|p| [0, 1, 2].map(|k| i128::from(p[k] - a[k])));
        u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0])
            + u[2] * (v[0] * w[1] - v[1] * w[0])
    }

    /// Of the points `among`, the one with the greatest `score`: the first, of several.
    fn furthest(&self, among: &[usize], score: impl Fn(DVec3) -> f64) -> usize {
        let mut best = (among[0], score(self.x[among[0]]));
        for &i in &among[1..] {
            let s = score(self.x[i]);
            if s > best.1 {
                best = (i, s);
            }
        }
        best.0
    }

    /// A tetrahedron of the points `among`: the two furthest apart along the axis they spread
    /// most along, the one furthest from the line through those, and from the plane through those
    /// three. Or if all of them are within `eps` of that line or that plane, the vertices of the
    /// segment or the polygon they make.
    fn tetrahedron(&self, among: &[usize]) -> Result<[usize; 4], Vec<usize>> {
        let (p, eps) = (&self.x, self.eps);
        let (min, max) = (among.iter()).fold((p[among[0]], p[among[0]]), |(lo, hi), &i| {
            (lo.min(p[i]), hi.max(p[i]))
        });
        let extent = max - min;
        let axis = if extent.x >= extent.y.max(extent.z) {
            DVec3::X
        } else if extent.y >= extent.z {
            DVec3::Y
        } else {
            DVec3::Z
        };
        let i0 = self.furthest(among, |x| -x.dot(axis));
        let i1 = self.furthest(among, |x| x.dot(axis));
        let line = p[i1] - p[i0];
        let off_line = |x: DVec3| (x - p[i0]).cross(line).length() / line.length();
        let i2 = self.furthest(among, off_line);
        if off_line(p[i2]) <= eps {
            let lo = self.furthest(among, |x| -x.dot(line));
            let hi = self.furthest(among, |x| x.dot(line));
            return Err(sorted(vec![lo, hi]));
        }
        let normal = line.cross(p[i2] - p[i0]).normalize();
        let off_plane = |x: DVec3| (x - p[i0]).dot(normal).abs();
        let i3 = self.furthest(among, off_plane);
        if off_plane(p[i3]) <= eps {
            return Err(polygon(p, among, p[i0], line, normal, eps));
        }
        Ok([i0, i1, i2, i3])
    }

    /// The hull of the points `among`, from `tetrahedron` of them: one at a time, the point
    /// furthest beyond a face, while that is further than `eps`.
    fn surface(&self, among: &[usize], tetrahedron: [usize; 4]) -> Surface {
        let [i0, i1, i2, i3] = tetrahedron;
        let mut hull = Surface::default();
        for (v, opposite) in [
            ([i0, i1, i2], i3),
            ([i0, i1, i3], i2),
            ([i0, i2, i3], i1),
            ([i1, i2, i3], i0),
        ] {
            let [a, b, c] = v;
            let outward = if self.orient(v, opposite) > 0 {
                [a, c, b]
            } else {
                v
            };
            hull.add(Face::new(self, outward));
        }
        // The points beyond each face, by its index, each beyond none further.
        let mut outside: Vec<Vec<usize>> = vec![Vec::new(); 4];
        for &i in among {
            if let Some(face) = hull.furthest_beyond(self, i, &[0, 1, 2, 3]) {
                outside[face].push(i);
            }
        }
        // The faces that may have points beyond them.
        let mut pending: Vec<usize> = vec![0, 1, 2, 3];
        while let Some(face) = pending.pop() {
            let Some(f) = &hull.faces[face] else {
                continue;
            };
            if outside[face].is_empty() {
                continue;
            }
            let next = self.furthest(&outside[face], |x| f.beyond(x));
            let (gone, new) = hull.take(self, next, face);
            outside.resize(hull.faces.len(), Vec::new());
            // A point beyond a face that went is beyond one of the new faces, or in the hull: the
            // new faces are the cone from `next` around the hull so far, and a point in the cone
            // is between `next` and the hull, in it, or past it, and so behind each face that
            // went, whose plane `next` is beyond and the hull behind.
            let orphans: Vec<usize> = (gone.iter())
                .flat_map(|&id| std::mem::take(&mut outside[id]))
                .collect();
            for orphan in orphans {
                if orphan != next
                    && let Some(face) = hull.furthest_beyond(self, orphan, &new)
                {
                    outside[face].push(orphan);
                }
            }
            pending.extend(new);
        }
        hull
    }

    /// The vertices of `hull` that are its corners, in order, but for those within `eps` of the
    /// hull of the rest.
    ///
    /// A corner has at least three edges between faces in different planes, as a vertex in a
    /// face has none and one on an edge two. Then each that stands out by no more than `eps` from
    /// one of its neighbors, along the normal of the faces around it, weighted by their angles at
    /// it, goes if it is within `eps` of the hull of the rest around it, one at a time: one that
    /// is stands out from its neighbors by no more than that, as the hull of the rest is theirs
    /// there.
    fn corners(&self, hull: &Surface) -> Vec<usize> {
        let p = &self.x;
        let mut fans: HashMap<usize, Fan> = HashMap::new();
        for face in hull.faces() {
            for k in 0..3 {
                let [v, a, b] = [0, 1, 2].map(|j| face.v[(k + j) % 3]);
                let other = hull.face(hull.across((v, a)));
                let c = (other.v.into_iter())
                    .find(|&c| c != v && c != a)
                    .expect("a triangle has three vertices");
                let fan = fans.entry(v).or_default();
                fan.folds += usize::from(self.orient([v, a, b], c) != 0);
                fan.normal += between(p[a] - p[v], p[b] - p[v]) * face.n;
                // Each neighbor is the next one counterclockwise of one face around it.
                fan.neighbors.push(a);
            }
        }
        let mut corners: Vec<usize> = (fans.iter())
            .filter(|(_, fan)| fan.folds >= 3)
            .map(|(&v, _)| v)
            .collect();
        corners.sort_unstable();
        let mut is_corner: HashSet<usize> = corners.iter().copied().collect();
        for &v in &corners {
            let fan = &fans[&v];
            let normal = fan.normal.normalize();
            if (fan.neighbors.iter()).all(|&u| normal.dot(p[u] - p[v]) < -self.eps) {
                continue;
            }
            if self.near_the_rest(v, &fans, &corners, &is_corner) {
                is_corner.remove(&v);
            }
        }
        corners.retain(|v| is_corner.contains(v));
        corners
    }

    /// The faces and the edges of `surface`, as [`Hull`] has them, of the points at `p`, from the
    /// middle of their box.
    ///
    /// Two triangles across an edge are in one plane if the corner of either across from it is
    /// within `eps` of the other's plane, and one face is all the triangles that are so, one to
    /// the next: a box's turned corners make 12 triangles, and 6 faces. A face's normal is the sum
    /// of its triangles' cross products, each twice its area along its normal.
    fn features(&self, surface: &Surface, p: &[DVec3]) -> (Vec<DVec3>, Vec<[usize; 4]>) {
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let mut parent: Vec<usize> = (0..surface.faces.len()).collect();
        let third = |id: usize, (a, b): (usize, usize)| {
            (surface.face(id).v.into_iter())
                .find(|&c| c != a && c != b)
                .expect("a triangle has three vertices")
        };
        for (id, face) in surface.faces.iter().enumerate() {
            let Some(face) = face else {
                continue;
            };
            for edge in face.edges() {
                let other = surface.across(edge);
                if face.beyond(self.x[third(other, edge)]).abs() <= self.eps {
                    let (r, s) = (root(&mut parent, id), root(&mut parent, other));
                    parent[r] = s;
                }
            }
        }
        let mut index: HashMap<usize, usize> = HashMap::new();
        let mut sums: Vec<DVec3> = Vec::new();
        let mut of_face = vec![usize::MAX; surface.faces.len()];
        for (id, face) in surface.faces.iter().enumerate() {
            let Some(face) = face else {
                continue;
            };
            let k = *index.entry(root(&mut parent, id)).or_insert_with(|| {
                sums.push(DVec3::ZERO);
                sums.len() - 1
            });
            of_face[id] = k;
            let [a, b, c] = face.v.map(|i| p[i]);
            sums[k] += (b - a).cross(c - a);
        }
        let mut edges = Vec::new();
        for (id, face) in surface.faces.iter().enumerate() {
            let Some(face) = face else {
                continue;
            };
            // Each edge once, from the face that has it from its lower end.
            for (a, b) in face.edges().into_iter().filter(|(a, b)| a < b) {
                let (left, right) = (of_face[id], of_face[surface.across((a, b))]);
                if left != right {
                    edges.push([a, b, left, right]);
                }
            }
        }
        (sums.into_iter().map(DVec3::normalize).collect(), edges)
    }

    /// Whether corner `v` is within `eps` of the hull of the other corners, of `corners` those
    /// that are left, by the hull of those within three edges of it, or of all of them, if those
    /// are flat. The hull of some of them is in the hull of all, so `v` is as near to that, or
    /// nearer.
    fn near_the_rest(
        &self,
        v: usize,
        fans: &HashMap<usize, Fan>,
        corners: &[usize],
        is_corner: &HashSet<usize>,
    ) -> bool {
        let mut around = vec![v];
        let mut is_around = HashSet::from([v]);
        let mut ring = 0..1;
        for _ in 0..3 {
            for k in ring.clone() {
                for &u in &fans[&around[k]].neighbors {
                    if is_around.insert(u) {
                        around.push(u);
                    }
                }
            }
            ring = ring.end..around.len();
        }
        let near = |rest: &[usize]| {
            let Ok(tetrahedron) = self.tetrahedron(rest) else {
                return None;
            };
            let x = self.x[v];
            // The point nearest to `v` is in a face it is beyond.
            let distance = (self.surface(rest, tetrahedron).faces())
                .filter(|face| face.beyond(x) > 0.0)
                .map(|face| (nearest_on_triangle(x, face.v.map(|i| self.x[i])) - x).length())
                .fold(f64::INFINITY, f64::min);
            Some(distance <= self.eps)
        };
        let rest: Vec<usize> = (around.into_iter())
            .filter(|&u| u != v && is_corner.contains(&u))
            .collect();
        near(&rest).unwrap_or_else(|| {
            let rest: Vec<usize> = (corners.iter().copied())
                .filter(|&u| u != v && is_corner.contains(&u))
                .collect();
            near(&rest).unwrap_or(false)
        })
    }
}

/// The faces around a vertex of the hull.
#[derive(Default)]
struct Fan {
    /// How many of its edges are between faces in different planes.
    folds: usize,
    /// The sum of the faces' normals, weighted by their angles at the vertex.
    normal: DVec3,
    /// The vertices across its edges.
    neighbors: Vec<usize>,
}

/// A triangle of the hull's surface: its vertices, by their indices, counterclockwise seen from
/// outside, and its plane, `n · x = d`, `n` of unit length and pointing out.
struct Face {
    v: [usize; 3],
    n: DVec3,
    d: f64,
}

impl Face {
    fn new(grid: &Grid, v: [usize; 3]) -> Self {
        let [a, b, c] = v.map(|i| grid.x[i]);
        let n = (b - a).cross(c - a).normalize();
        Self { v, n, d: n.dot(a) }
    }

    /// How far `x` is beyond its plane: negative behind it.
    fn beyond(&self, x: DVec3) -> f64 {
        self.n.dot(x) - self.d
    }

    /// Its edges, each from a vertex to the next, counterclockwise seen from outside.
    fn edges(&self) -> [(usize, usize); 3] {
        let [a, b, c] = self.v;
        [(a, b), (b, c), (c, a)]
    }
}

/// The hull's surface so far: its faces, with `None` where one was taken away, and which face
/// each edge, from one vertex to the next counterclockwise, belongs to.
#[derive(Default)]
struct Surface {
    faces: Vec<Option<Face>>,
    edges: HashMap<(usize, usize), usize>,
}

impl Surface {
    fn faces(&self) -> impl Iterator<Item = &Face> {
        self.faces.iter().flatten()
    }

    fn add(&mut self, face: Face) -> usize {
        let id = self.faces.len();
        for edge in face.edges() {
            self.edges.insert(edge, id);
        }
        self.faces.push(Some(face));
        id
    }

    fn face(&self, id: usize) -> &Face {
        self.faces[id]
            .as_ref()
            .expect("an edge belongs to a face that was taken away")
    }

    /// The face across `edge` of a face: the one that has it the other way round.
    fn across(&self, (a, b): (usize, usize)) -> usize {
        self.edges[&(b, a)]
    }

    /// Of `faces`, the one that point `i` is furthest beyond, the first of several, if that is
    /// further than `eps`.
    fn furthest_beyond(&self, grid: &Grid, i: usize, faces: &[usize]) -> Option<usize> {
        let mut best = None;
        let mut furthest = grid.eps;
        for &face in faces {
            let beyond = self.face(face).beyond(grid.x[i]);
            if beyond > furthest {
                (best, furthest) = (Some(face), beyond);
            }
        }
        best
    }

    /// Takes point `i` into the hull, which it is beyond face `from` of: the faces it is beyond
    /// go, and each edge around them is joined to it by a face. Gives the faces that went, and
    /// the new ones.
    ///
    /// The faces it is beyond, exactly, are a disk around `from`, so they are found from it,
    /// across their edges.
    fn take(&mut self, grid: &Grid, i: usize, from: usize) -> (Vec<usize>, Vec<usize>) {
        debug_assert!(grid.orient(self.face(from).v, i) > 0, "a point beyond a face sees it");
        let mut seen = vec![from];
        let mut is_seen: HashSet<usize> = HashSet::from([from]);
        let mut horizon = Vec::new();
        let mut k = 0;
        while let Some(&id) = seen.get(k) {
            k += 1;
            for edge in self.face(id).edges() {
                let other = self.across(edge);
                if is_seen.contains(&other) {
                    continue;
                }
                if grid.orient(self.face(other).v, i) > 0 {
                    is_seen.insert(other);
                    seen.push(other);
                } else {
                    horizon.push(edge);
                }
            }
        }
        // An edge found as the horizon before the face across it was seen isn't.
        horizon.retain(|&edge| !is_seen.contains(&self.across(edge)));
        for &id in &seen {
            let face = self.faces[id].take().expect("a face is seen once");
            for edge in face.edges() {
                self.edges.remove(&edge);
            }
        }
        let new = (horizon.into_iter())
            .map(|(a, b)| self.add(Face::new(grid, [a, b, i])))
            .collect();
        (seen, new)
    }
}

/// The point of the triangle `t` nearest to `x`.
fn nearest_on_triangle(x: DVec3, t: [DVec3; 3]) -> DVec3 {
    let [a, b, c] = t;
    let n = (b - a).cross(c - a);
    let edges = [(a, b), (b, c), (c, a)];
    let on_plane = x - n * ((x - a).dot(n) / n.length_squared());
    if (edges.iter()).all(|&(p, q)| (q - p).cross(on_plane - p).dot(n) >= 0.0) {
        return on_plane;
    }
    let on_edge = |(p, q): (DVec3, DVec3)| {
        let t = ((x - p).dot(q - p) / (q - p).length_squared()).clamp(0.0, 1.0);
        p + t * (q - p)
    };
    (edges.into_iter())
        .map(on_edge)
        .min_by(|p, q| p.distance_squared(x).total_cmp(&q.distance_squared(x)))
        .expect("a triangle has edges")
}

fn sorted(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v.dedup();
    v
}

/// The vertices of the convex polygon around the points `among`, which are within `eps` of the
/// plane through `origin` across the unit vector `normal`, along which `line` lies: by Andrew's
/// monotone chain, in that plane, leaving out a point within `eps` of the line between its
/// neighbors.
fn polygon(
    p: &[DVec3],
    among: &[usize],
    origin: DVec3,
    line: DVec3,
    normal: DVec3,
    eps: f64,
) -> Vec<usize> {
    let u = line.normalize();
    let w = normal.cross(u);
    let mut flat: Vec<(f64, f64, usize)> = (among.iter())
        .map(|&i| ((p[i] - origin).dot(u), (p[i] - origin).dot(w), i))
        .collect();
    flat.sort_by(|s, t| s.0.total_cmp(&t.0).then(s.1.total_cmp(&t.1)));
    // Whether `b` turns left from `o` through `a`, by more than `eps` at `a`.
    let left = |o: (f64, f64, usize), a: (f64, f64, usize), b: (f64, f64, usize)| {
        let (x, y) = (b.0 - o.0, b.1 - o.1);
        let turn = (a.0 - o.0) * y - (a.1 - o.1) * x;
        turn > eps * (x * x + y * y).sqrt()
    };
    let mut chain: Vec<(f64, f64, usize)> = Vec::with_capacity(flat.len() + 1);
    let backwards: Vec<(f64, f64, usize)> = flat.iter().rev().copied().collect();
    for pass in [&flat, &backwards] {
        let start = chain.len();
        for &b in pass {
            while chain.len() >= start + 2
                && !left(chain[chain.len() - 2], chain[chain.len() - 1], b)
            {
                chain.pop();
            }
            chain.push(b);
        }
        // The last of each half is the first of the other.
        chain.pop();
    }
    sorted(chain.into_iter().map(|(_, _, i)| i).collect())
}
