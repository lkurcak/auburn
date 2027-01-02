//! The check of `each_touch`, by the exact truth, on scenes where one shape lies on the other, or
//! nearly, as a body does that rests: drawn anywhere, two shapes hardly ever have more than a corner
//! or an edge in common.

use crate::check::{Case, Outcome, Pair, Scene};
use crate::sample::{Config, Grid, Place, Rng, Sample, Scale, wide};
use crate::truth::{Geometry, Truth, depth_of};
use auburn3d::prelude::*;
use glam::DVec3;

/// How much of the smaller shape's size two places are apart by that count as one, and some more:
/// the library has 1e-3 of how far it is across.
const SAME: f64 = 5e-3;

/// The least angle at which the check wants the place where two edges cross, seen along the normal.
const PARALLEL: f64 = 3e-3;

/// What the library says of where a scene's shapes touch, `a` on `b` and then `b` on `a`, and how a
/// scene is made to have them touch.
pub trait Touches: Case {
    fn touches(&self, near: f32) -> [Vec<Touch>; 2];
    fn move_a_by(&mut self, by: Vec3);
    fn turn_a_by(&mut self, by: Quat);
}

impl<A: Sample, B: Sample, T: Place> Touches for Scene<A, B, T, T> {
    fn touches(&self, near: f32) -> [Vec<Touch>; 2] {
        let (a, b) = (self.a.at(&self.ta), self.b.at(&self.tb));
        let (mut on_b, mut on_a) = (Vec::new(), Vec::new());
        a.each_touch(&b, near, |touch| on_b.push(touch));
        b.each_touch(&a, near, |touch| on_a.push(touch));
        [on_b, on_a]
    }

    fn move_a_by(&mut self, by: Vec3) {
        self.ta = (self.ta).translated_to(self.ta.apply_to_origin() + by);
    }

    fn turn_a_by(&mut self, by: Quat) {
        self.ta = self.ta.turned(by);
    }
}

/// An `A` and a `B`, both placed by a `T`, for [`touches`]. Where the check's config is of larger
/// shapes, one of the two is of [`Config::BASE`], either, as a body is on a floor.
pub fn rests<A: Sample, B: Sample, T: Place>() -> Pair<dyn Touches> {
    Pair::new([A::NAME, B::NAME, T::NAME, T::NAME], |rng, cfg| {
        if !cfg.is_larger() {
            return Box::new(Scene::<A, B, T, T>::sample(rng, cfg));
        }
        let [of_a, of_b] = if rng.chance(0.5) {
            [&Config::BASE, cfg]
        } else {
            [cfg, &Config::BASE]
        };
        Box::new(Scene::<A, B, T, T> {
            a: A::sample(rng, of_a),
            b: B::sample(rng, of_b),
            ta: T::sample(rng, of_a),
            tb: T::sample(rng, of_b),
        })
    })
}

fn narrow(v: DVec3) -> Vec3 {
    Vec3::new(v.x as f32, v.y as f32, v.z as f32)
}

/// How far the smaller of the two reaches from its middle, or the other one if it is a point.
fn smaller(a: &Geometry, b: &Geometry) -> f64 {
    let (a, b) = (a.reach(), b.reach());
    if a.min(b) > 0.0 { a.min(b) } else { a.max(b) }
}

/// One of the shape's faces' normals, or for a rounded shape, a way it can lie: square on to a
/// capsule, or any.
fn a_side(rng: &mut Rng, shape: &Geometry) -> DVec3 {
    let normals = shape.normals();
    if !normals.is_empty() {
        return normals[rng.below(normals.len())];
    }
    let any = wide(rng.heading()).normalize();
    match shape.corners()[..] {
        [a, b] if a != b && rng.chance(0.8) => {
            let along = (b - a).normalize();
            any.reject_from(along).try_normalize().unwrap_or(any)
        }
        _ => any,
    }
}

/// Somewhere among the shape's corners that are nearly the furthest along `n`.
fn somewhere_on(rng: &mut Rng, shape: &Geometry, n: DVec3) -> DVec3 {
    let corners = shape.corners();
    let most = (corners.iter()).fold(f64::NEG_INFINITY, |most, p| most.max(p.dot(n)));
    let (mut sum, mut all) = (DVec3::ZERO, 0.0);
    for p in corners {
        if p.dot(n) >= most - 0.05 * shape.reach() {
            let weight = f64::from(rng.unit()) + 1e-3;
            sum += p * weight;
            all += weight;
        }
    }
    sum / all
}

/// Lays `a` on a side of `b`: [face to face](face_to_face), or on a grid, [as both
/// lie](corner_over_corner). It is as deep in `b`, or as far from it, as a small part of the smaller
/// one's size, but on a grid, half the time, it just touches.
fn lay(s: &mut dyn Touches, rng: &mut Rng, grid: Grid) {
    let out = a_side(rng, &s.b());
    let on_grid = grid != Grid::Off;
    if on_grid {
        corner_over_corner(s, rng);
    } else {
        face_to_face(s, rng, out);
    }
    let (a, b) = (s.a(), s.b());
    let reach = |shape: &Geometry, n: DVec3| {
        let corners = shape.corners();
        (corners.iter()).fold(f64::NEG_INFINITY, |most, p| most.max(p.dot(n))) + shape.radius()
    };
    let gap = -reach(&a, -out) - reach(&b, out);
    let deep = if on_grid && rng.chance(0.5) {
        0.0
    } else {
        let part = smaller(&a, &b) * 0.1f64.powi(1 + rng.below(5) as i32);
        part * f64::from(rng.range(-1.0, 1.0))
    };
    s.move_a_by(narrow(-out * (gap + deep)));
}

/// Moves `a` so that a corner of it is at a corner of `b`, or up to two halves beside it, as it is
/// turned.
fn corner_over_corner(s: &mut dyn Touches, rng: &mut Rng) {
    let [from, to] = [s.a(), s.b()].map(|shape| {
        let corners = shape.corners();
        corners[rng.below(corners.len())]
    });
    let beside = wide(rng.heading()) * f64::from(rng.length(0.0, 1.0));
    s.move_a_by(narrow(to - from + beside));
}

/// Turns `a` so that a side of it is on the side of `b` with normal `out`, but for a small turn, if its
/// transformation can turn it, and moves it there, somewhere on the one somewhere on the other.
fn face_to_face(s: &mut dyn Touches, rng: &mut Rng, out: DVec3) {
    let down = a_side(rng, &s.a());
    // Onto `-out`, by the half-way turn, then any way about it, and then a little.
    let (from, to) = (down, -out);
    let half = from.cross(to);
    let onto = if from.dot(to) > -0.999 {
        Quat::from_xyzw(
            half.x as f32,
            half.y as f32,
            half.z as f32,
            (1.0 + from.dot(to)) as f32,
        )
    } else {
        let any = from.any_orthonormal_vector();
        Quat::from_xyzw(any.x as f32, any.y as f32, any.z as f32, 0.0)
    };
    let spin = narrow(out) * rng.range(-1.0, 1.0);
    let spin = Quat::from_xyzw(spin.x, spin.y, spin.z, rng.range(0.01, 1.0));
    let tilt = if rng.chance(0.3) {
        0.0
    } else {
        0.1f32.powi(1 + rng.below(6) as i32)
    };
    let tilt = rng.direction() * tilt;
    let tilt = Quat::from_xyzw(tilt.x, tilt.y, tilt.z, 1.0);
    s.turn_a_by((tilt.normalize() * spin.normalize() * onto.normalize()).normalize());

    let onto = somewhere_on(rng, &s.b(), out) - somewhere_on(rng, &s.a(), -out);
    s.move_a_by(narrow(onto));
}

/// `each_touch` gives where the two touch, as `cfg` has it, by the exact truth, each way round:
///
/// - a place if they are no more than `near` apart, and none if they are more;
/// - each on the surface of both, along a unit normal, no further apart than `near`;
/// - the deepest as deep as they are;
/// - and every one that bears: each corner of either over the other, and each crossing of an edge of
///   each, seen along the normal, or for a capsule, no place on its segment past its ends.
pub fn touches(pair: &Pair<dyn Touches>, cfg: &Config, n: usize) -> Outcome {
    let label = pair.label("touches", cfg);
    let mut rng = Rng::from_label(&label);
    let mut out = Outcome::new(label, n);
    for _ in 0..n {
        let mut s = pair.draw(&mut rng, cfg);
        if rng.chance(0.9) {
            lay(&mut *s, &mut rng, cfg.grid);
        }
        let (a, b) = (s.a(), s.b());
        let size = smaller(&a, &b);
        let near = if rng.chance(0.3) {
            0.0
        } else {
            (size * 0.1f64.powi(1 + rng.below(3) as i32)) as f32
        };
        out.cases += 1;
        let [on_b, on_a] = s.touches(near);
        let far = f64::from(cfg.offset.length() + 3.0 * cfg.spread);
        let rounding = f64::from(f32::EPSILON);
        let slack = if cfg.is_larger() {
            // On a shape many times larger, a place is good to as much of the smaller's size, and to 128
            // roundings of how far the two reach from each other: the library's tolerance is 16 of no
            // less than that, up to three times it for a polyhedron, and it has two places within twice
            // its tolerance as one.
            let reach = (a.center() - b.center()).length() + a.reach() + b.reach();
            8e-5 * size + 128.0 * rounding * reach
        } else {
            4e-5 * (a.reach() + b.reach()) + 16.0 * rounding * far
        };
        let slack = if cfg.grid != Grid::Off && pair.is_own() {
            slack + OWN_TURN * (a.radius() + b.radius())
        } else {
            slack
        };
        let [name_a, name_b] = pair.shapes();
        let scene = Laid {
            near: f64::from(near),
            size,
            slack,
            knows_faces: !matches!(cfg.scale, Scale::Uneven)
                && !pair.is_own()
                && !is_flat(name_a, &a)
                && !is_flat(name_b, &b),
        };
        let error = scene
            .error(&a, &b, &on_b)
            .map(|error| format!("a on b: {error}, of {on_b:?}"))
            .or_else(|| {
                let error = scene.error(&b, &a, &on_a)?;
                Some(format!("b on a: {error}, of {on_a:?}"))
            });
        if let Some(error) = error {
            out.fail(format!("{}, near {near}: {error}", s.describe()));
        }
    }
    out
}

/// How far, in radians, a touch's normal of a game's own round shape can be off on a [`Grid`], where it
/// just touches a face to the bit, as nowhere else: EPA is done once it is within 1e-5 of the size of
/// the set of the two, within which a ball turns by more than that. Of 7.3 million, the worst was
/// 5.6e-3.
const OWN_TURN: f64 = 6e-3;

/// Whether the shape of that name is a polyhedron with no inside, but for a rounding.
fn is_flat(name: &str, shape: &Geometry) -> bool {
    if shape.normals().is_empty() {
        // All its points are in a line, or in one place, so its geometry is a segment's, or a point's.
        return name == Poly3d::NAME;
    }
    let corners = shape.corners();
    let lowest = |n: DVec3| {
        corners
            .iter()
            .map(|p| p.dot(n))
            .fold(f64::INFINITY, f64::min)
    };
    (shape.normals().into_iter()).any(|n| -lowest(-n) - lowest(n) < 1e-5 * shape.reach())
}

/// A touch of a rounded shape: where on its segment, the way out of the other shape, and how deep.
struct Rounded {
    at: DVec3,
    out: DVec3,
    depth: f64,
}

/// How a scene is judged.
struct Laid {
    near: f64,
    /// How far the smaller shape reaches.
    size: f64,
    slack: f64,
    /// Whether the library knows the shapes' faces, where they have them: not a polyhedron's that is
    /// stretched, or flat, which touches at one place.
    knows_faces: bool,
}

impl Laid {
    fn error(&self, a: &Geometry, b: &Geometry, touches: &[Touch]) -> Option<String> {
        let (near, slack) = (self.near, self.slack);
        let curved = a.flattest() + b.flattest();
        // Where the two are nearest on a stretched curve is good to the casts' tolerance.
        let slack = slack + 3e-3 * curved;
        // And of a game's own shape.
        let slack = if self.knows_faces {
            slack
        } else {
            slack + 3e-4 * (a.reach() + b.reach())
        };
        let deep = Truth::new(a, b).depth(DVec3::ZERO);
        let depth = if deep > 0.0 || curved > 0.0 {
            deep
        } else {
            a.radius() + b.radius() - a.core_distance(b)
        };
        // The way between two that are apart is good to 5e-3 rad.
        let slack = slack + 5e-3 * (-depth).clamp(0.0, near);
        if touches.is_empty() {
            // How far a stretched one is apart is only a bound, and it can be further.
            let is_bound = curved > 0.0 && depth < 0.0;
            return (depth > slack - near && !is_bound).then(|| format!("none, {depth:.3e} deep"));
        }
        if depth < -near - slack {
            return Some(format!("some, {:.3e} apart", -depth));
        }
        for touch in touches {
            let n = wide(touch.normal);
            let [on_a, on_b] = on_cores(a, b, touch);
            let mut off = off_core(on_a, a).max(off_core(on_b, b));
            if !self.knows_faces {
                // A game's own shape's normal is good to a tolerance, which its curve's middle is off
                // by, and a stretched one has no such middle.
                let at = wide(touch.point);
                let on_a = at - n * f64::from(touch.depth);
                let by_surface = depth_of(at, b).abs().max(depth_of(on_a, a).abs());
                off = if curved > 0.0 {
                    by_surface
                } else {
                    off.min(by_surface)
                };
            }
            if (n.length() - 1.0).abs() > 1e-5
                || off > slack
                || off.is_nan()
                || f64::from(touch.depth) < -near
            {
                return Some(format!("{touch:?} is {off:.3e} off, {depth:.3e} deep"));
            }
        }
        let deepest = (touches.iter())
            .max_by(|s, t| s.depth.total_cmp(&t.depth))
            .expect("there is one");
        let off = f64::from(deepest.depth) - depth;
        // The truth of a stretched one that is apart is only a bound.
        if off.abs() > slack + 0.01 * depth.max(0.0) && !(curved > 0.0 && depth < 0.0) {
            return Some(format!("the deepest is {off:.3e} off {depth:.3e}"));
        }
        if curved > 0.0 || !self.knows_faces {
            return None;
        }
        let flat = |shape: &Geometry| !shape.normals().is_empty();
        let n = wide(deepest.normal).normalize();
        let on_cores: Vec<[DVec3; 2]> = touches.iter().map(|touch| on_cores(a, b, touch)).collect();
        // The touches as the rounded one of the two has them, which is the first, or the second.
        let balls = |of: usize| -> Vec<Rounded> {
            let out = if of == 0 { 1.0 } else { -1.0 };
            (on_cores.iter().zip(touches))
                .map(|(on, touch)| Rounded {
                    at: on[of],
                    out: wide(touch.normal).normalize() * out,
                    depth: f64::from(touch.depth),
                })
                .collect()
        };
        match (flat(a), flat(b)) {
            (true, true) => self.left_out(a, b, n, touches),
            (false, true) => self.past_the_ends(a, b, n, &balls(0)),
            (true, false) => self.past_the_ends(b, a, -n, &balls(1)),
            (false, false) => self.beside_each_other(a, b, &on_cores),
        }
    }

    /// The first place that bears, of two shapes with faces, that the touches leave out.
    ///
    /// How deep the two are is concave over what they have in common, seen along `n`, so its places and
    /// their depths are the corners of a convex solid. One that isn't among the touches is right only
    /// where it is no corner, in the hull of the others: as where an edge of each cross at a face that
    /// is two triangles, in one plane but for a rounding, which the library has as one.
    fn left_out(&self, a: &Geometry, b: &Geometry, n: DVec3, touches: &[Touch]) -> Option<String> {
        // Each with where it is on `a`'s side and on `b`'s, from it along the normal, if it is on them.
        let mut places: Vec<(DVec3, &str, [Option<f64>; 2])> = Vec::new();
        places.extend((a.corners().into_iter()).map(|p| (p, "a's corner", [Some(0.0), None])));
        places.extend((b.corners().into_iter()).map(|p| (p, "b's corner", [None, Some(0.0)])));
        for e in a.edges() {
            for f in b.edges() {
                let crossing = crossing(e, f, n).map(|(p, above, _)| (p, [Some(0.0), Some(above)]));
                places.extend(crossing.map(|(p, on)| (p, "a crossing", on)));
            }
        }
        // Across the normal, and the depth along it.
        let place = |p: DVec3, depth: f64| p - n * p.dot(n) + n * depth;
        let mut hull: Vec<DVec3> = (touches.iter())
            .map(|touch| place(wide(touch.point), f64::from(touch.depth)))
            .collect();
        let given = hull.len();
        let mut bearing = Vec::new();
        for (p, of, [on_a, on_b]) in places {
            // Within both, so that no rounding has it miss either.
            let spans = [a, b].map(|shape| shape.through(p, n, 1e-9 * self.size));
            let [Some((underside, _)), Some((_, top))] = spans else {
                continue;
            };
            let depth = top - underside;
            // On the sides that face each other: a corner on the other side is over a place of its own.
            let bears = on_a.is_none_or(|on_a| (underside - on_a).abs() <= self.slack)
                && on_b.is_none_or(|on_b| (top - on_b).abs() <= self.slack);
            if bears && depth < self.slack - self.near {
                hull.push(place(p, depth));
            } else if bears {
                bearing.push((of, place(p, depth), depth));
            }
        }
        // One is no corner below another either, as the lower edge of a side along the normal.
        let below = 4.0 * (a.reach() + b.reach());
        hull.extend(hull.clone().into_iter().map(|p| p - n * below));
        let margin = SAME * self.size + self.slack;
        (bearing.into_iter())
            .filter(|&(_, p, _)| (hull[..given].iter()).all(|q| (*q - p).length() > margin))
            .find(|&(_, p, _)| !is_in_hull(p, &hull, margin))
            .map(|(of, p, depth)| format!("{of} at {p}, {depth:.3e} deep, isn't among them"))
    }

    /// A place on the segment of `a`, a rounded shape, that bears on `b`, which has faces, and is past
    /// the touches, `balls`: an end of it, or where it passes over an edge of `b`, seen along `n`, or by
    /// one on its other side, where it bends nowhere.
    fn past_the_ends(
        &self,
        a: &Geometry,
        b: &Geometry,
        n: DVec3,
        balls: &[Rounded],
    ) -> Option<String> {
        let [p, q] = a.corners()[..] else {
            return (balls.len() > 1).then(|| "a ball touches more than once".to_string());
        };
        let e = q - p;
        let place = |x: DVec3| ((x - p).dot(e) / e.length_squared()).clamp(0.0, 1.0);
        // By how far along it, and how deep: a corner of the two, by the way out, as [`Self::left_out`].
        let corner = |s: f64, depth: f64| DVec3::new(s * e.length(), depth, 0.0);
        let over = 1e-9 * self.size;
        let along_n = |s: f64| {
            b.through(p + e * s, n, over)
                .map(|(_, exit)| exit + a.radius())
        };
        let mut hull: Vec<DVec3> = (balls.iter())
            .map(|ball| corner(place(ball.at), ball.depth))
            .collect();
        let (first, last) = (hull.iter()).fold((e.length(), 0.0f64), |(first, last), at| {
            (first.min(at.x), last.max(at.x))
        });
        let mut places = Vec::new();
        for s in [0.0, 1.0] {
            // An end by how far it is from `b`, unless the way from there is another than the whole's.
            let x = p + e * s;
            let apart = x - b.nearest_on_core(x);
            let is_way = |ball: &Rounded| apart.dot(ball.out) > 0.55 * apart.length();
            let own = depth_of(x, b) < 0.0 && balls.iter().all(is_way);
            places.extend(if own {
                Some((s, a.radius() - apart.length(), true))
            } else {
                None
            });
            places.extend(along_n(s).map(|depth| (s, depth, true)));
        }
        for edge in b.edges() {
            let crossing = crossing((p, q), edge, n);
            places.extend(crossing.and_then(|(_, above, s)| {
                let depth = along_n(s)?;
                let faces_a = (depth - a.radius() - above).abs() <= self.slack;
                Some((s, depth, faces_a))
            }));
        }
        let bears = |depth: f64, faces_a: bool| depth > self.slack - self.near && faces_a;
        let others = places.iter().filter(|at| !bears(at.1, at.2));
        hull.extend(others.map(|&(s, depth, _)| corner(s, depth)));
        let below = 4.0 * (a.reach() + b.reach());
        hull.extend(hull.clone().into_iter().map(|p| p - DVec3::Y * below));
        // A place on the segment is as far from `b` as the radius, so it is seen from as far along as the
        // way out is turned by a place that is off: by the radius over the smaller one's size.
        let margin = SAME * self.size + (a.radius() / self.size).max(10.0) * self.slack;
        // Each ball has a way out of its own, so a place is seen from as far along as that is turned from
        // the whole's: by any angle where it is apart, and further along an edge that it nearly follows.
        let turned = (balls.iter())
            .map(|ball| (ball.out - n).length())
            .fold(0.0, f64::max);
        let past = |depth: f64| margin + (-4.0 * depth).max(turned * depth);
        (places.into_iter())
            .filter(|&(_, depth, faces_a)| bears(depth, faces_a))
            .filter(|&(s, depth, _)| !is_in_hull(corner(s, depth), &hull, margin))
            .map(|(s, depth, _)| (corner(s, depth).x, depth))
            .find(|&(at, depth)| at < first - past(depth) || at > last + past(depth))
            .map(|(at, depth)| {
                format!("{at} along the segment, {depth:.3e} deep, is past {first} and {last}")
            })
    }

    /// An end of either of two rounded shapes' segments that bears on the other, beside it, and isn't
    /// among the touches.
    fn beside_each_other(
        &self,
        a: &Geometry,
        b: &Geometry,
        on_cores: &[[DVec3; 2]],
    ) -> Option<String> {
        let radius = a.radius() + b.radius();
        let same = SAME * (a.reach() + b.reach()) + 10.0 * self.slack;
        for (way, from, to) in [(0, a, b), (1, b, a)] {
            let ends = to.corners();
            for end in from.corners() {
                let beside = to.nearest_on_core(end);
                let depth = radius - (end - beside).length();
                let is_past = ends.len() == 1 || ends.iter().any(|q| (*q - beside).length() < same);
                if is_past || depth < self.slack - self.near {
                    continue;
                }
                let nearest = (on_cores.iter())
                    .map(|on| {
                        (on[way] - end)
                            .length()
                            .max((on[1 - way] - beside).length())
                    })
                    .fold(f64::INFINITY, f64::min);
                if nearest > same {
                    return Some(format!(
                        "the end {end}, {depth:.3e} deep, is {nearest:.3e} from any"
                    ));
                }
            }
        }
        None
    }
}

/// Where the touch is on the cores of the two: a rounded shape's is its radius further in, so that the
/// touch is of the ball there, and another's is its surface.
fn on_cores(a: &Geometry, b: &Geometry, touch: &Touch) -> [DVec3; 2] {
    let (at, n) = (wide(touch.point), wide(touch.normal));
    let on_a = at - n * f64::from(touch.depth);
    [on_a + n * a.radius(), at - n * b.radius()]
}

/// How far a place is from the shape's segment, or from the surface of one with faces. A stretched
/// one's counts only outside it, as its depth inside isn't known.
fn off_core(at: DVec3, shape: &Geometry) -> f64 {
    match shape {
        Geometry::Sphere { .. } | Geometry::Capsule { .. } => {
            (at - shape.nearest_on_core(at)).length()
        }
        _ => depth_of(at, shape).abs(),
    }
}

/// Whether `p` is within `margin` of the hull of `points`: by Gilbert's algorithm, whose point of the hull
/// goes nearer to `p` until it is that near, or a plane past it has all of them further.
fn is_in_hull(p: DVec3, points: &[DVec3], margin: f64) -> bool {
    let mut from = points[0] - p;
    for _ in 0..10_000 {
        let distance = from.length();
        if distance <= margin {
            return true;
        }
        let nearer = (points.iter())
            .map(|q| *q - p)
            .min_by(|q, r| q.dot(from).total_cmp(&r.dot(from)))
            .expect("there is a touch");
        if nearer.dot(from) > margin * distance {
            return false;
        }
        let way = nearer - from;
        from += way * (-from.dot(way) / way.length_squared()).clamp(0.0, 1.0);
    }
    true
}

/// Where the edge from `p` to `q` crosses the one from `r` to `s`, seen along `n`: the first one's point
/// there, how far the other is from it along `n`, and how far along the first it is. `None` if they don't
/// cross, or they are nearly parallel, seen so.
fn crossing((p, q): (DVec3, DVec3), (r, s): (DVec3, DVec3), n: DVec3) -> Option<(DVec3, f64, f64)> {
    let (e, f, w) = (q - p, s - r, r - p);
    let turn = e.cross(f).dot(n);
    if turn.abs() <= PARALLEL * e.length() * f.length() {
        return None;
    }
    let (t, u) = (w.cross(f).dot(n) / turn, w.cross(e).dot(n) / turn);
    let at = p + e * t;
    let within = |x: f64| (0.0..=1.0).contains(&x);
    (within(t) && within(u)).then(|| (at, (r + f * u - at).dot(n), t))
}
