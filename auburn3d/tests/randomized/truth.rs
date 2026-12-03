//! Exact ground truth, computed in f64 without the library: no support functions, no GJK.
//!
//! Spheres (and points, as spheres of radius 0), oriented boxes and segments have closed forms:
//! sphere against sphere by the distance between centres, sphere against box in the box's
//! frame, sphere against segment by the distance from the segment, segment against segment by
//! the distance between them, and box against box or segment by the separating axis theorem, on
//! 15 axes and on 6. The last is exact for overlap depth and for whether they overlap; for
//! separated shapes it gives no more than the distance, which keeps "too close to call"
//! conservative.

use glam::{DVec2, DVec3};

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
    /// From `a` to `b`.
    Segment {
        a: DVec3,
        b: DVec3,
    },
}

/// Two shapes, ready to answer depth and sweep questions about moving the first one.
pub struct Truth {
    a: Geometry,
    b: Geometry,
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
            Geometry::Segment { a, b } => 0.5 * (*a + *b),
        }
    }

    fn reach(&self) -> f64 {
        match self {
            Geometry::Sphere { radius, .. } => *radius,
            Geometry::Box { half, .. } => DVec3::from(*half).length(),
            Geometry::Segment { a, b } => 0.5 * (*b - *a).length(),
        }
    }

    /// How far it reaches along the unit vector `n` from its centre.
    fn reach_along(&self, n: DVec3) -> f64 {
        match self {
            Geometry::Sphere { radius, .. } => *radius,
            Geometry::Box { axes, half, .. } => {
                (0..3).map(|i| half[i] * axes[i].dot(n).abs()).sum()
            }
            Geometry::Segment { a, b } => 0.5 * (*b - *a).dot(n).abs(),
        }
    }

    /// The same shape, translated by `offset`.
    pub fn shifted(&self, offset: DVec3) -> Self {
        let mut shape = self.clone();
        match &mut shape {
            Geometry::Sphere { center, .. } | Geometry::Box { center, .. } => *center += offset,
            Geometry::Segment { a, b } => {
                *a += offset;
                *b += offset;
            }
        }
        shape
    }

    /// The point of its core nearest to `x`: a sphere's centre, or a box's or a segment's
    /// nearest point.
    fn nearest_on_core(&self, x: DVec3) -> DVec3 {
        match self {
            Geometry::Sphere { center, .. } => *center,
            Geometry::Box { center, axes, half } => {
                let d = x - *center;
                (0..3).fold(*center, |q, i| {
                    q + axes[i] * d.dot(axes[i]).clamp(-half[i], half[i])
                })
            }
            Geometry::Segment { a, b } => nearest_on_segment(x, *a, *b),
        }
    }
}

/// How far `p` is inside `shape`: negative outside it.
pub fn depth_of(p: DVec3, shape: &Geometry) -> f64 {
    match shape {
        Geometry::Sphere { center, radius } => radius - (p - *center).length(),
        Geometry::Box { center, axes, half } => -box_distance(p, *center, axes, half),
        Geometry::Segment { a, b } => -(p - nearest_on_segment(p, *a, *b)).length(),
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
        // From `b`'s centre out towards `a`'s core by its radius.
        (_, Geometry::Sphere { center, radius }) => {
            let towards = a.nearest_on_core(*center) - *center;
            Some(*center + towards.normalize_or_zero() * *radius)
        }
        (Geometry::Sphere { center, .. }, _) => Some(b.nearest_on_core(*center)),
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

impl Truth {
    pub fn new(a: &Geometry, b: &Geometry) -> Self {
        Self {
            a: a.clone(),
            b: b.clone(),
        }
    }

    /// Signed depth after translating the first shape by `offset`.
    pub fn depth(&self, offset: DVec3) -> f64 {
        use Geometry::{Box, Segment, Sphere};
        match (&self.a, &self.b) {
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
            (Sphere { center, radius }, Segment { .. }) => {
                depth_of(*center + offset, &self.b) + radius
            }
            (Segment { .. }, Sphere { center, radius }) => {
                depth_of(*center - offset, &self.a) + radius
            }
            (Segment { a, b }, Box { center, axes, half }) => {
                segment_box_depth((*a + offset, *b + offset), (*center, axes, half))
            }
            (Box { center, axes, half }, Segment { a, b }) => {
                segment_box_depth((*a - offset, *b - offset), (*center, axes, half))
            }
            (Segment { a: p, b: q }, Segment { a: r, b: s }) => {
                -segment_distance((*p + offset, *q + offset), (*r, *s))
            }
        }
    }

    /// How far apart the plane across the unit vector `n` keeps the shapes, once the first is
    /// translated by `offset`: negative if it can't, by as much as the plane cuts into them.
    /// The first shape is on the side `n` points to.
    pub fn gap(&self, n: DVec3, offset: DVec3) -> f64 {
        let least_a = (self.a.center() + offset).dot(n) - self.a.reach_along(n);
        let most_b = self.b.center().dot(n) + self.b.reach_along(n);
        least_a - most_b
    }

    /// Moves the first shape with velocity `vel` over all of time.
    ///
    /// The depth is concave in time, so a ternary search finds the deepest point and two
    /// bisections find where the depth crosses zero on either side of it.
    pub fn sweep(&self, vel: DVec3) -> Sweep {
        if let (Geometry::Segment { a: p, b: q }, Geometry::Segment { a: r, b: s }) =
            (&self.a, &self.b)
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
        let pole = Geometry::Segment {
            a: DVec3::new(2.0, -1.0, 0.0),
            b: DVec3::new(2.0, 1.0, 0.0),
        };
        let rod = Geometry::Segment {
            a: DVec3::new(5.0, 0.5, -1.0),
            b: DVec3::new(5.0, 0.5, 1.0),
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
        // A box 2 wide centred at the origin, and the pole: 1 apart along x.
        let t = Truth::new(&pole, &cube(DVec3::ZERO, 1.0));
        assert!((t.depth(DVec3::ZERO) + 1.0).abs() < 1e-12);
        let ball = Geometry::Sphere {
            center: DVec3::new(2.5, 1.0, 0.0),
            radius: 1.0,
        };
        assert!((Truth::new(&ball, &pole).depth(DVec3::ZERO) - 0.5).abs() < 1e-12);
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
