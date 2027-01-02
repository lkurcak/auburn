//! A capsule against a segment or a capsule turned another way: its casts, by a sweep of its
//! segment against the other's, as a capsule's against a box are, in
//! [`turned_capsules`](super::turned_capsules).
//!
//! A capsule is its segment rounded by its radius, so two of them touch where their segments come
//! within the sum of their radii of each other, and a capsule and a segment where they come
//! within the capsule's. Where the segments are nearest then is one of three:
//!
//! - An end of one, and a point between the other's ends: the end comes within the radius of the
//!   other's side, the cylinder around its line, a quadratic, for the four ends at a time.
//! - An end of each: the end comes within the radius of the other end, a quadratic, for the four
//!   pairs of ends at a time.
//! - A point between the ends of each: the sides, where the gap between their lines, along the
//!   cross product of the two, closes to the radius, a division.
//!
//! So the first of the three is when they touch, picked by a select, with no tolerance, as each
//! is worked out only where it holds: in `b`'s frame, `a`'s segment less `b`'s is a
//! parallelogram, rounded by the radius, and the three are the cylinders around its edges, the
//! balls at its corners and its faces. See [`Lines::first_touch`].
//!
//! First of all, the path is in the ball around `b`'s middle that holds every place where `a`'s
//! middle is within the radius of `b`: most paths that miss the capsule miss it, and the rest
//! start where they enter it. From far away, that is good only to a rounding of how far `a` came,
//! so a cast that touches there takes its contact again from nearby, by
//! [`Segments::hit_from_nearby`].
//!
//! At rest, and overlapping now, the casts take `collides`' and `penetrates`' answers, the way out
//! of two segments, [`segments_way_out`].
//!
//! Under a `Transform3d`, a capsule's `toi` against a segment turned another way takes 142 ns, and
//! against a capsule 135, where through the support functions, by the GJK ray cast, it took 790
//! and 1044 (`segments3d`).
//!
//! It is out of line, as only a capsule against a segment or a capsule turned another way needs
//! it: the casts take it from [`capsules`](super::capsules)' functions for the pairs that aren't
//! a [`RoundedPair`](super::capsules::RoundedPair), and `move_and_slide` from its casts through
//! support functions, after an `if` on [`can_be_pair`].

use crate::algorithm::toi::FAR_ROUNDED;
use crate::cast::{CastHit, direction_and_speed, unit};
use crate::interactions::capsules::segments_way_out;
use crate::interactions::cast::{Cuboid, Form, Segment};
use crate::interactions::segments::{between, nearest_between};
use crate::interactions::separating_axes::{Placed, TOLERANCE, is_far};
use crate::shape::Shape;
use crate::{Vec3, Vec4};

/// Whether shapes `S1` and `S2` can be a capsule and a segment or a capsule: whether one can be a
/// capsule, by [`Shape::CAPSULE`], and the other a capsule or a segment, by
/// [`Shape::SEGMENT`]. The casts and `move_and_slide` take [`Segments`] after an `if` on it, so
/// that rustc leaves the sweep out of every other pair's code.
pub(super) const fn can_be_pair<S1: Shape, S2: Shape>() -> bool {
    const fn core<S: Shape>() -> bool {
        S::CAPSULE.0 || S::SEGMENT.0
    }
    (S1::CAPSULE.0 && core::<S2>()) || (S2::CAPSULE.0 && core::<S1>())
}

/// A capsule and a segment or a capsule, whichever way each is turned: their segments, and how
/// far they are rounded together.
#[derive(Clone, Copy)]
pub(super) struct Segments {
    a: Segment,
    b: Segment,
    /// The sum of their radii, and in a move, the skin too: how near the segments come where the
    /// shapes touch.
    radius: f32,
    /// `b`'s radius: how far out from its segment its point where they touch is.
    out: f32,
}

impl Segments {
    /// The pair of `a` and `b`, if they are a capsule and a segment or a capsule: `None` for any
    /// other pair.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn of(a: &Form, b: &Form) -> Option<Self> {
        use Form::{Rounded, Segment};
        match (a, b) {
            (Rounded(c, r), Rounded(d, s)) => Some(Self::new(axis(c), axis(d), r + s, *s)),
            (Rounded(c, r), Segment(t)) => Some(Self::new(axis(c), *t, *r, 0.0)),
            (Segment(t), Rounded(d, s)) => Some(Self::new(*t, axis(d), *s, *s)),
            _ => None,
        }
    }

    /// The pair of `a`, grown by `skin`, and `b`, if `a` is a capsule and `b` a segment or a
    /// capsule, as `move_and_slide` grows `a`: the capsule takes the skin on its radius, summed
    /// as [`RoundedPair::grown`](super::capsules::RoundedPair::grown) sums it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn grown(a: &Form, b: &Form, skin: f32) -> Option<Self> {
        use Form::{Rounded, Segment};
        match (a, b) {
            (Rounded(c, r), Rounded(d, s)) => {
                Some(Self::new(axis(c), axis(d), (r + skin) + s, *s))
            }
            (Rounded(c, r), Segment(t)) => Some(Self::new(axis(c), *t, r + skin, 0.0)),
            _ => None,
        }
    }

    /// Whether the two are rounded at all: a cast sweeps them only then, and otherwise, for a capsule of
    /// no radius, takes the support functions. The sweep's normal is the way between their segments
    /// where they touch, as long as the radius, and with none, rounding alone.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn is_rounded(&self) -> bool {
        self.radius > 0.0
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(a: Segment, b: Segment, radius: f32, out: f32) -> Self {
        Self { a, b, radius, out }
    }

    /// [`Collider::toi`](crate::collider::Collider::toi) for `a`, moving at `vel`, not at rest.
    ///
    /// Each cast is inlined into its caller as far as the ball around `b`, which most paths that
    /// miss it miss, and the rest is one call, as a capsule's against a box is.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn toi(&self, vel: Vec3) -> Option<f32> {
        Sweep::new(self, vel)?.toi()
    }

    /// [`Collider::toi_and_exit`](crate::collider::Collider::toi_and_exit) for `a`, moving at
    /// `vel`, not at rest.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn toi_and_exit(&self, vel: Vec3) -> Option<(f32, f32)> {
        Sweep::new(self, vel)?.toi_and_exit()
    }

    /// [`Collider::cast`](crate::collider::Collider::cast) for `a`, moving at `vel`, not at rest:
    /// when and how it first touches `b` from now on. If they overlap now, they part by the
    /// shortest move, as `penetrates` has it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn hit(&self, vel: Vec3) -> Option<CastHit> {
        Sweep::new(self, vel)?.hit(self, vel)
    }

    /// How far the two shapes reach, as [`Placed::size`] has it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn size(&self) -> f32 {
        self.a.size() + self.b.size() + self.radius
    }

    /// How `a`, moving at `vel`, touches `b` once it has moved by `shift`, from far away: by the
    /// same sweep from their size short of that. `None` if it doesn't first touch `b` from there,
    /// by rounding: the contact is then the far sweep's.
    #[cold]
    #[inline(never)]
    fn hit_from_nearby(&self, vel: Vec3, shift: Vec3) -> Option<CastHit> {
        let (dir, _) = direction_and_speed(vel);
        let near = Self {
            a: self.a.moved(shift - self.size() * dir),
            ..*self
        };
        (Sweep::new(&near, vel)?.hit(&near, vel)).filter(|hit| hit.time > 0.0)
    }

    /// How `a` overlaps `b` now, if it does, as `penetrates` has it: the unit normal out of `b`,
    /// and `b`'s point where they touch once `a` has moved out along it.
    fn way_out_and_point(&self, vel: Vec3) -> Option<(Vec3, Vec3)> {
        let (a, b) = (&self.a, &self.b);
        let (normal, depth) = segments_way_out(a, b, self.radius, vel)?;
        // Where their segments are nearest, once `a`'s has moved out to the radius of `b`'s.
        let moved = Segment {
            origin: a.origin + normal * (depth - self.radius),
            ..*a
        };
        let (w, e, f) = between(&moved, b);
        let (_, u) = nearest_between(w, e, f);
        Some((normal, b.origin + b.ends[0] + f * u + normal * self.out))
    }
}

/// A capsule's segment: from its center to either end, as its box has it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn axis(capsule: &Cuboid) -> Segment {
    let end = capsule.in_world(capsule.half);
    Segment {
        origin: capsule.center,
        ends: [-end, end],
    }
}

/// A capsule's cast against a segment or a capsule turned another way: its segment, `a`'s, and
/// the other's, `b`'s, rounded by a radius together, `a`'s moving at a velocity. All from `b`'s
/// middle.
///
/// `a`'s middle is within the radius of `b`'s segment only in the ball around `b`'s middle as
/// large as the two segments' halves and the radius, so the cast starts where the path enters
/// it, and looks on from there for when the segments first come within the radius of each other,
/// by [`Lines::first_touch`]: a path from far away is then as precise as one from nearby, as each
/// of its quadratics takes the square of how far the segments are.
struct Sweep {
    /// `a`'s middle, from `b`'s.
    middle: Vec3,
    /// From `a`'s middle to its second end, and from `b`'s middle to its own.
    h: Vec3,
    g: Vec3,
    radius: f32,
    /// The velocity's direction, a unit vector, and how fast.
    dir: Vec3,
    speed: f32,
    /// How far along `dir`, over all of time, the path is in the ball around `b`'s middle: from
    /// where to where.
    entry: f32,
    exit: f32,
}

/// What of a [`Sweep`] stays as `a`'s segment moves: the two segments' halves, their cross
/// product, and how far apart along the way two touches are within a rounding of each other.
struct Lines {
    h: Vec3,
    g: Vec3,
    /// The cross product of `h` and `g`, and its length squared: zero for parallel segments.
    n: Vec3,
    nn: f32,
    radius: f32,
    tolerance: f32,
}

/// How a capsule first touches the other shape from now on, as [`Sweep::entry`] finds it.
enum Touch {
    /// They overlap now: `cast` parts them by the shortest move. With a unit normal out of `b`,
    /// and `b`'s point nearest `a`'s, from its middle, for a pair that only rounding has overlap.
    Now(Vec3, Vec3),
    /// At a time, and how.
    At(f32, First),
}

/// How `a`'s segment first touches `b`'s, as [`Lines::first_touch`] finds it: how far along its
/// way, the contact's unit normal out of `b`, and `b`'s segment's point nearest `a`'s, from its
/// middle.
#[derive(Clone, Copy)]
struct First {
    along: f32,
    normal: Vec3,
    point: Vec3,
}

impl Sweep {
    /// The sweep of `pair`'s segments, `a`'s moving at `vel`, not at rest: `None` if `a`'s middle
    /// is never in the ball around `b`'s from now on, so that they never touch.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(pair: &Segments, vel: Vec3) -> Option<Self> {
        let (a, b) = (&pair.a, &pair.b);
        let ([p, q], [s, t]) = (a.ends, b.ends);
        // From `b`'s origin to `a`'s first, so that it is as precise far from the world's origin
        // as near it.
        let middle = (a.origin - b.origin) + (0.5 * (p + q) - 0.5 * (s + t));
        let (h, g) = (0.5 * (q - p), 0.5 * (t - s));
        let (dir, speed) = direction_and_speed(vel);
        // The path along `dir` against the ball: its half chord, from the distance by which it
        // misses the center, by the cross product, which stays precise however far away the
        // path starts.
        let reach = h.length() + g.length() + pair.radius;
        let along = middle.dot(dir);
        let half_chord = (reach * reach - middle.cross(dir).length_squared()).sqrt();
        let exit = half_chord - along;
        // Never in it, as `half_chord` is NaN for a path that misses it, or behind.
        if exit.partial_cmp(&0.0).is_none_or(|order| order.is_lt()) {
            return None;
        }
        Some(Self {
            middle,
            h,
            g,
            radius: pair.radius,
            dir,
            speed,
            entry: -along - half_chord,
            exit,
        })
    }

    /// [`Segments::toi`], for a path that is in the ball from now on.
    #[inline(never)]
    fn toi(&self) -> Option<f32> {
        Some(self.entry(&self.lines())?.time())
    }

    /// [`Segments::toi_and_exit`], for a path that is in the ball from now on.
    #[inline(never)]
    fn toi_and_exit(&self) -> Option<(f32, f32)> {
        let lines = self.lines();
        let entry = self.entry(&lines)?.time();
        Some((entry, self.exit(&lines, entry)))
    }

    /// [`Segments::hit`], for `pair`, whose path at `vel` is in the ball from now on.
    #[inline(never)]
    fn hit(&self, pair: &Segments, vel: Vec3) -> Option<CastHit> {
        let b = &pair.b;
        let [s, t] = b.ends;
        // `b`'s point where they touch, from its middle, in the world.
        let in_world = |point: Vec3, normal: Vec3| {
            b.origin + (0.5 * (s + t) + point) + normal * pair.out
        };
        Some(match self.entry(&self.lines())? {
            Touch::At(time, first) => {
                let shift = time * vel;
                if is_far(shift, pair.size(), FAR_ROUNDED)
                    && let Some(hit) = pair.hit_from_nearby(vel, shift)
                {
                    return Some(CastHit { time, ..hit });
                }
                CastHit {
                    time,
                    normal: first.normal,
                    point: in_world(first.point, first.normal),
                }
            }
            Touch::Now(normal, point) => match pair.way_out_and_point(vel) {
                Some((normal, point)) => CastHit {
                    time: 0.0,
                    normal,
                    point,
                },
                // Apart by a rounding, where the sweep has them touch.
                None => CastHit {
                    time: 0.0,
                    normal,
                    point: in_world(point, normal),
                },
            },
        })
    }

    /// Its [`Lines`].
    fn lines(&self) -> Lines {
        let (h, g) = (self.h, self.g);
        // In f64, which leaves only its rounding to f32: in f32, the cross product of two
        // segments at an angle θ is only as precise as a rounding over sin θ.
        let n = h.as_dvec3().cross(g.as_dvec3()).as_vec3();
        // A rounding of the shapes' sizes, and of where the segment is, far from the other.
        let size = 2.0 * (h.length() + g.length()) + self.radius;
        let far = (self.middle.abs() + h.abs()).max_element();
        Lines {
            h,
            g,
            n,
            nn: n.length_squared(),
            radius: self.radius,
            tolerance: TOLERANCE * size + 16.0 * f32::EPSILON * far,
        }
    }

    /// When the segments first come within the radius of each other from now on, and how:
    /// `None` if never.
    fn entry(&self, lines: &Lines) -> Option<Touch> {
        let start = self.entry.max(0.0);
        let first = lines.first_touch(self.middle + self.dir * start, self.dir)?;
        let along = start + first.along;
        Some(if along > 0.0 {
            Touch::At(along / self.speed, first)
        } else {
            Touch::Now(first.normal, first.point)
        })
    }

    /// When the segments last are within the radius of each other, if they first are at
    /// `entry`: back from where the path leaves the ball, to when they first are that way round.
    fn exit(&self, lines: &Lines, entry: f32) -> f32 {
        let at = self.middle + self.dir * self.exit;
        // A graze, which they enter and leave at once, that rounding has them miss on the way
        // back.
        (lines.first_touch(at, -self.dir))
            .map_or(entry, |first| ((self.exit - first.along) / self.speed).max(entry))
    }
}

impl Lines {
    /// How far `a`'s segment, its middle at `middle`, goes along the unit vector `dir`, from now
    /// on, until it first comes within the radius of `b`'s, and how they touch then: `None` if
    /// never, and no way at all if it is within it now.
    ///
    /// The first of:
    ///
    /// - The ends' touches with each other, four at a time: `a`'s ends, from each of `b`'s, into
    ///   the ball of the radius about it.
    /// - The ends' touches with the other segment's side, four at a time: `a`'s ends, moving
    ///   along `dir`, into the cylinder around `b`'s line, and `a`'s middle, from each of `b`'s
    ///   ends, into the cylinder around `a`'s line through the end, which is `b`'s end into it
    ///   the other way, each only if it is between the other segment's ends then. Past an end, a
    ///   point reaches the ball at that end first, which the ends' touches have.
    /// - The sides' touch: where the gap between the segments' lines, along their cross product,
    ///   closes to the radius, only if their nearest points are between the ends of both then.
    ///   Parallel, they have none, and the ends' touches cover it.
    ///
    /// Each is when a part of the parallelogram that is `a`'s segment less `b`'s, rounded by the
    /// radius, reaches `b`'s middle, and the parts cover it.
    ///
    /// Where rounding puts one before another within the tolerance, as an end's touch beside the
    /// sides' or the other end's, the one before can have a normal turned by the square root of
    /// the rounding over the radius, as a capsule's side against a polyhedron's edge (#159). So
    /// it takes whichever of their normals has the segments the further apart along it, by
    /// [`Lines::furthest_apart`]: theirs has them touching, and any other cuts into them.
    fn first_touch(&self, middle: Vec3, dir: Vec3) -> Option<First> {
        let (h, g, r2) = (self.h, self.g, self.radius * self.radius);
        let (ends, sides, face) = (
            ends_touch_ends(middle, h, g, dir, r2),
            ends_touch_sides(middle, h, g, dir, r2),
            self.sides_touch(middle, dir),
        );
        let (by_end, by_side) = (ends.min_element(), sides.min_element());
        let along = by_end.min(by_side).min(face);
        if !along.is_finite() {
            return None;
        }
        // Within the tolerance: the first and any other.
        let near = along + self.tolerance;
        let ties = (ends.cmple(Vec4::splat(near)).bitmask()
            | sides.cmple(Vec4::splat(near)).bitmask() << 4)
            | u32::from(face <= near) << 8;
        let middle = middle + dir * along;
        if along > 0.0 && ties.count_ones() > 1 {
            return Some(self.furthest_apart(middle, along, ties, dir));
        }
        let feature = if along == face {
            Feature::Sides
        } else if along == by_side {
            Feature::EndSide(sides.min_position())
        } else {
            Feature::Ends(ends.min_position())
        };
        let (normal, point) = self.touching(middle, feature, dir);
        Some(First {
            along,
            normal,
            point,
        })
    }

    /// How far `a`'s segment, its middle at `middle`, goes along the unit vector `dir`, from now
    /// on, until the gap between the segments' lines, along their cross product, closes to the
    /// radius, if their nearest points are between the ends of both then: infinite if not, and 0
    /// if the gap is within the radius now, and they are.
    ///
    /// The gap is how far apart the segments are along the cross product, as
    /// [`Lines::furthest_apart`] has it, so that the time is good for the normal as computed.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn sides_touch(&self, middle: Vec3, dir: Vec3) -> f32 {
        let (h, g, n, nn) = (self.h, self.g, self.n, self.nn);
        // Out of `b`, towards `a`'s middle, and the gap times the cross product's length.
        let side = 1.0f32.copysign(middle.dot(n));
        let gap = middle.dot(n) * side - (h.dot(n).abs() + g.dot(n).abs());
        let reach = self.radius * nn.sqrt();
        let closing = -dir.dot(n) * side;
        let along = if gap <= reach {
            0.0
        } else if closing > 0.0 {
            (gap - reach) / closing
        } else {
            f32::INFINITY
        };
        // Where the lines are nearest then: how far along each segment, from its middle, as a
        // fraction of its half, times the cross product's length squared.
        let w = middle + dir * along;
        let (u, v) = (-w.dot(g.cross(n)), -w.dot(h.cross(n)));
        // Parallel but for a rounding, they have one between them only by rounding.
        let parallel = nn <= (TOLERANCE * TOLERANCE) * (h.length_squared() * g.length_squared());
        let between = (u.abs() <= nn) & (v.abs() <= nn) & !parallel;
        if between { along } else { f32::INFINITY }
    }

    /// How `a`'s segment, its middle at `middle`, touches `b`'s by `feature`, where it does: the
    /// unit normal out of `b`, from `b`'s segment's point nearest `a`'s to `a`'s, or against
    /// `dir` where they are one point, and `b`'s point.
    fn touching(&self, middle: Vec3, feature: Feature, dir: Vec3) -> (Vec3, Vec3) {
        let (h, g) = (self.h, self.g);
        // From `b`'s point to `a`'s, and `b`'s point.
        let (way, point) = match feature {
            Feature::Sides => {
                // Along the cross product, out of `b`, which the sides' touch has them the
                // radius apart along.
                let n = self.n * 1.0f32.copysign(middle.dot(self.n));
                let v = (-middle.dot(h.cross(self.n)) / self.nn).clamp(-1.0, 1.0);
                (n, g * v)
            }
            Feature::EndSide(lane) if lane < 2 => {
                // `a`'s end, against `b`'s side.
                let p = middle + h * [-1.0, 1.0][lane];
                let v = (p.dot(g) / g.length_squared()).clamp(-1.0, 1.0);
                (square(p - g * v, g), g * v)
            }
            Feature::EndSide(lane) => {
                // `b`'s end, against `a`'s side.
                let q = g * [-1.0, 1.0][lane - 2];
                let u = ((q - middle).dot(h) / h.length_squared()).clamp(-1.0, 1.0);
                (square(middle + h * u - q, h), q)
            }
            Feature::Ends(lane) => {
                let (end_a, end_b) = ([-1.0, -1.0, 1.0, 1.0][lane], [-1.0, 1.0, -1.0, 1.0][lane]);
                (middle + h * end_a - g * end_b, g * end_b)
            }
        };
        (unit(way).unwrap_or(-dir), self.beside(middle).unwrap_or(point))
    }

    /// Where `a`'s segment, its middle at `middle`, lies beside `b`'s, if the two are parallel
    /// within a rounding, as two upright characters that face different ways are: `b`'s point at
    /// the middle of where their spans along `b`'s line overlap, from its middle. `None` for
    /// segments that aren't parallel, where they touch at one point, for spans that don't
    /// overlap, and for a `b` of one point.
    ///
    /// Side by side, they touch all along where their spans overlap, and the middle of that is
    /// the point, as two upright capsules turned the same way have it, by the formula of a point
    /// against a box: by the feature that touches first, it was an end of that, wherever rounding
    /// put it. At an angle θ, the middle is off `a` by θ times half its length, so θ is within
    /// [`TOLERANCE`], as a rounding of their sizes.
    fn beside(&self, middle: Vec3) -> Option<Vec3> {
        let (hh, gg) = (self.h.length_squared(), self.g.length_squared());
        if self.nn > (TOLERANCE * TOLERANCE) * (hh * gg) {
            return None;
        }
        let along = unit(self.g)?;
        let (reach_a, reach_b, at) = (self.h.dot(along).abs(), gg.sqrt(), middle.dot(along));
        let (from, to) = ((at - reach_a).max(-reach_b), (at + reach_a).min(reach_b));
        (from <= to).then(|| along * (0.5 * (from + to)))
    }

    /// [`Lines::first_touch`]'s answer where the touches of the features in the bitmask `ties`
    /// are within its tolerance of the first, `along`, with `a`'s middle at `middle` then: of
    /// those, whichever has `a`'s and `b`'s segments the further apart along its normal.
    #[cold]
    #[inline(never)]
    fn furthest_apart(&self, middle: Vec3, along: f32, ties: u32, dir: Vec3) -> First {
        let (h, g) = (self.h, self.g);
        let apart = |n: Vec3| middle.dot(n) - h.dot(n).abs() - g.dot(n).abs();
        let feature = |bit: u32| match bit {
            0..4 => Feature::Ends(bit as usize),
            4..8 => Feature::EndSide(bit as usize - 4),
            _ => Feature::Sides,
        };
        let (normal, point) = (0..9)
            .filter(|bit| ties & (1 << bit) != 0)
            .map(|bit| self.touching(middle, feature(bit), dir))
            .max_by(|x, y| apart(x.0).total_cmp(&apart(y.0)))
            .expect("the first is among the ties");
        First {
            along,
            normal,
            point,
        }
    }
}

impl Touch {
    fn time(&self) -> f32 {
        match self {
            Touch::Now(..) => 0.0,
            Touch::At(time, _) => *time,
        }
    }
}

/// Which parts of two segments touch, as [`Lines::first_touch`] finds them.
#[derive(Clone, Copy)]
enum Feature {
    /// Their sides.
    Sides,
    /// An end of one and the other's side, by its lane in [`ends_touch_sides`].
    EndSide(usize),
    /// An end of each, by its lane in [`ends_touch_ends`].
    Ends(usize),
}

/// `way`, between the side of a segment along `e` and the point nearest it, less the part along the
/// segment, which is the rounding of where the two are: it turns the normal by that over the radius,
/// and tips the plane across it by as much times the segment's length, 5.3 of a capsule's skins into
/// a segment 100 times its size.
fn square(way: Vec3, e: Vec3) -> Vec3 {
    way - e * (way.dot(e) / e.length_squared())
}

/// How far each of four points, at `x`, `y` and `z` from a line through the origin, square on to
/// it, goes along `u`, `v` and `w`, their velocities' parts square on to it, from now on, until
/// it first comes within the radius of it, the square of which is `r2`, in units of the whole
/// velocity's length: infinite if never, and 0 if it is within it now. Along the line, a point
/// never gets nearer.
///
/// The quadratic of [`turned_capsules`](super::turned_capsules)' corners, with a velocity for each
/// point, which stays precise however far away the point starts, and along a graze.
#[cfg_attr(not(debug_assertions), inline(always))]
fn entries([x, y, z]: [Vec4; 3], [u, v, w]: [Vec4; 3], r2: f32) -> Vec4 {
    let a = u * u + v * v + w * w;
    let b = x * u + y * v + z * w;
    let c = x * x + y * y + z * z - r2;
    let cross = [y * w - z * v, z * u - x * w, x * v - y * u];
    let discriminant = a * r2 - (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]);
    let far = discriminant.sqrt() - b;
    let along = (c / far).min(far / a);
    let ahead = b.cmplt(Vec4::ZERO) & discriminant.cmpge(Vec4::ZERO);
    let ahead = Vec4::select(ahead, along, Vec4::INFINITY);
    Vec4::select(c.cmple(Vec4::ZERO), Vec4::ZERO, ahead)
}

/// How far `a`'s segment, its middle at `middle`, from it to its second end `h`, goes along the
/// unit vector `dir`, from now on, until each of its ends first comes within the radius of each of
/// `b`'s, at `-g` and `g`, the square of the radius being `r2`: in the order `a`'s first end and
/// `b`'s first, and `b`'s second, then `a`'s second end and each.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ends_touch_ends(middle: Vec3, h: Vec3, g: Vec3, dir: Vec3, r2: f32) -> Vec4 {
    let lanes = |m: f32, h: f32, g: f32| {
        let (p, q) = (m - h, m + h);
        Vec4::new(p + g, p - g, q + g, q - g)
    };
    let d = [dir.x, dir.y, dir.z].map(Vec4::splat);
    entries(
        [
            lanes(middle.x, h.x, g.x),
            lanes(middle.y, h.y, g.y),
            lanes(middle.z, h.z, g.z),
        ],
        d,
        r2,
    )
}

/// How far `a`'s segment, its middle at `middle`, from it to its second end `h`, goes along the
/// unit vector `dir`, from now on, until an end of either segment first comes within the radius
/// of the other's side, where it is between the other's ends, the square of the radius being
/// `r2`: in the order `a`'s first end and second against `b`'s side, from its middle to `g`,
/// then `b`'s first end and second against `a`'s. Infinite if never, and 0 if one is within it
/// now.
///
/// A point is within the capsule around a segment only once it is within the cylinder around its
/// line, so it reaches the capsule's side only there, if it is then between the ends: past an
/// end, it reaches the ball at that end first, which is the ends' to touch. `b`'s end, at `q`,
/// moving at `-dir` against `a`'s line is `a`'s middle, from `q`, moving at `dir` against the
/// line along `h` through `q`, which is what the last two lanes take.
#[cfg_attr(not(debug_assertions), inline(always))]
fn ends_touch_sides(middle: Vec3, h: Vec3, g: Vec3, dir: Vec3, r2: f32) -> Vec4 {
    // Each lane's point, from its line, and the line's direction, by component: `a`'s ends from
    // `b`'s middle along `g`, and `a`'s middle from `b`'s ends along `h`.
    let lanes = |m: f32, h: f32, g: f32| {
        (
            Vec4::new(m - h, m + h, m + g, m - g),
            Vec4::new(g, g, h, h),
        )
    };
    let ((x, i), (y, j), (z, k)) = (
        lanes(middle.x, h.x, g.x),
        lanes(middle.y, h.y, g.y),
        lanes(middle.z, h.z, g.z),
    );
    // The reciprocal of each line's direction's length squared: infinite for a segment of one
    // point, whose lanes are then NaN, which the selects leave out.
    let (gg, hh) = (g.length_squared(), h.length_squared());
    let inverse = Vec4::new(gg, gg, hh, hh).recip();
    // How far along its line each point is, and how fast it goes along it, as fractions of the
    // line's half, and its velocity square on to it.
    let at = (x * i + y * j + z * k) * inverse;
    let rate = (i * dir.x + j * dir.y + k * dir.z) * inverse;
    let across = [x - at * i, y - at * j, z - at * k];
    let vel = [
        Vec4::splat(dir.x) - rate * i,
        Vec4::splat(dir.y) - rate * j,
        Vec4::splat(dir.z) - rate * k,
    ];
    let along = entries(across, vel, r2);
    let at = at + along * rate;
    Vec4::select(at.abs().cmple(Vec4::ONE), along, Vec4::INFINITY)
}
