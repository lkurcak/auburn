//! Exact ground truth, computed in f64 without the library: no support functions, no GJK.
//!
//! Every shape is a convex vertex set in world space, inflated by a radius. The Minkowski
//! difference of two such shapes is the convex hull of all vertex differences, inflated by the
//! sum of the radii. That makes the signed depth exact: the penetration depth when positive,
//! minus the distance when negative.
//!
//! Two shapes with no inside, as two parallel walls of no width or a wall and a point, overlap no deeper
//! than a rounding, and go through each other at one moment, which is where the path crosses that hull, a
//! segment ([`flat_sweep`]).
//!
//! A ball or a capsule that an uneven scale stretches is inflated by an ellipse instead, which has no
//! such closed form, but in the frame where the ellipse is a circle, the other shape's vertices are
//! still vertices, and its radius an ellipse: so whether two overlap is as above, or how far a segment
//! is from an ellipse. How deep isn't, as lengths differ between the frames: it is the least that the
//! Minkowski difference reaches along any way, found by a search, each way's reach being exact
//! ([`Truth::least_reach`]). For separated shapes it gives no more than the distance, which keeps "too
//! close to call" conservative.

use glam::DVec2;

/// A shape in world space: the convex hull of `points`, inflated by `radius`, or by an ellipse.
#[derive(Clone, Debug)]
pub struct Geometry {
    pub points: Vec<DVec2>,
    /// 0 where it is inflated by an ellipse.
    pub radius: f64,
    /// What inflates a ball or a capsule that an uneven scale stretches.
    pub ellipse: Option<Ellipse>,
}

/// An ellipse about the origin: the unit circle, stretched.
#[derive(Clone, Copy, Debug)]
pub struct Ellipse {
    /// Unit vectors along its axes, square on to each other.
    axes: [DVec2; 2],
    /// How far it reaches along each.
    half: [f64; 2],
}

impl Ellipse {
    /// The unit circle, by the linear map that takes x and y to `p` and `q`. A turn of the circle before
    /// the map changes nothing, so it is turned until they are square on to each other, by Jacobi's
    /// rotation.
    pub fn new([p, q]: [DVec2; 2]) -> Self {
        let dot = p.dot(q);
        let columns = if dot == 0.0 {
            [p, q]
        } else {
            let zeta = (q.length_squared() - p.length_squared()) / (2.0 * dot);
            let tan = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
            let cos = 1.0 / (1.0 + tan * tan).sqrt();
            [(p - q * tan) * cos, (q + p * tan) * cos]
        };
        Self {
            axes: columns.map(DVec2::normalize),
            half: columns.map(DVec2::length),
        }
    }

    /// Where `v` is in the frame where it is the unit circle.
    fn unstretch(&self, v: DVec2) -> DVec2 {
        DVec2::from(std::array::from_fn(|i| v.dot(self.axes[i]) / self.half[i]))
    }

    /// Where `v`, in the frame where it is the unit circle, is.
    fn stretch(&self, v: DVec2) -> DVec2 {
        self.axes[0] * (self.half[0] * v.x) + self.axes[1] * (self.half[1] * v.y)
    }

    /// The least it reaches along any way.
    fn least(&self) -> f64 {
        self.half[0].min(self.half[1])
    }

    /// The most it reaches along any way.
    fn most(&self) -> f64 {
        self.half[0].max(self.half[1])
    }

    /// How far it reaches along the unit vector `n`.
    pub fn reach_along(&self, n: DVec2) -> f64 {
        DVec2::from(std::array::from_fn(|i| self.half[i] * self.axes[i].dot(n))).length()
    }

    /// Its point nearest to `x`: `x` itself if it is inside.
    ///
    /// The way from the nearest point to `x` goes along the normal there, by some `t` times the
    /// gradient, which puts the point at `h² y / (h² + t)` along each axis, for `y` of `x` and a half
    /// length `h`. It is on the rim at the one `t` above zero where the sum of the squares of
    /// `h y / (h² + t)` is 1. That sum falls ever slower as `t` grows, so Newton's method goes up to
    /// it from below, from where its larger term is 1.
    fn nearest(&self, x: DVec2) -> DVec2 {
        let (h, y) = (self.half, self.axes.map(|axis| x.dot(axis)));
        let terms =
            |t: f64| -> [f64; 2] { std::array::from_fn(|i| h[i] * y[i] / (h[i] * h[i] + t)) };
        if terms(0.0).iter().map(|q| q * q).sum::<f64>() <= 1.0 {
            return x;
        }
        let mut t = (0..2).fold(0.0, |t: f64, i| t.max(h[i] * y[i].abs() - h[i] * h[i]));
        for _ in 0..50 {
            let q = terms(t);
            let over = q.iter().map(|q| q * q).sum::<f64>() - 1.0;
            let slope: f64 = (0..2).map(|i| 2.0 * q[i] * q[i] / (h[i] * h[i] + t)).sum();
            let next = t + over / slope;
            if over <= 0.0 || next == t {
                break;
            }
            t = next;
        }
        let q = terms(t);
        self.axes[0] * (h[0] * q[0]) + self.axes[1] * (h[1] * q[1])
    }

    /// The point of the segment from `p` to `q` nearest to it: its distance from a point is convex
    /// along the segment, and grows as the way out of the nearest point to it goes along it.
    fn nearest_on_segment(&self, p: DVec2, q: DVec2) -> DVec2 {
        let e = q - p;
        let grows = |s: f64| {
            let x = p + e * s;
            (x - self.nearest(x)).dot(e)
        };
        if e == DVec2::ZERO || grows(0.0) >= 0.0 {
            return p;
        }
        if grows(1.0) <= 0.0 {
            return q;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..45 {
            let mid = 0.5 * (lo + hi);
            if grows(mid) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        p + e * (0.5 * (lo + hi))
    }

    /// How far it is from the segment from `p` to `q`: 0 if they meet.
    fn segment_distance(&self, p: DVec2, q: DVec2) -> f64 {
        let x = self.nearest_on_segment(p, q);
        (x - self.nearest(x)).length()
    }
}

impl Geometry {
    /// The convex hull of `points`, inflated by `radius`.
    pub fn new(points: Vec<DVec2>, radius: f64) -> Self {
        Self {
            points,
            radius,
            ellipse: None,
        }
    }

    /// The same shape, inflated by `ellipse`, in the frame where that is the unit circle: a ball or a
    /// capsule of radius 1.
    fn rounded(&self, ellipse: &Ellipse) -> Self {
        let points = self.points.iter().map(|&p| ellipse.unstretch(p));
        Self::new(points.collect(), 1.0)
    }

    /// The same shape in the frame where `ellipse` is the unit circle: one inflated by a radius is
    /// inflated by an ellipse there.
    fn in_frame_of(&self, ellipse: &Ellipse) -> Self {
        let columns = match &self.ellipse {
            Some(round) => Some([0, 1].map(|i| round.axes[i] * round.half[i])),
            None => (self.radius > 0.0).then(|| [DVec2::X, DVec2::Y].map(|e| e * self.radius)),
        };
        Self {
            points: self.points.iter().map(|&p| ellipse.unstretch(p)).collect(),
            radius: 0.0,
            ellipse: columns.map(|c| Ellipse::new(c.map(|v| ellipse.unstretch(v)))),
        }
    }

    /// The same shape, translated by `offset`.
    pub fn shifted(&self, offset: DVec2) -> Self {
        Self {
            points: self.points.iter().map(|&p| p + offset).collect(),
            ..*self
        }
    }

    /// The largest radius that a stretched shape curves by, across its shorter axis along its longer: 0
    /// if it isn't stretched.
    pub fn flattest(&self) -> f64 {
        self.ellipse
            .map_or(0.0, |ellipse| ellipse.most().powi(2) / ellipse.least())
    }

    /// Its point furthest along the unit vector `n`, but for a stretched shape's: any of them where there are
    /// several.
    pub fn support(&self, n: DVec2) -> DVec2 {
        let points = self.points.iter().copied();
        let furthest = points.max_by(|p, q| p.dot(n).total_cmp(&q.dot(n)));
        furthest.expect("a core has a corner") + n * self.radius
    }

    /// How far it is inflated along the unit vector `n`.
    pub fn round_along(&self, n: DVec2) -> f64 {
        self.radius + self.ellipse.map_or(0.0, |ellipse| ellipse.reach_along(n))
    }

    /// Its middle: the mean of its points.
    pub fn center(&self) -> DVec2 {
        self.points.iter().sum::<DVec2>() / self.points.len() as f64
    }

    /// The least and the greatest corner of the box around it, along the world's axes.
    pub fn bounds(&self) -> (DVec2, DVec2) {
        let first = self.points[0];
        let (min, max) =
            (self.points.iter()).fold((first, first), |(lo, hi), &p| (lo.min(p), hi.max(p)));
        let round = DVec2::new(self.round_along(DVec2::X), self.round_along(DVec2::Y));
        (min - round, max + round)
    }

    /// Its point nearest to `x`, outside it: out from its core's by its radius.
    pub fn nearest(&self, x: DVec2) -> DVec2 {
        let core = nearest_on_core(self, x);
        core + (x - core).normalize_or_zero() * self.radius
    }

    /// How far it reaches from its [`center`](Self::center).
    pub fn reach(&self) -> f64 {
        let center = self.center();
        let points = self.points.iter().map(|p| (*p - center).length());
        let round = self.ellipse.map_or(0.0, |e| e.half[0].max(e.half[1]));
        points.fold(0.0, f64::max) + self.radius + round
    }
}

/// Two shapes, ready to answer depth and sweep questions about moving the first one.
pub struct Truth {
    /// Counter-clockwise convex hull of the vertex differences `a - b`.
    hull: Vec<DVec2>,
    /// Outward unit normal of the edge from `hull[i]` to `hull[i + 1]`.
    normals: Vec<DVec2>,
    radius: f64,
    /// Bounds the Minkowski difference: no point of it is farther from the origin.
    extent: f64,
    /// What finds how deep they are if either is stretched.
    stretched: Option<Stretched>,
}

/// What [`Truth`] takes two shapes by where either is stretched.
struct Stretched {
    /// The ellipses that inflate the shapes.
    ellipses: Vec<Ellipse>,
    /// The frame where one of them is round, and the two in it, where neither of them is inflated by a
    /// radius as they are.
    frame: Option<(Ellipse, Box<Truth>)>,
    /// The least that a length of 1 in the frame can be out of it.
    least: f64,
    /// The most that it can be.
    most: f64,
    /// The radius there of the one that is round.
    radius: f64,
}

impl Stretched {
    /// `None` if neither shape is stretched.
    fn new(a: &Geometry, b: &Geometry) -> Option<Self> {
        let ellipses: Vec<Ellipse> = a.ellipse.into_iter().chain(b.ellipse).collect();
        let round = *ellipses.first()?;
        let frame = (a.radius + b.radius == 0.0).then(|| {
            let (a, b) = if a.ellipse.is_some() {
                (a.rounded(&round), b.in_frame_of(&round))
            } else {
                (a.in_frame_of(&round), b.rounded(&round))
            };
            (round, Box::new(Truth::new(&a, &b)))
        });
        Some(Self {
            ellipses,
            least: if frame.is_some() { round.least() } else { 1.0 },
            most: if frame.is_some() { round.most() } else { 1.0 },
            radius: if frame.is_some() {
                1.0
            } else {
                a.radius + b.radius
            },
            frame,
        })
    }
}

/// What happens when the first shape moves along a line, over all of time.
pub struct Sweep {
    /// The deepest overlap along the line; negative when the shapes never touch.
    pub max_depth: f64,
    /// When the shapes overlap, as `(entry, exit)`.
    pub overlap: Option<(f64, f64)>,
}

impl Truth {
    pub fn new(a: &Geometry, b: &Geometry) -> Self {
        let differences = a
            .points
            .iter()
            .flat_map(|&p| b.points.iter().map(move |&q| p - q))
            .collect();
        let hull = convex_hull(differences);
        let normals = (0..hull.len())
            .map(|i| {
                let edge = hull[(i + 1) % hull.len()] - hull[i];
                DVec2::new(edge.y, -edge.x).normalize_or_zero()
            })
            .collect();
        let stretched = Stretched::new(a, b);
        let round = (stretched.iter().flat_map(|s| &s.ellipses))
            .map(Ellipse::most)
            .sum::<f64>();
        let extent =
            hull.iter().map(|p| p.length()).fold(0.0, f64::max) + a.radius + b.radius + round;
        Self {
            hull,
            normals,
            radius: a.radius + b.radius,
            extent,
            stretched,
        }
    }

    /// Signed depth after translating the first shape by `offset`.
    pub fn depth(&self, offset: DVec2) -> f64 {
        if let Some(stretched) = &self.stretched {
            let depth = self.framed_depth(offset, stretched);
            return if depth > 0.0 {
                self.least_reach(offset)
            } else {
                depth * stretched.least
            };
        }
        self.radius - self.signed_distance(-offset)
    }

    /// [`depth`](Self::depth), or a bound of it that is on the same side of `limit`, which takes no
    /// search: a way out is as long in the frame where one of the two is round as out of it, but for
    /// how far that one is stretched, at least and at most.
    pub fn depth_or_bound(&self, offset: DVec2, limit: f64) -> f64 {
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
    fn framed_depth(&self, offset: DVec2, stretched: &Stretched) -> f64 {
        if let Some((round, truth)) = &stretched.frame {
            let offset = round.unstretch(offset);
            return match &truth.stretched {
                Some(stretched) => truth.framed_depth(offset, stretched),
                None => truth.depth(offset),
            };
        }
        // The one that isn't round inflates the hull by its ellipse, which is as far from `-offset` as
        // it is, about the origin, from the hull that `offset` moves.
        let &[ellipse] = stretched.ellipses.as_slice() else {
            unreachable!("neither shape is round in the frame");
        };
        let inside = self.hull.len() > 2 && self.signed_distance(-offset) <= 0.0;
        let distance = if inside {
            0.0
        } else {
            let (h, n) = (&self.hull, self.hull.len());
            (0..n)
                .map(|i| ellipse.segment_distance(h[i] + offset, h[(i + 1) % n] + offset))
                .fold(f64::INFINITY, f64::min)
        };
        self.radius - distance
    }

    /// How deep the shapes are in each other once the first is translated by `offset`: the least that
    /// their Minkowski difference reaches along any way: along the normal of a side of its hull, or by a
    /// golden-section search near each of 96 ways along which it reaches less than beside it.
    ///
    /// How far it reaches along a way is exact, by [`gap`](Self::gap), so a search can only take the
    /// shapes for deeper than they are, never for less deep.
    fn least_reach(&self, offset: DVec2) -> f64 {
        const WAYS: usize = 96;
        let step = std::f64::consts::TAU / WAYS as f64;
        let at = |angle: f64| -self.gap(DVec2::from_angle(angle), offset);
        let around: [f64; WAYS] = std::array::from_fn(|i| at(i as f64 * step));
        let ratio = 0.5 * (5f64.sqrt() - 1.0);
        // One point has no side, and a normal of zero.
        let mut least = (self.normals.iter().filter(|&&n| n != DVec2::ZERO))
            .map(|&n| -self.gap(n, offset))
            .fold(f64::INFINITY, f64::min);
        for i in 0..WAYS {
            let beside = around[(i + WAYS - 1) % WAYS].min(around[(i + 1) % WAYS]);
            if around[i] > beside {
                continue;
            }
            let (mut lo, mut hi) = ((i as f64 - 1.0) * step, (i as f64 + 1.0) * step);
            for _ in 0..45 {
                let [p, q] = [hi - ratio * (hi - lo), lo + ratio * (hi - lo)];
                if at(p) < at(q) {
                    hi = q;
                } else {
                    lo = p;
                }
            }
            least = least.min(at(0.5 * (lo + hi)));
        }
        least
    }

    /// How deep the shapes get in each other as the first goes from `offset` to `offset + path`: the
    /// depth is concave along it, so a golden-section search finds the deepest point.
    pub fn deepest_along(&self, offset: DVec2, path: DVec2) -> f64 {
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

    /// How far apart the line across the unit vector `n` keeps the shapes, once the first is
    /// translated by `offset`: negative if it can't, by as much as the line cuts into them.
    /// The first shape is on the side `n` points to.
    pub fn gap(&self, n: DVec2, offset: DVec2) -> f64 {
        // The least of `p.dot(n)` over the Minkowski difference, which the first shape's
        // translation adds to.
        let least = self
            .hull
            .iter()
            .map(|p| p.dot(n))
            .fold(f64::INFINITY, f64::min);
        let round = (self.stretched.iter().flat_map(|s| &s.ellipses))
            .map(|ellipse| ellipse.reach_along(n))
            .sum::<f64>();
        least - self.radius - round + offset.dot(n)
    }

    /// The shortest way out near the unit vector `n`, to within 1e-4 rad: the way along which the
    /// moves that put the first shape onto the second reach least, down from `n`, by steps across
    /// it that halve once none goes down.
    pub fn shortest_near(&self, n: DVec2) -> DVec2 {
        let reach = |n| -self.gap(n, DVec2::ZERO);
        let (mut shortest, mut least) = (n, reach(n));
        let mut step = 0.05;
        while step > 1e-4 {
            let across = shortest.perp();
            let ways = [across, -across];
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
        shortest
    }

    /// Signed distance from `x` to the hull; negative inside.
    fn signed_distance(&self, x: DVec2) -> f64 {
        let h = &self.hull;
        match h.len() {
            1 => (x - h[0]).length(),
            2 => segment_distance(x, h[0], h[1]),
            n => {
                let outside = (0..n)
                    .map(|i| self.normals[i].dot(x - h[i]))
                    .fold(f64::NEG_INFINITY, f64::max);
                if outside <= 0.0 {
                    outside
                } else {
                    (0..n)
                        .map(|i| segment_distance(x, h[i], h[(i + 1) % n]))
                        .fold(f64::INFINITY, f64::min)
                }
            }
        }
    }

    /// Moves the first shape with velocity `vel` over all of time.
    ///
    /// The depth is concave in time, so a ternary search finds the deepest point and two
    /// bisections find where the depth crosses zero on either side of it. Where the Minkowski
    /// difference is [flat](Self::flat_set), the depth is never above zero, so [`flat_sweep`] measures
    /// something else.
    pub fn sweep(&self, vel: DVec2) -> Sweep {
        if let Some(stretched) = &self.stretched {
            let sweep = self.sweep_by(|offset| self.framed_depth(offset, stretched), vel);
            return Sweep {
                max_depth: sweep.max_depth * stretched.least,
                ..sweep
            };
        }
        if let Some([h0, h1]) = self.flat_set() {
            return flat_sweep(h0, h1, vel);
        }
        self.sweep_by(|offset| self.depth(offset), vel)
    }

    /// The ends of the Minkowski difference where it is a segment, as a point's and a segment's is, or that
    /// of two segments that are parallel, within a rounding of how they are turned.
    fn flat_set(&self) -> Option<[DVec2; 2]> {
        if self.radius > 0.0 || self.stretched.is_some() {
            return None;
        }
        let h = &self.hull;
        let pairs =
            (h.iter().enumerate()).flat_map(|(i, p)| h[i + 1..].iter().map(move |q| [*p, *q]));
        let length = |[p, q]: &[DVec2; 2]| (*q - *p).length();
        let ends = pairs.max_by(|a, b| length(a).total_cmp(&length(b)))?;
        let thin = 1e-6 * length(&ends);
        (h.iter()
            .all(|&p| segment_distance(p, ends[0], ends[1]) <= thin))
        .then_some(ends)
    }

    /// [`sweep`](Self::sweep), by the depth once the first shape is translated by an offset.
    fn sweep_by(&self, depth: impl Fn(DVec2) -> f64, vel: DVec2) -> Sweep {
        let depth_at = |t: f64| depth(vel * t);
        let horizon = 4.0 * self.extent.max(1e-30) / vel.length();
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

/// [`Truth::sweep`] where the Minkowski difference is the segment from `h0` to `h1`, which the
/// first shape, moved by `offset`, overlaps where `-offset` is on it. Moving at `vel`, it
/// touches it only as `-vel * t` crosses it, at one moment, so its depth is never above zero.
/// Instead, `max_depth` is how far the line of `-vel * t` is from the end of the segment nearer
/// to it, across the line: positive if it crosses the segment between them, and negative if it
/// passes them both. Within that, the cast could graze an end, or pass it by rounding.
fn flat_sweep(h0: DVec2, h1: DVec2, vel: DVec2) -> Sweep {
    let along = vel.normalize();
    // Where each end is across the line, on either side.
    let (d0, d1) = (h0.perp_dot(along), h1.perp_dot(along));
    if d0 * d1 >= 0.0 {
        return Sweep {
            max_depth: -d0.abs().min(d1.abs()),
            overlap: None,
        };
    }
    // `-vel * t = h0 + s * e` for some `s`: crossed with `e`, `-t (vel × e) = h0 × e`.
    let e = h1 - h0;
    let t = -h0.perp_dot(e) / vel.perp_dot(e);
    Sweep {
        max_depth: d0.abs().min(d1.abs()),
        overlap: Some((t, t)),
    }
}

/// How far `p` is inside `shape`: negative outside it. A stretched shape's is 0 anywhere inside it.
pub fn depth_of(p: DVec2, shape: &Geometry) -> f64 {
    if shape.ellipse.is_some() {
        return -(p - nearest_on_core(shape, p)).length();
    }
    let point = Geometry::new(vec![p], 0.0);
    Truth::new(&point, shape).depth(DVec2::ZERO)
}

/// Where touching shapes touch, if that is a single point, as it is when either is a point or a
/// ball, stretched or not: a single point with a radius, or in the frame where it is round.
pub fn contact(a: &Geometry, b: &Geometry) -> Option<DVec2> {
    // From the point of `core` nearest to `center`, out towards it by `radius`.
    let towards = |core: &Geometry, center: DVec2, radius: f64| {
        let q = nearest_on_core(core, center);
        q + (center - q).normalize_or_zero() * radius
    };
    // A ball's or a point's center, unless it is stretched.
    let center = |shape: &Geometry| match shape.points.as_slice() {
        &[center] if shape.ellipse.is_none() => Some(center),
        _ => None,
    };
    if let Some(center) = center(b) {
        return Some(towards(b, nearest_on_core(a, center), b.radius));
    }
    if let Some(center) = center(a) {
        return Some(towards(b, center, b.radius));
    }
    let (ball, other) = if a.points.len() == 1 { (a, b) } else { (b, a) };
    let ellipse = ball.ellipse.as_ref().filter(|_| ball.points.len() == 1)?;
    let (ball, other) = (ball.rounded(ellipse), other.in_frame_of(ellipse));
    contact(&ball, &other).map(|p| ellipse.stretch(p))
}

/// The point of `shape`'s core nearest to `x`, which is outside it or on its boundary: of the hull of
/// its points, or if it is stretched, of all of it.
fn nearest_on_core(shape: &Geometry, x: DVec2) -> DVec2 {
    let Some(ellipse) = &shape.ellipse else {
        return nearest_on_hull(&shape.points, x);
    };
    // Its points are a ball's center or a capsule's ends.
    let (p, q) = (shape.points[0], shape.points[shape.points.len() - 1]);
    let from = ellipse.nearest_on_segment(x - p, x - q);
    x - from + ellipse.nearest(from)
}

/// The point of the convex polygon through `points` nearest to `x`, which is outside it or on
/// its boundary.
fn nearest_on_hull(points: &[DVec2], x: DVec2) -> DVec2 {
    let n = points.len();
    (0..n)
        .map(|i| nearest_on_segment(x, points[i], points[(i + 1) % n]))
        .min_by(|p, q| (*p - x).length().total_cmp(&(*q - x).length()))
        .expect("a shape has points")
}

fn nearest_on_segment(x: DVec2, a: DVec2, b: DVec2) -> DVec2 {
    let ab = b - a;
    if ab == DVec2::ZERO {
        return a;
    }
    a + ab * ((x - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
}

fn cross(o: DVec2, a: DVec2, b: DVec2) -> f64 {
    (a - o).perp_dot(b - o)
}

/// Andrew's monotone chain; counter-clockwise, without collinear points.
pub fn convex_hull(mut points: Vec<DVec2>) -> Vec<DVec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    if points.len() <= 2 {
        return points;
    }
    let mut hull: Vec<DVec2> = Vec::with_capacity(points.len() + 1);
    // The lower chain left to right, then the upper chain right to left.
    let push = |hull: &mut Vec<DVec2>, floor: usize, p: DVec2| {
        while hull.len() >= floor + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
        {
            hull.pop();
        }
        hull.push(p);
    };
    for &p in &points {
        push(&mut hull, 0, p);
    }
    let floor = hull.len() - 1;
    for &p in points.iter().rev().skip(1) {
        push(&mut hull, floor, p);
    }
    hull.pop();
    hull
}

fn segment_distance(x: DVec2, a: DVec2, b: DVec2) -> f64 {
    let ab = b - a;
    let t = if ab == DVec2::ZERO {
        0.0
    } else {
        ((x - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
    };
    (x - (a + ab * t)).length()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(center: DVec2, half: f64) -> Geometry {
        let points = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .iter()
            .map(|&(x, y)| center + DVec2::new(x, y) * half)
            .collect();
        Geometry::new(points, 0.0)
    }

    fn ball(center: DVec2, radius: f64) -> Geometry {
        Geometry::new(vec![center], radius)
    }

    #[test]
    fn shortest_way_out_near_another() {
        // A ball whose middle is 0.5 beyond another's along x goes out along x.
        let at = |x| ball(DVec2::X * x, 1.0);
        let t = Truth::new(&at(0.5), &at(0.0));
        assert!(
            t.shortest_near(DVec2::new(0.8, -0.6))
                .angle_to(DVec2::X)
                .abs()
                < 2e-4
        );
        // Out of a square, the shortest near a side's normal is that normal, though another side is
        // nearer: 1.5 out along x, and 2.25 along y.
        let t = Truth::new(&at(0.5), &square(DVec2::Y * 0.25, 1.0));
        let n = DVec2::new(0.2, 1.0).normalize();
        assert!(t.shortest_near(n).angle_to(DVec2::Y).abs() < 2e-4);
        assert!(t.shortest_near(DVec2::X).angle_to(DVec2::X).abs() < 2e-4);
    }

    #[test]
    fn depth_of_known_pairs() {
        let a = ball(DVec2::ZERO, 1.0);
        let b = ball(DVec2::new(3.0, 0.0), 1.0);
        assert!((Truth::new(&a, &b).depth(DVec2::ZERO) + 1.0).abs() < 1e-12);
        let a = square(DVec2::ZERO, 1.0);
        let b = square(DVec2::new(1.5, 0.25), 1.0);
        assert!((Truth::new(&a, &b).depth(DVec2::ZERO) - 0.5).abs() < 1e-12);
        let corner = Truth::new(&square(DVec2::ZERO, 1.0), &ball(DVec2::new(2.0, 2.0), 0.5));
        assert!((corner.depth(DVec2::ZERO) - (0.5 - 2f64.sqrt())).abs() < 1e-12);
    }

    #[test]
    fn sweep_of_a_point_across_a_segment() {
        let point = ball(DVec2::ZERO, 0.0);
        let wall = Geometry::new(vec![DVec2::new(2.0, -1.0), DVec2::new(2.0, 3.0)], 0.0);
        let truth = Truth::new(&point, &wall);
        let sweep = truth.sweep(DVec2::new(4.0, 0.0));
        assert_eq!(sweep.overlap, Some((0.5, 0.5)));
        assert!((sweep.max_depth - 1.0).abs() < 1e-12);
        // Past its top end by 1.
        let sweep = truth.sweep(DVec2::new(1.0, 2.0));
        assert_eq!(sweep.overlap, None);
        assert!((sweep.max_depth + 1.0 / 5f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn sweep_of_a_wall_through_a_wall() {
        let wall = |y: f64, tilt: f64| {
            let end = DVec2::new(1.0, tilt);
            Geometry::new(vec![DVec2::Y * y - end, DVec2::Y * y + end], 0.0)
        };
        // Down by 4 in 2, past the middle of the one below by `x`, where the two reach 2 between them: as
        // far from its end, across the path. A wall turned by a rounding goes through the same.
        for (x, tilt) in [(0.5, 0.0), (3.0, 0.0), (0.5, 1e-8), (3.0, -1e-8)] {
            let want = (2.0 - x) * 4.0 / 4f64.hypot(x);
            let truth = Truth::new(&wall(0.0, 0.0), &wall(-4.0, tilt));
            let sweep = truth.sweep(DVec2::new(0.5 * x, -2.0));
            let off = (sweep.max_depth - want).abs();
            assert!(off < 1e-7, "{} deep, not {want}", sweep.max_depth);
            match sweep.overlap {
                Some((entry, exit)) => {
                    assert!(want > 0.0 && entry == exit && (entry - 2.0).abs() < 1e-7);
                }
                None => assert!(want < 0.0),
            }
        }
    }

    #[test]
    fn sweep_of_known_pair() {
        let a = ball(DVec2::ZERO, 1.0);
        let b = square(DVec2::new(5.0, 0.0), 1.0);
        let sweep = Truth::new(&a, &b).sweep(DVec2::new(2.0, 0.0));
        let (entry, exit) = sweep.overlap.unwrap();
        assert!((entry - 1.5).abs() < 1e-9 && (exit - 3.5).abs() < 1e-9);
        assert!((sweep.max_depth - 2.0).abs() < 1e-9);
    }

    /// Points from a seeded xorshift, in the square `[-1, 1]²`.
    fn scattered(seed: u64) -> impl FnMut() -> DVec2 {
        let mut state = seed;
        let mut unit = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
        };
        move || DVec2::new(unit(), unit())
    }

    /// The two ways to take a stretched shape agree: where the frame has the shapes touch, the search
    /// has them no deeper than nothing, and the point where they touch is on both.
    #[test]
    fn stretched_shapes_touch_where_no_way_reaches_past_them() {
        let mut point = scattered(5);
        // A point, a ball, a segment, a capsule or a triangle, stretched or not.
        let mut any_shape = |kind: usize, stretched: bool, center: DVec2| {
            let count = [1, 1, 2, 2, 3][kind];
            let points = (0..count).map(|_| center + point()).collect();
            let half = point().abs() + 0.1;
            let along = point().normalize();
            let round = kind == 1 || kind == 3;
            let ellipse = Ellipse::new([along * half.x, along.perp() * half.y]);
            Geometry {
                points,
                radius: if round && !stretched { half.x } else { 0.0 },
                ellipse: (round && stretched).then_some(ellipse),
            }
        };
        for i in 0..500 {
            let a = any_shape([1, 3][i % 2], true, DVec2::ZERO);
            let b = any_shape(i / 2 % 5, i % 20 < 10, DVec2::new(3.0, -1.0));
            let (a, b) = if i % 40 < 20 { (a, b) } else { (b, a) };
            let truth = Truth::new(&a, &b);
            let vel = b.center() - a.center();
            let (entry, exit) = truth
                .sweep(vel)
                .overlap
                .expect("one goes through the other");
            for t in [entry, exit] {
                let deep = truth.least_reach(vel * t);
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
            let moved = a.shifted(vel * entry);
            if let Some(p) = contact(&moved, &b) {
                for shape in [&moved, &b] {
                    let outside = -depth_of(p, shape);
                    assert!(outside < 1e-7, "{p} is {outside:e} outside {shape:?}");
                }
            }
        }
    }
}
