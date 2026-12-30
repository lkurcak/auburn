use super::{Poly3d, hull};
use crate::prelude::Box3d;
use crate::{DVec3, Quat, Vec3};

/// xorshift64*, for clouds of points that are the same on every run.
struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    fn in_ball(&mut self) -> Vec3 {
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            if (0.01..=1.0).contains(&v.length_squared()) {
                return v;
            }
        }
    }

    fn rotation(&mut self) -> Quat {
        let v = self.in_ball();
        Quat::from_axis_angle(v.normalize(), self.range(0.0, 6.0))
    }

    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.unit() * (i + 1) as f32) as usize;
            v.swap(i, j.min(i));
        }
    }
}

const CUBE: [Vec3; 8] = [
    Vec3::new(-1.0, -1.0, -1.0),
    Vec3::new(1.0, -1.0, -1.0),
    Vec3::new(-1.0, 1.0, -1.0),
    Vec3::new(1.0, 1.0, -1.0),
    Vec3::new(-1.0, -1.0, 1.0),
    Vec3::new(1.0, -1.0, 1.0),
    Vec3::new(-1.0, 1.0, 1.0),
    Vec3::new(1.0, 1.0, 1.0),
];

/// The points of the grid of `n` by `n` by `n` from -1 to 1, the cube's corners among them.
fn grid(n: usize) -> Vec<Vec3> {
    let at = |i: usize| -1.0 + 2.0 * i as f32 / (n - 1) as f32;
    (0..n * n * n)
        .map(|i| Vec3::new(at(i % n), at(i / n % n), at(i / n / n)))
        .collect()
}

#[test]
fn no_points_is_a_point_at_the_origin() {
    let poly = Poly3d::new(Vec::new());
    assert_eq!(poly.vertices(), [Vec3::ZERO]);
    assert_eq!(poly.volume(), 0.0);
    assert_eq!(Poly3d::default().vertices(), [Vec3::ZERO]);
}

#[test]
fn one_point_however_many_times() {
    let p = Vec3::new(1.0, -2.0, 3.0);
    assert_eq!(Poly3d::new([p]).vertices(), [p]);
    assert_eq!(Poly3d::new([p, p, p]).vertices(), [p]);
}

#[test]
fn points_on_a_line_are_a_segment() {
    let points = [0.5, -1.0, 0.0, 3.0, 2.0].map(|t| Vec3::new(1.0, 2.0, 3.0) * t);
    let poly = Poly3d::new(points);
    assert_eq!(poly.vertices(), [points[1], points[3]]);
    assert_eq!(poly.volume(), 0.0);
}

#[test]
fn points_in_a_plane_are_a_polygon() {
    // A square tile turned off the axes, with a point in its middle and one on each side.
    let turn = Quat::from_rotation_x(0.3) * Quat::from_rotation_y(0.7);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let others = [(0.0, 0.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.5), (0.25, 1.0)];
    let mut points: Vec<Vec3> = Vec::new();
    for (i, &(x, z)) in corners.iter().enumerate() {
        points.push(turn * Vec3::new(x, 0.0, z));
        points.push(turn * Vec3::new(others[i].0, 0.0, others[i].1));
    }
    let poly = Poly3d::new(points.clone());
    assert_eq!(poly.vertices(), [points[0], points[2], points[4], points[6]]);
    assert_eq!(poly.volume(), 0.0);
}

#[test]
fn a_cube_with_points_inside_and_on_it() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    // Every point of the grid is inside, or in a face, or on an edge, but for the corners.
    let mut points = grid(5);
    rng.shuffle(&mut points);
    let poly = Poly3d::new(points.clone());
    let corners: Vec<Vec3> = points.iter().copied().filter(|p| CUBE.contains(p)).collect();
    assert_eq!(poly.vertices(), corners);
    assert_eq!(poly.volume(), 8.0);
}

#[test]
fn a_turned_grid_keeps_its_corners() {
    // Turned, the points in a face are in it only within a rounding of each, as are those on an
    // edge: they are placed in f64, and rounded to f32 once.
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    for _ in 0..200 {
        let turn = rng.rotation();
        let scale = Vec3::new(rng.range(0.1, 3.0), rng.range(0.1, 3.0), rng.range(0.1, 3.0));
        let shift = Vec3::new(rng.range(-5.0, 5.0), rng.range(-5.0, 5.0), rng.range(-5.0, 5.0));
        let wide = |v: Vec3| DVec3::new(f64::from(v.x), f64::from(v.y), f64::from(v.z));
        let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| wide(turn * axis));
        let place = |p: Vec3| {
            let p = wide(scale * p);
            (axes[0] * p.x + axes[1] * p.y + axes[2] * p.z + wide(shift)).as_vec3()
        };
        let mut points: Vec<Vec3> = grid(4).into_iter().map(place).collect();
        rng.shuffle(&mut points);
        let poly = Poly3d::new(points);
        let corners = CUBE.map(place);
        assert_eq!(poly.vertices().len(), 8, "{:?}", poly.vertices());
        assert!(poly.vertices().iter().all(|p| corners.contains(p)));
        let volume = 8.0 * scale.x * scale.y * scale.z;
        assert!((poly.volume() - volume).abs() < 1e-5 * volume, "{}", poly.volume());
    }
}

#[test]
fn a_box_is_its_corners() {
    let poly = Poly3d::from(Box3d::new(Vec3::new(1.0, 2.0, 3.0)));
    assert_eq!(poly.vertices(), CUBE.map(|p| p * Vec3::new(1.0, 2.0, 3.0)));
    assert_eq!(poly.volume(), 48.0);
}

#[test]
fn thin_and_flat() {
    let plank = |thickness: f32| CUBE.map(|p| p * Vec3::new(1.0, 1.0, 0.5 * thickness));
    // As thin as 1e-5 of its size, it is a polyhedron.
    let poly = Poly3d::new(plank(1e-5));
    assert_eq!(poly.vertices(), plank(1e-5));
    assert!((poly.volume() - 4e-5).abs() < 1e-10);
    // Within a rounding of a plane, it is flat: a square, one of each corner and the one across.
    let poly = Poly3d::new(plank(1e-8));
    assert_eq!(poly.vertices().len(), 4);
    assert_eq!(poly.volume(), 0.0);
}

#[test]
fn points_on_a_sphere_are_all_vertices() {
    let mut rng = Rng(0xdead_beef_cafe_f00d);
    let points: Vec<Vec3> = (0..500).map(|_| rng.in_ball().normalize()).collect();
    let poly = Poly3d::new(points.clone());
    assert_eq!(poly.vertices(), points);
    let ball = 4.0 / 3.0 * std::f32::consts::PI;
    assert!(poly.volume() < ball && poly.volume() > 0.97 * ball, "{}", poly.volume());
    // Each face a triangle, and none parallel to another, by a hash of their directions, as
    // there are more than `FEW`: none is lost.
    let f = check_features(&poly);
    assert_eq!((f.faces.len(), f.edges.len()), (2 * 500 - 4, 3 * 500 - 6));
}

/// The hull of `p`, by brute force: the planes of every triangle of them that has them all on
/// one side, which for points in general position are its faces, each by its unit normal out of
/// it and how far along it it is, and their vertices.
fn brute_force(p: &[DVec3]) -> (Vec<usize>, Vec<(DVec3, f64)>) {
    let n = p.len();
    let mut vertex = vec![false; n];
    let mut planes = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let normal = (p[j] - p[i]).cross(p[k] - p[i]).normalize();
                let beyond: Vec<f64> = (0..n)
                    .filter(|&l| l != i && l != j && l != k)
                    .map(|l| (p[l] - p[i]).dot(normal))
                    .collect();
                let sign = if beyond.iter().all(|&s| s <= 0.0) {
                    1.0
                } else if beyond.iter().all(|&s| s >= 0.0) {
                    -1.0
                } else {
                    continue;
                };
                for v in [i, j, k] {
                    vertex[v] = true;
                }
                planes.push((sign * normal, sign * normal.dot(p[i])));
            }
        }
    }
    ((0..n).filter(|&i| vertex[i]).collect(), planes)
}

#[test]
fn random_clouds_by_brute_force() {
    let mut rng = Rng(0x0123_4567_89ab_cdef);
    let wide = |v: Vec3| DVec3::new(f64::from(v.x), f64::from(v.y), f64::from(v.z));
    for case in 0..200 {
        let n = 4 + case % 30;
        let stretch = Vec3::new(rng.range(0.1, 2.0), rng.range(0.1, 2.0), rng.range(0.1, 2.0));
        let shift = Vec3::new(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0), rng.range(-3.0, 3.0));
        let points: Vec<Vec3> = (0..n).map(|_| rng.in_ball() * stretch + shift).collect();
        let hull = hull::of(&points);
        let p: Vec<DVec3> = points.iter().map(|&v| wide(v)).collect();
        let (vertices, _) = brute_force(&p);
        // Every vertex is a corner, and a corner left out is within a rounding of the rest.
        assert!(hull.vertices.iter().all(|v| vertices.contains(v)), "{points:?}");
        let kept: Vec<DVec3> = hull.vertices.iter().map(|&v| p[v]).collect();
        let (_, planes) = brute_force(&kept);
        let largest = points.iter().map(|v| v.abs().max_element()).fold(0.0, f32::max);
        let eps = 16.0 * f64::from(f32::EPSILON * largest);
        for v in vertices.iter().filter(|v| !hull.vertices.contains(v)) {
            let beyond = (planes.iter())
                .map(|&(normal, d)| normal.dot(p[*v]) - d)
                .fold(f64::NEG_INFINITY, f64::max);
            assert!(beyond <= eps, "{v} is {beyond:e} out of {points:?}");
        }
        assert!(hull.volume > 0.0);
    }
}

/// Clouds with many points in a plane or on a line, or very close together, which break a hull
/// whose topology rests on rounded tests: its vertices are their own hull.
#[test]
fn degenerate_clouds() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    for case in 0..2000 {
        let n = 4 + case % 60;
        let turn = rng.rotation();
        let shift = 50.0 * Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        let mut points: Vec<Vec3> = (0..n)
            .map(|_| {
                let p = match case % 5 {
                    // Snapped to a coarse grid.
                    0 => (rng.in_ball() * 2.0).round() * 0.5,
                    // On a few circles of a cylinder.
                    1 => {
                        let a = (rng.unit() * 8.0).floor() * 0.785;
                        Vec3::new(libm::cosf(a), (rng.unit() * 3.0).floor(), libm::sinf(a))
                    }
                    // In a slab a millionth as thick as it is wide.
                    2 => rng.in_ball() * Vec3::new(1.0, 1.0, 1e-6),
                    // On a sphere, which is small this far from the origin.
                    3 => rng.in_ball().normalize(),
                    _ => rng.in_ball(),
                };
                turn * p + shift
            })
            .collect();
        // Some of them twice.
        let copies: Vec<Vec3> = points.iter().step_by(3).copied().collect();
        points.extend(copies);
        let hull = hull::of(&points);
        let vertices: Vec<Vec3> = hull.vertices.iter().map(|&i| points[i]).collect();
        let again = hull::of(&vertices);
        assert_eq!(again.vertices.len(), vertices.len(), "{case}: {points:?}");
        assert!(hull.volume >= 0.0, "{case}: {points:?}");
    }
}

/// Checks what the separating axis test takes of `poly`: each face's normal is of unit length,
/// each once, either way round, with every vertex in its span, and the span's ends vertices'; each
/// edge's direction too, square on to its arc's ends, or with an arc of zeros.
fn check_features(poly: &Poly3d) -> &super::Features {
    let f = poly.features().expect("a polyhedron with volume has features");
    assert_eq!(f.count, poly.vertices().len());
    assert_eq!(f.xs.len() % super::LANES, 0);
    let dots = |axis: Vec3| poly.vertices().iter().map(move |v| v.dot(axis));
    for (i, face) in f.faces.iter().enumerate() {
        assert!((face.normal.length() - 1.0).abs() < 1e-6, "{face:?}");
        let n = face.normal;
        assert!(f.faces[..i].iter().all(|g| g.normal != n && g.normal != -n), "{face:?} twice");
        assert_eq!(face.lo, dots(n).fold(f32::INFINITY, f32::min));
        assert_eq!(face.hi, dots(n).fold(f32::NEG_INFINITY, f32::max));
        assert_eq!(f.span(n), (face.lo, face.hi));
    }
    for (i, edge) in f.edges.iter().enumerate() {
        assert!((edge.dir.length() - 1.0).abs() < 1e-6, "{edge:?}");
        let d = edge.dir;
        assert!(f.edges[..i].iter().all(|e| e.dir != d && e.dir != -d), "{edge:?} twice");
        for n in edge.arc {
            assert!(n == Vec3::ZERO || n.dot(d).abs() < 1e-5, "{edge:?}");
        }
    }
    f
}

#[test]
fn a_cube_has_three_axes_of_faces_and_of_edges() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut points = grid(5);
    rng.shuffle(&mut points);
    let poly = Poly3d::new(points);
    let f = check_features(&poly);
    let mut normals: Vec<Vec3> = f.faces.iter().map(|face| face.normal).collect();
    normals.sort_by(|p, q| q.to_array().partial_cmp(&p.to_array()).unwrap());
    assert_eq!(normals, [Vec3::X, Vec3::Y, Vec3::Z]);
    assert!(f.faces.iter().all(|face| (face.lo, face.hi) == (-1.0, 1.0)));
    let mut dirs: Vec<Vec3> = f.edges.iter().map(|edge| edge.dir).collect();
    dirs.sort_by(|p, q| q.to_array().partial_cmp(&p.to_array()).unwrap());
    assert_eq!(dirs, [Vec3::X, Vec3::Y, Vec3::Z]);
    // Four edges along each, so the arc is the whole circle.
    assert!(f.edges.iter().all(|edge| edge.arc == [Vec3::ZERO; 2]));
    assert_eq!(f.size, 2.0);
}

#[test]
fn a_wedge_merges_its_rectangles() {
    // Rising along +x, as a ramp: three of its faces are rectangles, each two triangles of the
    // hull, and two are triangles in parallel planes.
    let ends = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)];
    let points: Vec<Vec3> = ends
        .iter()
        .flat_map(|&(x, y)| [-2.0, 2.0].map(|z| Vec3::new(x, y, z)))
        .collect();
    let poly = Poly3d::new(points);
    let f = check_features(&poly);
    let slope = Vec3::new(1.0, -1.0, 0.0).normalize();
    assert_eq!(f.faces.len(), 4, "{:?}", f.faces);
    for n in [Vec3::X, Vec3::Y, Vec3::Z, slope] {
        assert!(f.faces.iter().any(|face| face.normal.abs_diff_eq(n, 1e-7)), "{n}");
    }
    // Along z, and the triangles' three sides, each twice.
    assert_eq!(f.edges.len(), 4, "{:?}", f.edges);
    assert!(f.edges.iter().all(|edge| edge.arc == [Vec3::ZERO; 2]));
}

#[test]
fn a_tetrahedron_has_an_arc_for_each_edge() {
    let corners = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z];
    let poly = Poly3d::new(corners.to_vec());
    let f = check_features(&poly);
    assert_eq!((f.faces.len(), f.edges.len()), (4, 6));
    for edge in &f.edges {
        let [m, n] = edge.arc;
        // The normals of the two faces it is between, which are different faces.
        assert!(m != Vec3::ZERO && n != Vec3::ZERO && !m.abs_diff_eq(n, 1e-6), "{edge:?}");
    }
}

#[test]
fn features_of_random_clouds() {
    let mut rng = Rng(0x0123_4567_89ab_cdef);
    for _ in 0..200 {
        let n = 4 + (rng.unit() * 30.0) as usize;
        let turn = rng.rotation();
        let points: Vec<Vec3> = (0..n).map(|_| turn * rng.in_ball() * 3.0).collect();
        let poly = Poly3d::new(points);
        if poly.volume() > 0.0 {
            let f = check_features(&poly);
            // A face of three corners or more for each plane, and each edge between two of them.
            let v = poly.vertices().len();
            assert!(f.faces.len() <= 2 * v - 4 && f.edges.len() <= 3 * v - 6);
        }
    }
}

#[test]
fn a_turned_box_keeps_its_axes_within_a_rounding() {
    // Turned, its faces' normals and its edges' directions are found in f64, from the corners as
    // rounded to f32, so a face's and the one across's can differ by a rounding: at most 6 faces
    // and 12 edges, and as few as 3 and 3.
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    for _ in 0..200 {
        let turn = rng.rotation();
        let half = Vec3::new(rng.range(0.1, 3.0), rng.range(0.1, 3.0), rng.range(0.1, 3.0));
        let poly = Poly3d::new(CUBE.map(|p| turn * (p * half)).to_vec());
        let f = check_features(&poly);
        assert!((3..=6).contains(&f.faces.len()) && (3..=12).contains(&f.edges.len()));
    }
}

#[test]
fn directions_are_found_alike_by_comparison_and_by_a_hash() {
    let mut rng = Rng(0x0f1e_2d3c_4b5a_6978);
    let mut pool: Vec<Vec3> = (0..4 * super::FEW).map(|_| rng.in_ball().normalize()).collect();
    // 0 and -0 are one, as `==` has them.
    pool.extend([Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, -0.0, 0.0)]);
    let mut directions = super::Directions::default();
    let mut kept: Vec<Vec3> = Vec::new();
    for _ in 0..20 * super::FEW {
        let v = pool[((rng.unit() * pool.len() as f32) as usize).min(pool.len() - 1)];
        let expected = kept.iter().position(|&k| k == v);
        if expected.is_none() {
            kept.push(v);
        }
        assert_eq!(directions.find_or_keep(v), expected, "{v}");
    }
    assert!(kept.len() > super::FEW);
}

#[test]
fn bends_by_a_grid_are_those_pair_by_pair() {
    let mut rng = Rng(0x7a5c_e1d0_b3f2_8496);
    let face = |normal: Vec3| super::Face {
        normal,
        lo: 0.0,
        hi: 0.0,
        bend: 0.0,
    };
    // Past where the grid takes over, with some nearly parallel to others, either way round.
    let mut faces: Vec<_> = (0..16 * super::FEW).map(|_| face(rng.in_ball().normalize())).collect();
    for i in 0..2 * super::FEW {
        let near = faces[i].normal + rng.in_ball() * 1e-3;
        faces.push(face(if i % 2 == 0 { near } else { -near }.normalize()));
    }
    super::bends(&mut faces);
    let wide = |v: Vec3| DVec3::new(v.x.into(), v.y.into(), v.z.into());
    for (i, f) in faces.iter().enumerate() {
        let n = wide(f.normal);
        let most = (faces.iter().enumerate())
            .filter(|&(k, _)| k != i)
            .fold(libm::cos(super::NEAR), |most, (_, g)| most.max(n.dot(wide(g.normal)).abs()));
        assert_eq!(f.bend, (1.0 - most).max(0.0) as f32, "{f:?}");
    }
}
