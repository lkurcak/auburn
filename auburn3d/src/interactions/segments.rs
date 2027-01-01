//! A segment against a point, a box or another segment: whether they overlap, the shortest
//! move that parts them, and the casts, out of line, as only a segment needs them. A segment
//! against a ball or a capsule is in [`capsules`](super::capsules).
//!
//! A segment has no width, so a point touches one only where it is on it, and two segments only
//! where they meet, as two points do where they coincide: by the formulas here, as computed,
//! with no tolerance, as [`Collider::collides`](crate::collider::Collider::collides) has two
//! points. Moving, a point crosses a segment at one moment, as a game's ray does, if its path
//! passes through it within rounding, as a point through another point. A segment crosses
//! another at one moment too, where it sweeps across it, and that has no rounding to allow
//! for: the moment comes from where `a`'s ends cross the plane through `b` along `vel`.
//!
//! A segment against a box goes by the separating axis test, in [`separating_axes`]. A
//! segment's casts against a segment where no single moment is where they cross, moving in the
//! plane of both, or parallel to one another, go through support functions.

use crate::Vec3;
use crate::cast::{CastHit, against, direction_and_speed, is_at_rest, unit};
use crate::interactions::cast::{Form, Segment, point_point};
use crate::interactions::separating_axes;

/// Whether `a` and `b` are a segment and a point, a box or a segment: the pairs this has
/// formulas for.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn is_pair(a: &Form, b: &Form) -> bool {
    use Form::{Cuboid, Point, Segment};
    matches!(
        (a, b),
        (Segment(_), Point(_) | Cuboid(_) | Segment(_)) | (Point(_) | Cuboid(_), Segment(_))
    )
}

/// Whether `a` overlaps `b`, a segment's pair (touching counts).
pub(super) fn overlap(a: &Form, b: &Form) -> bool {
    use Form::{Cuboid, Point, Segment};
    match (a, b) {
        (Point(p), Segment(s)) | (Segment(s), Point(p)) => {
            let (w, e) = from_start(*p, s);
            on_segment(w, e)
        }
        (Segment(s), Cuboid(c)) | (Cuboid(c), Segment(s)) => separating_axes::segment_overlap(s, c),
        (Segment(s), Segment(t)) => {
            let (w, e, f) = between(s, t);
            segments_touch(w, e, f)
        }
        _ => unreachable!("not a segment's pair"),
    }
}

/// [`Collider::penetrates`](crate::collider::Collider::penetrates) for `a` against `b`, a
/// segment's pair.
pub(super) fn penetrates(a: &Form, b: &Form) -> Option<Vec3> {
    overlap(a, b).then(|| {
        let (normal, depth) = penetration(a, b, Vec3::ZERO);
        normal * depth
    })
}

/// When `a`, moving at `vel`, overlaps `b`, a segment's pair, over all of time: from when to
/// when, or `None` if never. `None` outside if the pair's cast goes through support functions.
pub(super) fn span(a: &Form, b: &Form, vel: Vec3) -> Option<Option<(f32, f32)>> {
    use Form::{Cuboid, Segment};
    match (a, b) {
        (Segment(s), Cuboid(c)) => return Some(separating_axes::segment_span(s, c, vel)),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Cuboid(c), Segment(s)) => return Some(separating_axes::segment_span(s, c, -vel)),
        _ => {}
    }
    if is_at_rest(vel) {
        // As `collides` has it.
        return Some(overlap(a, b).then_some((f32::NEG_INFINITY, f32::INFINITY)));
    }
    Some(crossing(a, b, vel)?.map(|crossing| (crossing.entry, crossing.exit)))
}

/// [`Collider::cast`](crate::collider::Collider::cast) for `a`, moving at `vel`, against `b`,
/// as [`span`] finds it. `None` outside as for that.
pub(super) fn hit(a: &Form, b: &Form, vel: Vec3) -> Option<Option<CastHit>> {
    use Form::{Cuboid, Segment};
    match (a, b) {
        (Segment(s), Cuboid(c)) => {
            return Some(separating_axes::segment_hit(s, c, vel).map(|(hit, _)| hit));
        }
        (Cuboid(c), Segment(s)) => {
            // The segment, moving at `-vel`, against the box, where it is: so the box has moved
            // the other way where they touch.
            let hit = separating_axes::segment_hit(s, c, -vel);
            return Some(hit.map(|(hit, shift)| CastHit {
                normal: -hit.normal,
                point: hit.point - shift,
                ..hit
            }));
        }
        _ => {}
    }
    let touch = if is_at_rest(vel) {
        overlap(a, b).then_some((0.0, Vec3::ZERO))
    } else {
        crossing(a, b, vel)?
            .filter(|crossing| crossing.exit >= 0.0)
            .map(|crossing| (crossing.entry, crossing.normal))
    };
    Some(touch.map(|(time, normal)| {
        if time > 0.0 {
            CastHit {
                time,
                normal,
                point: contact_point(a, b, time * vel),
            }
        } else {
            // They overlap now, touching counts: out by the shortest move.
            let (normal, depth) = penetration(a, b, vel);
            CastHit {
                time: 0.0,
                normal,
                point: contact_point(a, b, depth * normal),
            }
        }
    }))
}

/// When `a`, moving at `vel`, crosses `b`, a point and a segment or two segments: from when to
/// when, and the normal as it first touches, or `None` if never. `None` outside for any other
/// pair, or where a crossing has no answer: two segments that move in the plane of both, or
/// that are parallel. Not at rest.
fn crossing(a: &Form, b: &Form, vel: Vec3) -> Option<Option<Crossing>> {
    use Form::{Point, Segment};
    match (a, b) {
        (Point(p), Segment(s)) => Some(point_segment(*p, s, vel)),
        // `b` moving at `-vel` is `a` moving at `vel`.
        (Segment(s), Point(p)) => Some(point_segment(*p, s, -vel).map(Crossing::swapped)),
        (Segment(s), Segment(t)) => segment_segment(s, t, vel),
        _ => None,
    }
}

/// When `a` crosses `b`, over all of time: see [`crossing`].
#[derive(Clone, Copy)]
struct Crossing {
    entry: f32,
    exit: f32,
    /// The contact's normal at `entry`, a unit vector out of `b`.
    normal: Vec3,
}

impl Crossing {
    /// `b`, moving at `-vel`, crossing `a`, from `a`, moving at `vel`, crossing `b`: at the same
    /// times, with the normal out of the other shape.
    fn swapped(self) -> Self {
        Self {
            normal: -self.normal,
            ..self
        }
    }
}

/// When a point at `p`, moving at `vel`, crosses `segment`, over all of time: the moment its path
/// crosses the segment's line between its ends, within rounding, or `None` if it misses. The
/// normal is square on to the segment, against `vel`. Along the segment's line, it is on it
/// from when it reaches one end to when it reaches the other, and the normal is against `vel`.
///
/// It is the formula a game writes for a ray, in 3D: where the path and the line are nearest,
/// `p + vel t` and `a + e s` differ by a multiple of `n = vel × e`, so crossed with `e`, along `n`, it
/// gives `t`, and the miss is how far apart they are along `n`. How far along the segment that is, is
/// from where the point is then: crossed with `vel` as `t` is with `e`, `s` is over the same number,
/// and nearly along the segment, where that is a rounding, a point that had left the segment by its
/// end crossed it long after. It goes along `vel`'s direction, and divides by the speed last, so that
/// `n` neither underflows nor overflows however fast it moves.
fn point_segment(p: Vec3, segment: &Segment, vel: Vec3) -> Option<Crossing> {
    let [a, b] = segment.ends;
    let (w, e) = from_start(p, segment);
    if e == Vec3::ZERO {
        // A segment of one point.
        let (entry, exit) = point_point(p, segment.origin + a, vel)?;
        return Some(Crossing {
            entry,
            exit,
            normal: against(vel),
        });
    }
    // Positions are only good to a unit in their last place, so a path straight through can seem
    // to miss by a few of them, as for two points.
    let rounding = 4.0 * f32::EPSILON * (p.length() + segment.origin.length() + a.length());
    let rounding = rounding + 4.0 * f32::EPSILON * b.length();
    let (dir, speed) = direction_and_speed(vel);
    let n = dir.cross(e);
    let squared = n.length_squared();
    if squared.is_normal() {
        let t = e.cross(w).dot(n) / squared;
        // How far along the segment it is then, times the segment's length.
        let along = (w + dir * t).dot(e);
        let miss = w.dot(n);
        let hits = (0.0..=e.length_squared()).contains(&along)
            && miss * miss <= rounding * rounding * squared;
        // Out of the side it comes from: against `vel`, square on to the segment.
        let normal = unit(n.cross(e)).unwrap_or_else(|| against(vel));
        return hits.then_some(Crossing {
            entry: t / speed,
            exit: t / speed,
            normal,
        });
    }
    // Along the segment's line: on it while it is between the ends.
    let along = w.dot(dir);
    if (w - dir * along).length() > rounding {
        return None;
    }
    let (near, far) = (-along, e.dot(dir) - along);
    let (entry, exit) = (near.min(far) / speed, near.max(far) / speed);
    Some(Crossing {
        entry,
        exit,
        normal: against(vel),
    })
}

/// When segment `a`, moving at `vel`, crosses segment `b`, over all of time: the moment that
/// `a` sweeps across `b`, or `None` if it misses. The normal is square on to both, against
/// `vel`. `None` outside where that has no single moment: moving in the plane of both, or
/// parallel segments.
///
/// With `n = e × f`, square on to both, `a` meets `b`'s plane along it at
/// `t = -(w · n) / (vel · n)`, and the two cross if they do from where `a` is then, `w` from `b`:
/// where `w + e s = f u` for `s` and `u` between 0 and 1. By Cramer's rule, which has the two from
/// where `a` starts, they are over `vel · n` as `t` is, and where that is a rounding, moving nearly in
/// the plane of both, two far apart crossed. It goes along `vel`'s direction, and divides by the
/// speed last, as [`point_segment`] does.
fn segment_segment(a: &Segment, b: &Segment, vel: Vec3) -> Option<Option<Crossing>> {
    let (w, e, f) = between(a, b);
    let n = e.cross(f);
    let (dir, speed) = direction_and_speed(vel);
    let towards = dir.dot(n);
    if !towards.is_normal() {
        return None;
    }
    let t = -w.dot(n) / towards;
    let w = w + dir * t;
    // Crossed with `f`, `s n = f × w`, and with `e`, `u n = e × w`, along `n`.
    let within = |x: Vec3| (0.0..=n.length_squared()).contains(&x.dot(n));
    let crosses = within(f.cross(w)) && within(e.cross(w));
    // Out of the side `a` comes from.
    let normal = match unit(n) {
        Some(n) if towards > 0.0 => -n,
        Some(n) => n,
        None => against(vel),
    };
    Some(crosses.then_some(Crossing {
        entry: t / speed,
        exit: t / speed,
        normal,
    }))
}

/// How to part `a` from `b`, a segment's pair, which it overlaps, by the shortest move: the unit
/// normal out of `b`, and how far. A point or a segment that touches a segment is 0 deep, and
/// any way across the segment parts them: against `vel`, as far as that goes, and for two
/// segments, square on to both.
fn penetration(a: &Form, b: &Form, vel: Vec3) -> (Vec3, f32) {
    use Form::{Cuboid, Point, Segment};
    match (a, b) {
        (Point(p), Segment(s)) => (across(from_start(*p, s).1, vel), 0.0),
        (Segment(s), Point(p)) => (-across(from_start(*p, s).1, -vel), 0.0),
        (Segment(s), Cuboid(c)) => separating_axes::segment_penetration(s, c),
        (Cuboid(c), Segment(s)) => {
            let (normal, depth) = separating_axes::segment_penetration(s, c);
            (-normal, depth)
        }
        (Segment(s), Segment(t)) => {
            let (_, e, f) = between(s, t);
            let normal = match part_across(e, f).and_then(|part| unit(part.cross(f))) {
                Some(n) if n.dot(vel) > 0.0 => -n,
                Some(n) => n,
                None => across(e, vel),
            };
            (normal, 0.0)
        }
        _ => unreachable!("not a segment's pair"),
    }
}

/// A point where `a`, moved by `shift`, touches `b`, a point or a segment and a segment: on
/// `b`.
fn contact_point(a: &Form, b: &Form, shift: Vec3) -> Vec3 {
    use Form::Point;
    match (a, b) {
        (_, Point(q)) => *q,
        (Point(p), _) => *p + shift,
        (Form::Segment(s), Form::Segment(t)) => {
            let moved = Segment {
                origin: s.origin + shift,
                ..*s
            };
            let (w, e, f) = between(&moved, t);
            let (_, u) = nearest_between(w, e, f);
            t.origin + t.ends[0] + f * u
        }
        _ => unreachable!("not a pair of a point or a segment and a segment"),
    }
}

/// A point at `p` and `segment`, from the segment's first end: the point, and the segment's
/// other end. From its origin first, so that it is as precise far from the world's origin as
/// near it.
fn from_start(p: Vec3, segment: &Segment) -> (Vec3, Vec3) {
    let [a, b] = segment.ends;
    (p - segment.origin - a, b - a)
}

/// Segments `a` and `b`, from `b`'s first end: `a`'s first end, and from each one's first end
/// to its second.
pub(super) fn between(a: &Segment, b: &Segment) -> (Vec3, Vec3, Vec3) {
    let w = a.origin - b.origin + a.ends[0] - b.ends[0];
    (w, a.ends[1] - a.ends[0], b.ends[1] - b.ends[0])
}

/// Whether the point `p` is on the segment from the origin to `e`, as computed: on its line,
/// by a cross product of zero, and between its ends.
fn on_segment(p: Vec3, e: Vec3) -> bool {
    if e == Vec3::ZERO {
        return p == Vec3::ZERO;
    }
    let along = p.dot(e);
    p.cross(e) == Vec3::ZERO && 0.0 <= along && along <= e.dot(e)
}

/// Whether the segment from `w` to `w + e` touches the one from the origin to `f`, as computed:
/// in one plane, by a triple product of zero, and crossing within both, or parallel, with an end
/// of one on the other.
fn segments_touch(w: Vec3, e: Vec3, f: Vec3) -> bool {
    let n = e.cross(f);
    if n == Vec3::ZERO {
        return on_segment(w, f)
            || on_segment(w + e, f)
            || on_segment(-w, e)
            || on_segment(f - w, e);
    }
    // `w + e s = f u`: crossed with `f`, `s n = f × w`, and with `e`, `u n = e × w`, along `n`.
    let squared = n.length_squared();
    let within = |x: f32| 0.0 <= x && x <= squared;
    w.dot(n) == 0.0 && within(f.cross(w).dot(n)) && within(e.cross(w).dot(n))
}

/// Where the segment from `w` to `w + e` and the one from the origin to `f` are nearest: how far
/// along each, from 0 at its first end to 1 at its second (C. Ericson, "Real-Time Collision
/// Detection", 5.1.9), but by the parts of `w` and `e` across `f`, whatever the angle between the
/// two, as [`part_across`] has it.
pub(super) fn nearest_between(w: Vec3, e: Vec3, f: Vec3) -> (f32, f32) {
    nearest_by_part(w, e, f, part_across(e, f))
}

/// [`nearest_between`], with `part`, the part of `e` across `f` by [`part_across`].
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn nearest_by_part(w: Vec3, e: Vec3, f: Vec3, part: Option<Vec3>) -> (f32, f32) {
    let (ee, ff) = (e.dot(e), f.dot(f));
    let (ew, fw) = (e.dot(w), f.dot(w));
    if ee == 0.0 {
        let u = if ff > 0.0 {
            (fw / ff).clamp(0.0, 1.0)
        } else {
            0.0
        };
        return (0.0, u);
    }
    if ff == 0.0 {
        return ((-ew / ee).clamp(0.0, 1.0), 0.0);
    }
    let ef = e.dot(f);
    let at = fw / ff;
    // Parallel, the nearest points are anywhere along both: from `a`'s first end.
    let s = match part {
        Some(part) => (-(w - f * at).dot(part) / part.length_squared()).clamp(0.0, 1.0),
        None => 0.0,
    };
    let u = at + s * (ef / ff);
    if u < 0.0 {
        ((-ew / ee).clamp(0.0, 1.0), 0.0)
    } else if u > 1.0 {
        (((ef - ew) / ee).clamp(0.0, 1.0), 1.0)
    } else {
        (s, u)
    }
}

/// The sine of the angle between two segments up to which they count as parallel: 8 roundings.
const PARALLEL: f32 = 8.0 * f32::EPSILON;

/// The part of `e` across `f`: `None` if the two are parallel, within [`PARALLEL`], or either is
/// zero.
///
/// Where two segments nearly along each other are nearest, and the way between them there, both
/// come from it, so that its rounding only moves an end of `e` by as much, and they agree. From `e`
/// and `f` themselves, the way was their cross product, off in one direction by a rounding over
/// the angle between them, and where they are nearest in another, by one over its square. Of two
/// capsules within 1e-7 rad of each other, 3% parted by ways up to 3.4 too long, and `collides` had
/// some touching that were apart.
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn part_across(e: Vec3, f: Vec3) -> Option<Vec3> {
    let part = e - f * (e.dot(f) / f.length_squared());
    (part.length_squared() > PARALLEL * PARALLEL * e.length_squared()).then_some(part)
}

/// A unit vector square on to `e`, against `vel` as far as that goes: any such, where `vel`
/// runs along `e` or is at rest, and against `vel` where `e` is zero, as for a point.
///
/// Where `vel` runs along `e` but for a rounding, the part of it across `e` is that rounding, and points
/// anywhere, along `e` too, which [`part_across`] has for none. Where there is little more of it, that is
/// still a little along `e`, so it is taken twice.
pub(super) fn across(e: Vec3, vel: Vec3) -> Vec3 {
    let Some(along) = unit(e) else {
        return against(vel);
    };
    let part = |way: Vec3| part_across(way, along).and_then(unit);
    let back = unit(-vel).and_then(part).and_then(part);
    back.unwrap_or_else(|| along.any_orthonormal_vector())
}
