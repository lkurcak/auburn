//! A capsule against a box turned another way: its casts, by a sweep of its segment, in the box's
//! frame, as a capsule's against a polyhedron are, in [`polyhedra`](super::polyhedra), and the way
//! out of the box, by the distance between them, which `collides`, `penetrates`, the casts at rest
//! and the start of a move take.
//!
//! A capsule is its segment rounded by its radius, so it touches the box where its segment comes
//! within the radius of it, and where they are nearest then is one of three:
//!
//! - One of the segment's ends, and any of the box's points: the ball at that end touches the
//!   box, by the formula of a ball against a box, [`end_touch`].
//! - A point between its ends, and one of the box's corners: the corner comes within the radius
//!   of its side, a quadratic, for the eight corners at a time.
//! - A point between its ends, and one between an edge's: its side comes within the radius of
//!   the edge's, where their lines are nearest, a division, for the four edges along an axis at
//!   a time.
//!
//! Its side reaches a face no sooner than those do: only where the segment lies along the face,
//! and then an end is as near, or the segment overhangs one of the face's edges, as near too.
//! So the first of the three is when they touch, picked by a select, with no tolerance: each is
//! worked out only where it holds, and where two meet, at an edge's end or the segment's, they
//! give the same answer. See [`Core::first_touch`].
//!
//! Most of a game's hits are an end's against a face, as a character that lands on a ramp or
//! walks into a wall: if the other end is no nearer the face's plane, the whole capsule is
//! beyond that plane as the end touches it, so nothing of it touches the box sooner, and the
//! corners and the edges aren't looked at.
//!
//! First of all, the segment is in the slabs across the box's faces, each widened by how far
//! the segment reaches across it and by the radius, no later than it touches the box: most
//! paths that miss the box miss those, [`Slabs`], and the rest start where they enter them. From
//! far away, that is good only to a rounding of how far the capsule came, so a cast that touches
//! there takes its contact again from nearby, by [`Turned::hit_from_nearby`].
//!
//! At rest, and overlapping now, the casts take `collides`' and `penetrates`' answers, the way
//! out of the box, [`segment_cuboid_way_out`]. Where no face of the box has the segment beyond it
//! by more than the radius, and the segment doesn't cross the box, that is out from the box's
//! point nearest the segment, which is one of the same three at a moment, [`Core::nearest`].
//!
//! Through the support functions, by the GJK ray cast, a capsule's `toi` against a box turned
//! another way took 1470 ns under a `Transform3d`, where it takes 128, and its `cast` 2442,
//! where it takes 195, as the 43% of `segments3d`'s pairs that overlap at the start took the way
//! out by GJK's distance before #163, and its `collides` and `penetrates` 424 and 425, where they
//! take 115 and 113.
//!
//! It is out of line, as only a capsule against a turned box needs it: the casts take it from
//! [`capsules`](super::capsules)' functions for the pairs that aren't a
//! [`RoundedPair`](super::capsules::RoundedPair), and `move_and_slide` from its casts through
//! support functions, after an `if` on [`can_be_pair`].

use crate::{Vec3, Vec4};
use crate::algorithm::toi::FAR_ROUNDED;
use crate::cast::{CastHit, direction_and_speed, unit};
use crate::interactions::cast::{
    Cuboid, Form, Segment, beside_edge, point_aabb_entry, rounded_edges_touch,
};
use crate::interactions::generic::{length_and_direction, outside_aabb};
use crate::interactions::separating_axes::{
    Placed, TOLERANCE, is_far, segment_contact_point, segment_overlap, segment_penetration,
};
use crate::shape::Shape;

/// Whether shapes `S1` and `S2` can be a capsule and a box: whether one can be a box, by
/// [`Shape::BOX`], and the other isn't a point, a ball or a box by its type, by
/// [`Shape::BASIC`]. `move_and_slide` takes [`Turned::grown`] after an `if` on it, so that rustc
/// leaves the sweep out of the basic pairs' code, and a polyhedron's.
pub(super) const fn can_be_pair<S1: Shape, S2: Shape>() -> bool {
    (S1::BOX.0 && !S2::BASIC.0) || (S2::BOX.0 && !S1::BASIC.0)
}

/// A capsule and a box, whichever way each is turned: the capsule's segment, how far it is
/// rounded, and the box.
#[derive(Clone, Copy)]
pub(super) struct Turned {
    /// The capsule's segment, in the world.
    segment: Segment,
    /// The capsule's radius, and in a move, the skin too: how near the segment comes to the box
    /// where they touch.
    radius: f32,
    cuboid: Cuboid,
    /// Whether the box is `a`, and the capsule `b`: `b` moving at `-vel` is `a` moving at `vel`,
    /// with the normal out of the other shape.
    swapped: bool,
    /// How far out from the box's point where they touch `b`'s is: in a move, the skin of a box
    /// that moves against a capsule, as its point is where they would touch but for the skin.
    out: f32,
}

impl Turned {
    /// The pair of `a` and `b`, if they are a capsule and a box: `None` for any other pair.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn of(a: &Form, b: &Form) -> Option<Self> {
        match (a, b) {
            (Form::Rounded(c, r), Form::Cuboid(d)) => Some(Self::new(c, *r, d, false, 0.0)),
            (Form::Cuboid(c), Form::Rounded(d, r)) => Some(Self::new(d, *r, c, true, 0.0)),
            _ => None,
        }
    }

    /// The pair of `a`, grown by `skin`, and `b`, if they are a capsule and a box, as
    /// `move_and_slide` grows `a`: a capsule takes the skin on its radius, and a box is a box
    /// rounded by it, so the capsule's segment touches it at its radius and the skin.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn grown(a: &Form, b: &Form, skin: f32) -> Option<Self> {
        match (a, b) {
            (Form::Rounded(c, r), Form::Cuboid(d)) => Some(Self::new(c, r + skin, d, false, 0.0)),
            (Form::Cuboid(c), Form::Rounded(d, r)) => Some(Self::new(d, skin + r, c, true, skin)),
            _ => None,
        }
    }

    /// [`Turned::grown`], and a box grown by `skin` against a segment, whose segment touches it
    /// at the skin, for the way out at a move's start.
    ///
    /// A box rounded by the skin is no capsule, whose box has no width but along its segment:
    /// before #163, the way out of a capsule or a segment that a box's move starts in took it for
    /// one, along its diagonal, and the box stayed in them. A box's casts against a segment take
    /// the support functions still: the sweep's normal is the way between the nearest points, as
    /// long as the radius, and the skin is 1/256 of the box's size, so rounding turned it by
    /// 4e-5 rad, for a box falling onto a segment's side.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn grown_or_segment(a: &Form, b: &Form, skin: f32) -> Option<Self> {
        match (a, b) {
            (Form::Cuboid(c), Form::Segment(s)) => Some(Self {
                segment: *s,
                radius: skin,
                cuboid: *c,
                swapped: true,
                out: skin,
            }),
            _ => Self::grown(a, b, skin),
        }
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(capsule: &Cuboid, radius: f32, cuboid: &Cuboid, swapped: bool, out: f32) -> Self {
        // Its segment, from its center to either end, as its box has it.
        let end = capsule.in_world(capsule.half);
        Self {
            segment: Segment {
                origin: capsule.center,
                ends: [-end, end],
            },
            radius,
            cuboid: *cuboid,
            swapped,
            out,
        }
    }

    /// The capsule's velocity against the box at rest, for `a`'s `vel` against `b`.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn moving(&self, vel: Vec3) -> Vec3 {
        if self.swapped { -vel } else { vel }
    }

    /// [`Collider::toi`](crate::collider::Collider::toi) for `a`, moving at `vel`, not at rest.
    ///
    /// Each cast is inlined into its caller as far as the [`Slabs`], which most paths that miss
    /// the box miss, and the rest is one call: as calls of their own, the pair and the sweep went
    /// from each to the next through memory, read back by loads wider than the stores that wrote
    /// them, and `toi` took 1.09 times as long under a `Transform3d`.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn toi(&self, vel: Vec3) -> Option<f32> {
        Sweep::new(self, self.moving(vel))?.toi()
    }

    /// [`Collider::toi_and_exit`](crate::collider::Collider::toi_and_exit) for `a`, moving at
    /// `vel`, not at rest.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn toi_and_exit(&self, vel: Vec3) -> Option<(f32, f32)> {
        Sweep::new(self, self.moving(vel))?.toi_and_exit()
    }

    /// [`Collider::cast`](crate::collider::Collider::cast) for `a`, moving at `vel`, not at rest:
    /// when and how it first touches `b` from now on. If they overlap now, they part by the
    /// shortest move, as `penetrates` has it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn hit(&self, vel: Vec3) -> Option<CastHit> {
        let vel = self.moving(vel);
        Sweep::new(self, vel)?.hit(self, vel)
    }

    /// How far the two shapes reach, as [`Placed::size`] has it.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn size(&self) -> f32 {
        self.segment.size() + self.cuboid.size() + self.radius
    }

    /// How the capsule, moving at `vel` against the box, touches it once it has moved by `shift`,
    /// from far away: by the same sweep from their size short of that, which moves `a`, as the
    /// other casts do, so that `b` stays where it is. `None` if it doesn't first touch the box from
    /// there, by rounding: the contact is then the far sweep's.
    #[cold]
    #[inline(never)]
    fn hit_from_nearby(&self, vel: Vec3, shift: Vec3) -> Option<CastHit> {
        let (dir, _) = direction_and_speed(vel);
        let shift = shift - self.size() * dir;
        let near = if self.swapped {
            Self {
                cuboid: self.cuboid.moved(-shift),
                ..*self
            }
        } else {
            Self {
                segment: self.segment.moved(shift),
                ..*self
            }
        };
        (Sweep::new(&near, vel)?.hit(&near, vel)).filter(|hit| hit.time > 0.0)
    }
}

impl Sweep {
    /// [`Turned::toi`], for a path that is in the slabs from now on.
    #[inline(never)]
    fn toi(&self) -> Option<f32> {
        Some(self.entry()?.time())
    }

    /// [`Turned::toi_and_exit`], for a path that is in the slabs from now on.
    #[inline(never)]
    fn toi_and_exit(&self) -> Option<(f32, f32)> {
        let entry = self.entry()?.time();
        Some((entry, self.exit(entry)))
    }

    /// [`Turned::hit`], for the capsule of `pair`, whose path at `vel` against its box is in the
    /// slabs from now on.
    #[inline(never)]
    fn hit(&self, pair: &Turned, vel: Vec3) -> Option<CastHit> {
        let (sweep, b) = (self, &pair.cuboid);
        let in_world =
            |normal: Vec3, point: Vec3| (b.in_world(normal), b.center + b.in_world(point));
        // When, the normal out of the box, the box's point where they touch, and how far the
        // capsule has moved by then.
        let (time, (normal, point), shift) = match sweep.entry()? {
            Touch::At(time, first) => {
                let shift = time * vel;
                if is_far(shift, pair.size(), FAR_ROUNDED)
                    && let Some(hit) = pair.hit_from_nearby(vel, shift)
                {
                    return Some(CastHit { time, ..hit });
                }
                let point = sweep.point(time, &first);
                (time, in_world(first.normal, point), shift)
            }
            Touch::Now(normal, point) => match way_out_and_point(pair) {
                Some((normal, point, shift)) => (0.0, (normal, point), shift),
                // Apart by a rounding, where the sweep has them touch.
                None => (0.0, in_world(normal, point), Vec3::ZERO),
            },
        };
        let point = point + pair.out * normal;
        Some(if pair.swapped {
            // The capsule, moving the other way, against the box, where it is: so the box has
            // moved the other way where they touch.
            CastHit {
                time,
                normal: -normal,
                point: point - shift,
            }
        } else {
            CastHit {
                time,
                normal,
                point,
            }
        })
    }
}

/// A capsule's segment in a box's frame: from the box's center to its middle, and from its middle
/// to its second end.
#[derive(Clone, Copy)]
struct Core {
    middle: Vec3,
    half: Vec3,
}

impl Core {
    /// Segment `a` in the frame of box `b`.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn of(a: &Segment, b: &Cuboid) -> Self {
        let [p, q] = a.ends;
        Self {
            // From the box's center to the segment's origin first, so that it is as precise far
            // from the world's origin as near it.
            middle: b.turned_in(a.origin - b.center + 0.5 * (p + q)),
            half: b.turned_in(0.5 * (q - p)),
        }
    }

    /// The segment moved by `shift`.
    fn moved(&self, shift: Vec3) -> Self {
        Self {
            middle: self.middle + shift,
            ..*self
        }
    }

    /// Its ends.
    fn ends(&self) -> [Vec3; 2] {
        [self.middle - self.half, self.middle + self.half]
    }

    /// Where it is nearest the box of half size `half_b`, which it doesn't cross: the way from
    /// the box's point to its own, and the box's point.
    ///
    /// The least of three distances, as [`Core::first_touch`] has the touches: an end's from the
    /// box; a corner's from its side, where the corner is square on to it between its ends; and
    /// its side's from an edge's, along the cross product of the two, where their lines are
    /// nearest between the ends of both. The box's nearest point is inside a face only where the
    /// segment lies along the face, and then an end is as near, or the segment overhangs one of
    /// the face's edges, as near too.
    ///
    /// Where two of them are as near within a rounding, as an end and the side beside it, the
    /// distance is flat across from one to the other, but the way isn't: it turns by the square
    /// root of the rounding over the distance. So rounding picked the end, 2e-8 nearer in the
    /// square of their distance, 0.49, where the side is nearest, and the way out was 7.8e-4 rad
    /// off, in one case of 3D's randomized suite in 300,000. There, it takes whichever of them
    /// has the shapes the further apart along its way, as the casts do (#159): along the nearest
    /// one's, they are as far apart as it is, and along any other's, less.
    fn nearest(&self, half_b: Vec3) -> (Vec3, Vec3) {
        let [p, q] = self.ends();
        let e = q - p;
        let (out_p, out_q) = (outside_aabb(p, half_b), outside_aabb(q, half_b));
        let (by_p, by_q) = (out_p.length_squared(), out_q.length_squared());
        let (by_corner, corner) = corners_near_side(p, e, half_b);
        let (by_side, edge) = side_near_edges(p, e, half_b);
        let least = by_p.min(by_q).min(by_corner).min(by_side);
        // A rounding of the square of the distance: of the distance times how far the shapes
        // reach from the box's center, and the distance more.
        let size = p.abs().max(q.abs()).max(half_b).max_element();
        let distance = least.sqrt();
        let close = least + 64.0 * f32::EPSILON * distance * (size + distance);
        let ties = Vec4::new(by_p, by_q, by_corner, by_side).cmple(Vec4::splat(close));
        let features = NearestFeatures {
            p,
            q,
            e,
            half_b,
            out_p,
            out_q,
            corner,
            edge,
        };
        if ties.bitmask().count_ones() > 1 {
            return features.furthest_apart(ties.bitmask());
        }
        if least == by_p {
            features.way(0)
        } else if least == by_q {
            features.way(1)
        } else if least == by_corner {
            features.way(2)
        } else {
            features.way(3)
        }
    }

    /// Where it meets the box of half size `half_b`, if it does, the middle of where: in each of
    /// the box's slabs, widened by `tolerance`, if `across` is `None`. If it is an axis and a
    /// side of it, where it meets the box's face there: where it is within `tolerance` of the
    /// face's plane, moved onto it, in the other two slabs as it is, as a capsule's segment
    /// meets a polyhedron's face.
    fn meets(&self, half_b: Vec3, tolerance: f32, across: Option<(usize, f32)>) -> Option<Vec3> {
        let [mut p, mut q] = self.ends();
        // From `p`, as a fraction of the way to `q`.
        let (mut from, mut to) = (0.0f32, 1.0f32);
        if let Some((axis, side)) = across {
            // Within `tolerance` of the plane, and moved onto it, which keeps the fractions.
            let plane = side * half_b[axis];
            let (gap_p, gap_q) = (side * (p[axis] - plane), side * (q[axis] - plane));
            let slope = gap_q - gap_p;
            let (u, w) = ((-tolerance - gap_p) / slope, (tolerance - gap_p) / slope);
            let (u, w) = if u < w { (u, w) } else { (w, u) };
            let (u, w) = if slope == 0.0 {
                let all = if gap_p.abs() <= tolerance {
                    f32::INFINITY
                } else {
                    f32::NEG_INFINITY
                };
                (-all, all)
            } else {
                (u, w)
            };
            (from, to) = (from.max(u), to.min(w));
            (p[axis], q[axis]) = (plane, plane);
        }
        let e = q - p;
        for k in 0..3 {
            let widened = match across {
                Some((axis, _)) if axis != k => 0.0,
                _ => tolerance,
            };
            let (lo, hi) = (-half_b[k] - widened - p[k], half_b[k] + widened - p[k]);
            let (u, w) = (lo / e[k], hi / e[k]);
            let (u, w) = if u < w { (u, w) } else { (w, u) };
            // Square on to the axis, in the slab all along, or nowhere.
            let all = if (lo <= 0.0) & (hi >= 0.0) {
                f32::INFINITY
            } else {
                f32::NEG_INFINITY
            };
            let (u, w) = if e[k] == 0.0 { (-all, all) } else { (u, w) };
            (from, to) = (from.max(u), to.min(w));
        }
        (from <= to).then(|| p + e * (0.5 * (from + to)))
    }

    /// How far it goes along the unit vector `dir`, from now on, until it first comes within
    /// `radius` of the box of half size `half_b`, which it doesn't cross now, and how they touch
    /// then: `None` if never, and no way at all if it is within the radius now.
    ///
    /// The first of its ends' touches, by [`end_touch`], of the box's corners' with its side, and
    /// of its side's with the box's edges'. If the end that touches first does on a face, and the
    /// other end is no nearer that face's plane, that is the first of them all, as the whole
    /// capsule is beyond the plane then.
    ///
    /// Where two of them come within a rounding of each other, as its end's and a corner's with
    /// its side beside that end, or its side's with an edge nearly along it, rounding can put
    /// first the one whose normal is turned from the other's, by up to the square root of that
    /// over the radius, and the plane across it cuts into the two by that times their length: a
    /// box's corner 2.3e-4 along a capsule's side from where its end begins had the end's normal,
    /// 1.1e-4 rad off, whose plane cut 3.1 of the box's skins into a capsule 150 times its size.
    /// Which of the two is first is no test of that: along a path that grazes the box, they are
    /// a rounding over its slant apart, more than any tolerance. So the normal is held to what
    /// makes it right, how far apart it has the two: at the touch, the right one has them the
    /// radius apart, and any other less. Short of that by more than `tolerance`, the touch is by
    /// the way between their nearest points there, as [`Core::nearest`] has it, which weighs such
    /// ties by the same, [`Core::further_apart`].
    fn first_touch(&self, dir: Vec3, radius: f32, half_b: Vec3, tolerance: f32) -> Option<First> {
        let [p, q] = self.ends();
        let e = q - p;
        let (by_p, by_q) = (
            end_touch(p, dir, radius, half_b),
            end_touch(q, dir, radius, half_b),
        );
        // The end that touches first, how far outside the box it is then, along each axis, and
        // the way from it to the other end.
        let ((by_end, out), end, towards) = if by_q.0 < by_p.0 {
            (by_q, q, -e)
        } else {
            (by_p, p, e)
        };
        let outside = out.cmpne(Vec3::ZERO).bitmask();
        let on_face = outside.is_power_of_two() && towards.dot(out) >= 0.0;
        // Within the radius now, or first of all on a face: nothing touches sooner.
        if by_end == 0.0 || (by_end.is_finite() && on_face) {
            let at = end + dir * by_end;
            let normal = if on_face {
                Vec3::AXES[outside.trailing_zeros() as usize].copysign(out)
            } else {
                unit(out).unwrap_or(-dir)
            };
            return Some(First {
                along: by_end,
                normal,
                point: at - out,
            });
        }
        let (by_corner, corner) = corners_touch_side(p, e, -dir, radius, half_b);
        let (by_side, edge) = side_touches_edges(p, e, dir, radius, half_b);
        let along = by_end.min(by_corner).min(by_side);
        if !along.is_finite() {
            return None;
        }
        let from = p + dir * along;
        let (on_core, on_b) = if along == by_side {
            edge.nearest_between(half_b, from, e)
        } else if along == by_corner {
            let corner = corner_of(half_b, corner);
            let u = ((corner - from).dot(e) / e.length_squared()).clamp(0.0, 1.0);
            (from + e * u, corner)
        } else {
            let at = end + dir * along;
            (at, at - out)
        };
        let normal = unit(on_core - on_b).unwrap_or(-dir);
        // How far apart along the normal, out of the box, the segment is from it. Within the
        // radius now, they are nearer, and the way out is `way_out_and_point`'s.
        let lower = e.dot(normal);
        let lower = if lower < 0.0 { lower } else { 0.0 };
        let apart = from.dot(normal) + lower - half_b.dot(normal.abs());
        if along > 0.0
            && apart < radius - tolerance
            && let Some((normal, point)) = self.moved(dir * along).further_apart(half_b, apart)
        {
            return Some(First {
                along,
                normal,
                point,
            });
        }
        Some(First {
            along,
            normal,
            point: on_b,
        })
    }

    /// The unit vector along the way between the segment's and the nearest points of the box of
    /// half size `half_b`, and the box's, if it has the two further apart than `apart`, as a
    /// touch's normal did that fell short of what they are.
    ///
    /// Out of line and cold: one first touch in 9000 of the randomized suite's takes it, and
    /// each is within `tolerance` of the radius after. For a quarter of them, no other touch
    /// comes within `tolerance` of the first: the path grazes, or the normal is the difference
    /// of two points far along a capsule many times as long as its radius, a rounding of its
    /// length off. It is handed no touch, which would be made ready for it in memory on every
    /// pass, taken or not.
    #[cold]
    #[inline(never)]
    fn further_apart(&self, half_b: Vec3, apart: f32) -> Option<(Vec3, Vec3)> {
        let (way, point) = self.nearest(half_b);
        let [p, q] = self.ends();
        let normal = unit(way)?;
        (p.dot(normal).min(q.dot(normal)) - half_b.dot(normal.abs()) > apart)
            .then_some((normal, point))
    }
}

/// How a capsule's segment first touches a box, as [`Core::first_touch`] finds it: how far along
/// its way, the contact's unit normal out of the box, and a point of the box where they touch,
/// both in its frame.
#[derive(Clone, Copy)]
struct First {
    along: f32,
    normal: Vec3,
    point: Vec3,
}

/// How far a ball of `radius` at `p`, one of a capsule's ends, goes along the unit vector `dir`,
/// from now on, until it first touches the box of half size `half_b`, and how far outside the box
/// its center is then, along each axis: infinite if never, and 0 if it touches it now.
///
/// A ball's cast against a box that doesn't turn, as the basic pairs have it, in
/// [`ball_cuboid_touch`](super::cast::ball_cuboid_touch): its center enters the box widened by the
/// radius, in front of a face, or beside an edge or a corner, where it goes on to the capsules
/// around the edges there.
#[cfg_attr(not(debug_assertions), inline(always))]
fn end_touch(p: Vec3, dir: Vec3, radius: f32, half_b: Vec3) -> (f32, Vec3) {
    const NEVER: (f32, Vec3) = (f32::INFINITY, Vec3::ZERO);
    let out = outside_aabb(p, half_b);
    if out.length_squared() <= radius * radius {
        return (0.0, out);
    }
    let Some((along, _)) = point_aabb_entry(p, half_b + radius, dir) else {
        return NEVER;
    };
    let at = p + dir * along;
    let along = if beside_edge(at, half_b) {
        match rounded_edges_touch(p, half_b, radius, dir, at) {
            Some(along) => along,
            None => return NEVER,
        }
    } else {
        along
    };
    (along, outside_aabb(p + dir * along, half_b))
}

/// One of a box's twelve edges: the axis it runs along, and which of the four along that axis
/// it is, by [`SIDES`].
#[derive(Clone, Copy)]
struct Edge {
    axis: usize,
    lane: usize,
}

/// On which side of a box its four edges along an axis are, in turn, along the next axis, and
/// along the one after: and its corners on either side along z, along x and y.
const SIDES: [Vec4; 2] = [
    Vec4::new(-1.0, 1.0, -1.0, 1.0),
    Vec4::new(-1.0, -1.0, 1.0, 1.0),
];

/// The corner `corner` of the box of half size `half_b`: the four on its lower side along z, by
/// [`SIDES`], then the four on the other.
/// What [`Core::nearest`] finds of the segment from `p` to `q`, along `e`, and the box of half size
/// `half_b`: how far each end is outside the box, and the corner and the edge whose sides may be
/// nearest.
struct NearestFeatures {
    p: Vec3,
    q: Vec3,
    e: Vec3,
    half_b: Vec3,
    out_p: Vec3,
    out_q: Vec3,
    corner: usize,
    edge: Edge,
}

impl NearestFeatures {
    /// The way from the box's point to the segment's, and the box's point, where they are
    /// nearest if they are nearest by `feature`: `p`, the other end, the corner or the edge, in
    /// that order.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn way(&self, feature: u32) -> (Vec3, Vec3) {
        let (p, e, half_b) = (self.p, self.e, self.half_b);
        match feature {
            0 => (self.out_p, p - self.out_p),
            1 => (self.out_q, self.q - self.out_q),
            2 => {
                let corner = corner_of(half_b, self.corner);
                let inverse = 1.0 / e.length_squared();
                let across = p - corner;
                let across = across - e * (across.dot(e) * inverse);
                // Again, so that what is left along the segment is a rounding of the way's own
                // length, not of the corner's distance from its end.
                (across - e * (across.dot(e) * inverse), corner)
            }
            _ => self.edge.way_to_side(half_b, p, e),
        }
    }

    /// [`NearestFeatures::way`] of whichever of the features in the bitmask `ties` has the segment
    /// and the box the further apart along its way, and of two that have them as far apart, as
    /// the ends over a face do, the nearer.
    #[cold]
    #[inline(never)]
    fn furthest_apart(&self, ties: u32) -> (Vec3, Vec3) {
        let (p, q) = (self.p, self.q);
        let apart = |way: Vec3| {
            let n = way.normalize_or_zero();
            p.dot(n).min(q.dot(n)) - self.half_b.dot(n.abs())
        };
        (0..4)
            .filter(|feature| ties & (1 << feature) != 0)
            .map(|feature| self.way(feature))
            .max_by(|x, y| {
                let by = |way: Vec3| (apart(way), -way.length_squared());
                let ((x_apart, x_near), (y_apart, y_near)) = (by(x.0), by(y.0));
                x_apart.total_cmp(&y_apart).then(x_near.total_cmp(&y_near))
            })
            .expect("the least is among the ties")
    }
}

fn corner_of(half_b: Vec3, corner: usize) -> Vec3 {
    let side = if corner < 4 { -1.0 } else { 1.0 };
    half_b * Vec3::new(SIDES[0].to_array()[corner % 4], SIDES[1].to_array()[corner % 4], side)
}

impl Edge {
    /// Its middle, for the box of half size `half_b`.
    fn middle(self, half_b: Vec3) -> Vec3 {
        let (j, k) = ((self.axis + 1) % 3, (self.axis + 2) % 3);
        let mut middle = Vec3::ZERO;
        middle[j] = SIDES[0].to_array()[self.lane] * half_b[j];
        middle[k] = SIDES[1].to_array()[self.lane] * half_b[k];
        middle
    }

    /// The points nearest each other of the segment from `p` along `e` and of the edge, each
    /// kept to its own, for two that aren't parallel: the segment's and the edge's.
    fn nearest_between(self, half_b: Vec3, p: Vec3, e: Vec3) -> (Vec3, Vec3) {
        let (i, half) = (self.axis, half_b[self.axis]);
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let middle = self.middle(half_b);
        let w = p - middle;
        // Where their lines are nearest, along the segment, from what is across the edge alone,
        // then the edge's nearest to that, and the segment's nearest to that.
        let across = w[j] * e[j] + w[k] * e[k];
        let v = (-across / (e[j] * e[j] + e[k] * e[k])).clamp(0.0, 1.0);
        let u = (w[i] + v * e[i]).clamp(-half, half);
        let v = (((u - w[i]) * e[i] - across) / e.length_squared()).clamp(0.0, 1.0);
        let mut on_edge = middle;
        on_edge[i] = u;
        (p + e * v, on_edge)
    }

    /// The way from the edge's line to the line of the segment from `p` along `e`, for two that
    /// aren't parallel, and the edge's point where they are nearest: along the cross product of
    /// the two, so square on to both to the bit, where from the points themselves, rounding in
    /// how far along each they are turns it, by 1e-3 rad for segments 6 long 5e-4 apart, as for
    /// two segments in [`capsules`](super::capsules).
    fn way_to_side(self, half_b: Vec3, p: Vec3, e: Vec3) -> (Vec3, Vec3) {
        let (i, half) = (self.axis, half_b[self.axis]);
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let middle = self.middle(half_b);
        let w = p - middle;
        let mut m = Vec3::ZERO;
        (m[j], m[k]) = (-e[k], e[j]);
        let inverse = 1.0 / m.length_squared();
        let v = -(w[j] * e[j] + w[k] * e[k]) * inverse;
        let mut on_edge = middle;
        on_edge[i] = (w[i] + v * e[i]).clamp(-half, half);
        (m * (w.dot(m) * inverse), on_edge)
    }
}

/// How far each of four points, at `p` from a ball's center, the square of whose radius is `r2`,
/// goes along `v`, of length squared `a`, from now on, until it first comes within the ball, in
/// units of `v`'s length: infinite if never, and 0 if it is within it now.
///
/// The quadratic of a polyhedron's sweep, `entry` in [`polyhedra`](super::polyhedra), which
/// stays precise however far away the point starts, and along a graze, in vectors of four: as arrays,
/// LLVM made each lane's selects branches, with a square root and a division of its own, and a
/// capsule's `toi` took 1.28 times as long.
#[cfg_attr(not(debug_assertions), inline(always))]
fn entries([x, y, z]: [Vec4; 3], v: Vec3, a: f32, r2: f32) -> Vec4 {
    let b = x * v.x + y * v.y + z * v.z;
    let c = x * x + y * y + z * z - r2;
    let cross = [y * v.z - z * v.y, z * v.x - x * v.z, x * v.y - y * v.x];
    let discriminant = a * r2 - (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]);
    let far = discriminant.sqrt() - b;
    let along = (c / far).min(far * (1.0 / a));
    let ahead = b.cmplt(Vec4::ZERO) & discriminant.cmpge(Vec4::ZERO);
    let ahead = Vec4::select(ahead, along, Vec4::INFINITY);
    Vec4::select(c.cmple(Vec4::ZERO), Vec4::ZERO, ahead)
}

/// The least of `first` and of the four numbers `along`, of group `group`, with where it is:
/// its group and its lane.
#[cfg_attr(not(debug_assertions), inline(always))]
fn least(first: (f32, usize, usize), along: Vec4, group: usize) -> (f32, usize, usize) {
    let least = along.min_element();
    if least < first.0 {
        (least, group, along.min_position())
    } else {
        first
    }
}

/// How far the corners of the box of half size `half_b` go along the unit vector `dir`, from now
/// on, until one first comes within `radius` of the segment from `p` along `e`, between its
/// ends, and which: infinite if never, and 0 if one is within it now. Four at a time.
///
/// A corner is within the capsule round the segment only once it is within the cylinder round
/// its line, so it reaches the capsule's side only there, if it is then between the ends: past
/// an end, it reaches the ball at that end first, which is the end's to touch. Across the line,
/// it is [`entries`] at a speed of less than 1.
fn corners_touch_side(p: Vec3, e: Vec3, dir: Vec3, radius: f32, half_b: Vec3) -> (f32, usize) {
    let (r2, inverse) = (radius * radius, 1.0 / e.length_squared());
    // Along the segment, as a fraction of it, how fast the corners go, and across it.
    let rate = dir.dot(e) * inverse;
    let dir_across = dir - e * rate;
    let a = dir_across.length_squared();
    let (x, y) = (SIDES[0] * half_b.x - p.x, SIDES[1] * half_b.y - p.y);
    let mut first = (f32::INFINITY, 0, 0);
    for (group, side) in [-1.0, 1.0].into_iter().enumerate() {
        let z = Vec4::splat(side * half_b.z - p.z);
        let at = (x * e.x + y * e.y + z * e.z) * inverse;
        let across = [x - at * e.x, y - at * e.y, z - at * e.z];
        let along = entries(across, dir_across, a, r2);
        let at = at + along * rate;
        let between = at.cmpge(Vec4::ZERO) & at.cmple(Vec4::ONE);
        first = least(first, Vec4::select(between, along, Vec4::INFINITY), group);
    }
    (first.0, 4 * first.1 + first.2)
}

/// How far the segment from `p` along `e` goes along the unit vector `dir`, from now on, until
/// its side first comes within `radius` of the side of one of the edges of the box of half size
/// `half_b`, where they are nearest between the ends of both, and which: infinite if never, and
/// 0 if it is within one now. The four edges along an axis at a time.
///
/// Two lines not parallel are nearest across the cross product of their directions, which for
/// an edge along an axis is the segment's vector, turned a quarter turn across that axis: the
/// segment comes within the radius of the edge where the gap between their lines along it closes
/// to the radius. Where they are nearest then, if between both one's ends, they touch there.
/// The edges parallel to the segment, and their ends, are the corners' and the ends' to touch:
/// along one, the cross product is zero, and where they are nearest isn't a number.
fn side_touches_edges(p: Vec3, e: Vec3, dir: Vec3, radius: f32, half_b: Vec3) -> (f32, Edge) {
    let (p, e, d, h) = (p.to_array(), e.to_array(), dir.to_array(), half_b.to_array());
    let mut first = (f32::INFINITY, 0, 0);
    for i in 0..3 {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        // The axis crossed with the segment's vector, and its length squared.
        let (mj, mk) = (-e[k], e[j]);
        let mm = mj * mj + mk * mk;
        let (speed, reach) = (mj * d[j] + mk * d[k], radius * mm.sqrt());
        // From each edge's line to the segment's first end, across the axis.
        let (wj, wk) = (p[j] - SIDES[0] * h[j], p[k] - SIDES[1] * h[k]);
        // The gap between the lines, beyond the radius, and how fast it closes, both times the
        // cross product's length.
        let gap = wj * mj + wk * mk;
        let closing = Vec4::select(
            gap.cmplt(Vec4::ZERO),
            Vec4::splat(speed),
            Vec4::splat(-speed),
        );
        let gap = gap.abs() - reach;
        let time = Vec4::select(closing.cmpgt(Vec4::ZERO), gap / closing, Vec4::INFINITY);
        let time = Vec4::select(gap.cmple(Vec4::ZERO), Vec4::ZERO, time);
        // Where the lines are nearest then: how far along the segment, as a fraction of it, and
        // along the edge, from its middle.
        let (wi, wj, wk) = (p[i] + time * d[i], wj + time * d[j], wk + time * d[k]);
        let v = (wj * e[j] + wk * e[k]) * (-1.0 / mm);
        let u = wi + v * e[i];
        let between = u.abs().cmple(Vec4::splat(h[i])) & v.cmpge(Vec4::ZERO) & v.cmple(Vec4::ONE);
        first = least(first, Vec4::select(between, time, Vec4::INFINITY), i);
    }
    let edge = Edge {
        axis: first.1,
        lane: first.2,
    };
    (first.0, edge)
}

/// The least square of how far the corners of the box of half size `half_b` are from the
/// segment from `p` along `e`, between its ends, and which: infinite if none is square on to it
/// there. Four at a time, as [`corners_touch_side`] has them.
fn corners_near_side(p: Vec3, e: Vec3, half_b: Vec3) -> (f32, usize) {
    let inverse = 1.0 / e.length_squared();
    let (x, y) = (SIDES[0] * half_b.x - p.x, SIDES[1] * half_b.y - p.y);
    let mut first = (f32::INFINITY, 0, 0);
    for (group, side) in [-1.0, 1.0].into_iter().enumerate() {
        let z = Vec4::splat(side * half_b.z - p.z);
        let at = (x * e.x + y * e.y + z * e.z) * inverse;
        let (x, y, z) = (x - at * e.x, y - at * e.y, z - at * e.z);
        let between = at.cmpge(Vec4::ZERO) & at.cmple(Vec4::ONE);
        let squared = x * x + y * y + z * z;
        first = least(first, Vec4::select(between, squared, Vec4::INFINITY), group);
    }
    (first.0, 4 * first.1 + first.2)
}

/// The least square of how far the side of the segment from `p` along `e` is from the side of
/// one of the edges of the box of half size `half_b`, where their lines are nearest between the
/// ends of both, and which: infinite if they are nowhere so. The four edges along an axis at a
/// time, as [`side_touches_edges`] has them: along the cross product of the axis and the
/// segment's vector, which leaves out the edges parallel to the segment, whose ends are the
/// corners' and the segment's to be nearest.
fn side_near_edges(p: Vec3, e: Vec3, half_b: Vec3) -> (f32, Edge) {
    let (p, e, h) = (p.to_array(), e.to_array(), half_b.to_array());
    let mut first = (f32::INFINITY, 0, 0);
    for i in 0..3 {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        // The axis crossed with the segment's vector, and the reciprocal of its length squared:
        // infinite along one parallel to the segment, where where they are nearest isn't a
        // number.
        let (mj, mk) = (-e[k], e[j]);
        let inverse = 1.0 / (mj * mj + mk * mk);
        // From each edge's line to the segment's first end, across the axis, and how far apart
        // the lines are along the cross product, times its length.
        let (wj, wk) = (p[j] - SIDES[0] * h[j], p[k] - SIDES[1] * h[k]);
        let gap = wj * mj + wk * mk;
        // Where they are nearest: how far along the segment, as a fraction of it, and along the
        // edge, from its middle.
        let v = (wj * e[j] + wk * e[k]) * -inverse;
        let u = p[i] + v * e[i];
        let between = u.abs().cmple(Vec4::splat(h[i])) & v.cmpge(Vec4::ZERO) & v.cmple(Vec4::ONE);
        first = least(first, Vec4::select(between, gap * gap * inverse, Vec4::INFINITY), i);
    }
    let edge = Edge {
        axis: first.1,
        lane: first.2,
    };
    (first.0, edge)
}

/// When a capsule's segment, rounded by a radius and moving, is in every slab across a box's
/// faces, each widened by how far the segment reaches across it and by the radius: from when to
/// when, over all of time. With them, the axis and the side of the box of the slab that has them
/// the furthest apart now, or the least far in each other. All in the box's frame.
///
/// The segment is within the radius of the box only while it is in them all, as each holds
/// every move that puts the segment within the radius of the box across it.
#[derive(Clone, Copy)]
struct Slabs {
    entry: f32,
    exit: f32,
    apart: (usize, f32),
}

impl Slabs {
    /// The slabs for `core`, rounded by `radius`, moving at `vel`, against the box of half size
    /// `half_b`: `None` if it is never in all of them.
    ///
    /// Along an axis it doesn't move along, the reciprocal of its velocity is infinite, and so
    /// is the time to each side of the slab, either way round as it is in the slab or not: on a
    /// side of it, 0 × ∞ is NaN, which is skipped, as it touches that side all along.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn of(core: &Core, radius: f32, half_b: Vec3, vel: Vec3) -> Option<Self> {
        let reach = half_b + core.half.abs();
        let apart = (core.middle.abs() - reach).to_array();
        let side = (reach + radius).copysign(vel);
        let inv = vel.recip();
        let near = ((-side - core.middle) * inv).to_array();
        let far = ((side - core.middle) * inv).to_array();
        let (mut entry, mut exit, mut furthest) =
            (f32::NEG_INFINITY, f32::INFINITY, (f32::NEG_INFINITY, 0));
        for k in 0..3 {
            if near[k] > entry {
                entry = near[k];
            }
            if far[k] < exit {
                exit = far[k];
            }
            if apart[k] > furthest.0 {
                furthest = (apart[k], k);
            }
        }
        // Never in all of them, or not a number, from a velocity that isn't.
        if entry.partial_cmp(&exit).is_none_or(|order| order.is_gt()) {
            return None;
        }
        let axis = furthest.1;
        Some(Self {
            entry,
            exit,
            apart: (axis, 1.0f32.copysign(core.middle[axis])),
        })
    }
}

/// A capsule's cast against a box turned another way: its segment, in the box's frame, rounded
/// by its radius, moving at a velocity.
///
/// The segment touches the box no sooner than it enters the [`Slabs`], so the cast starts where
/// it does, and looks on from there for when it first comes within the radius of the box, by
/// [`Core::first_touch`]: a path from far away is then as precise as one from nearby, as each
/// of its quadratics takes the square of how far the segment is from the box. In the slabs now,
/// it starts where it is, and overlaps the box now if it crosses it, or is within the radius.
struct Sweep {
    core: Core,
    radius: f32,
    half_b: Vec3,
    /// The velocity's direction, a unit vector in the box's frame, and how fast.
    dir: Vec3,
    speed: f32,
    slabs: Slabs,
    /// How far apart along the way two touches are within a rounding of each other.
    tolerance: f32,
}

/// How a capsule first touches a box from now on, as [`Sweep::entry`] finds it.
enum Touch {
    /// They overlap now: `cast` parts them by the shortest move. With a unit normal out of the
    /// box, and a point of the box that the capsule holds, both in its frame, for a pair that
    /// only rounding has overlap.
    Now(Vec3, Vec3),
    /// At a time, and how.
    At(f32, First),
}

impl Touch {
    fn time(&self) -> f32 {
        match self {
            Touch::Now(..) => 0.0,
            Touch::At(time, _) => *time,
        }
    }
}

impl Sweep {
    /// The sweep of `pair`'s capsule, moving at `vel`, not at rest, against its box: `None` if
    /// it is never in the slabs from now on, so that it never touches the box.
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn new(pair: &Turned, vel: Vec3) -> Option<Self> {
        let b = &pair.cuboid;
        let core = Core::of(&pair.segment, b);
        let vel = b.turned_in(vel);
        let slabs = Slabs::of(&core, pair.radius, b.half, vel).filter(|slabs| slabs.exit >= 0.0)?;
        let (dir, speed) = direction_and_speed(vel);
        // A rounding of the shapes' sizes, and of where the segment is, far from the box.
        let size = 2.0 * b.half.max_element() + pair.radius;
        let far = (core.middle.abs() + core.half.abs()).max_element();
        Some(Self {
            core,
            radius: pair.radius,
            half_b: b.half,
            dir,
            speed,
            slabs,
            tolerance: TOLERANCE * size + 16.0 * f32::EPSILON * far,
        })
    }

    /// The segment at `time`, and its [`Core::first_touch`] from there along `dir`, the
    /// velocity's direction or the other way.
    fn first_touch(&self, time: f32, dir: Vec3) -> Option<First> {
        let at = self.core.moved(self.dir * (time * self.speed));
        at.first_touch(dir, self.radius, self.half_b, self.tolerance)
    }

    /// When the segment first touches the box from now on, and how: `None` if never.
    fn entry(&self) -> Option<Touch> {
        let entry = self.slabs.entry;
        if entry > 0.0 {
            let first = self.first_touch(entry, self.dir)?;
            return Some(Touch::At(entry + first.along / self.speed, first));
        }
        // In the slabs now: across the box, or within the radius of it, or on its way to it.
        if let Some(point) = self.core.meets(self.half_b, 0.0, None) {
            let (axis, side) = self.slabs.apart;
            return Some(Touch::Now(Vec3::AXES[axis] * side, point));
        }
        let first = self.first_touch(0.0, self.dir)?;
        Some(if first.along > 0.0 {
            Touch::At(first.along / self.speed, first)
        } else {
            Touch::Now(first.normal, first.point)
        })
    }

    /// The box's point where the segment touches it at `time`, as `first` has it, or the middle
    /// of where, if the normal is a face's: the segment may lie along the face then, and touch it
    /// all along, where, moved back across the face by the radius, it is within a rounding of the
    /// face's plane, and over the face. Past the face's edges at both ends, it touched them first,
    /// by its side, and `first` has one of the two points where it crosses them.
    ///
    /// That rounding is of the capsule's size and of where the shapes are, not of the box's
    /// size, as the sweep's is: an upright character on a slope 100 wide, at 30°, touches it at
    /// the bottom of its end, where the part of its segment within 1e-5 of the slope's size of
    /// the plane had its middle 2.9e-4 up the slope from there.
    fn point(&self, time: f32, first: &First) -> Vec3 {
        let across = first.normal.abs();
        let axis = across.max_position();
        // Within a rounding of the axis: a unit vector's length is good to about 1e-7.
        if across[axis] < 1.0 - 1e-6 {
            return first.point;
        }
        let core = &self.core;
        let reach = (core.middle.abs() + core.half.abs() + self.half_b).max_element();
        let size = 2.0 * core.half.length() + self.radius;
        let tolerance = TOLERANCE * size + 8.0 * f32::EPSILON * reach;
        let face = (axis, 1.0f32.copysign(first.normal[axis]));
        let shift = self.dir * (time * self.speed) - first.normal * self.radius;
        (core.moved(shift))
            .meets(self.half_b, tolerance, Some(face))
            .unwrap_or(first.point)
    }

    /// When the segment last touches the box, if it first touches it at `entry`: back from where
    /// it leaves the slabs, to when it first touches the box that way round.
    fn exit(&self, entry: f32) -> f32 {
        let exit = self.slabs.exit;
        if !exit.is_finite() {
            return exit;
        }
        // A graze, which it enters and leaves at once, that rounding has it miss on the way back.
        (self.first_touch(exit, -self.dir))
            .map_or(entry, |first| (exit - first.along / self.speed).max(entry))
    }
}

/// Whether a face of box `b` has segment `a` more than `radius` beyond it, which parts them at
/// once, as an axis of a polyhedron's does: the box a character stands on, by its skin, and most
/// of those around it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn beyond_a_face(a: &Segment, b: &Cuboid, radius: f32) -> bool {
    let core = Core::of(a, b);
    (core.middle.abs() - (core.half.abs() + b.half)).max_element() > radius
}

/// How near a segment and a box touch but for a rounding, as a fraction of their size.
const TOUCHING: f32 = 16.0 * f32::EPSILON;

/// How a capsule's segment, `a`, rounded by `radius`, overlaps a box, `b`, as [`overlap`] finds
/// it: each with the unit normal out of `b`, and how far to move `a` along it to part them.
enum Overlap {
    /// The segment crosses the box.
    Crosses(Vec3, f32),
    /// The segment is outside the box, within `radius` of it: with the box's point nearest it,
    /// where they touch once `a` is out.
    Near(Vec3, f32, Vec3),
}

/// How segment `a`, rounded by `radius`, overlaps box `b`, if it does (touching counts), all in
/// the world, for a segment that no face of the box has beyond it by more than the radius: by the
/// separating axis test, if the segment crosses the box, and otherwise by [`Core::nearest`].
///
/// Where they touch but for a rounding, as a box's own `cast` leaves it on a segment, the way from
/// one nearest point to the other is that rounding, which points anywhere, so its normal is the
/// separating axis test's too: by the way's, `move_and_slide` moved a box that touched a segment up
/// to the skin into it, on 1 in 190, and on through it with no hit on 5 in a million.
#[cfg_attr(not(debug_assertions), inline(always))]
fn overlap(a: &Segment, b: &Cuboid, radius: f32) -> Option<Overlap> {
    if segment_overlap(a, b) {
        let (normal, depth) = segment_penetration(a, b);
        return Some(Overlap::Crosses(normal, depth + radius));
    }
    let core = Core::of(a, b);
    let (way, on_b) = core.nearest(b.half);
    let rounding = TOUCHING * (core.half.abs() + b.half).max_element();
    let (distance, normal) = match length_and_direction(way) {
        Some((distance, normal)) if distance > rounding => (distance, b.in_world(normal)),
        way => (way.map_or(0.0, |(distance, _)| distance), segment_penetration(a, b).0),
    };
    (distance <= radius)
        .then(|| Overlap::Near(normal, radius - distance, b.center + b.in_world(on_b)))
}

impl Turned {
    /// How to part `a` from `b` by the shortest move, if they overlap (touching counts): the unit
    /// normal out of `b`, and how far, as [`segment_cuboid_way_out`] has it.
    ///
    /// It is inlined into its caller as far as [`beyond_a_face`], which parts most pairs at once,
    /// and the rest is one call, as for the casts. Behind [`capsules::way_out`], which takes the
    /// forms by reference, the test read the capsule's center back with a load wider than the
    /// stores that wrote it, as the call of its own read the segment: `collides` of a capsule
    /// beside a ramp of turned boxes took 38 ns before #163, and 43 so, where it takes 32, and the
    /// start of a move on 16 of them 662 ns, where it takes 206.
    ///
    /// [`capsules::way_out`]: super::capsules::way_out
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn way_out(&self) -> Option<(Vec3, f32)> {
        if beyond_a_face(&self.segment, &self.cuboid, self.radius) {
            return None;
        }
        let (normal, depth) = way_out_past_faces(&self.segment, &self.cuboid, self.radius)?;
        Some(if self.swapped {
            (-normal, depth)
        } else {
            (normal, depth)
        })
    }
}

/// [`segment_cuboid_way_out`], for a segment that no face of the box has beyond it by more than
/// the radius.
#[inline(never)]
fn way_out_past_faces(a: &Segment, b: &Cuboid, radius: f32) -> Option<(Vec3, f32)> {
    overlap(a, b, radius).map(|overlap| match overlap {
        Overlap::Crosses(normal, depth) | Overlap::Near(normal, depth, _) => (normal, depth),
    })
}

/// How `pair`'s capsule overlaps its box, if it does: the unit normal out of the box, the box's
/// point where they touch once the capsule is out, and the move that takes it out.
#[inline(never)]
fn way_out_and_point(pair: &Turned) -> Option<(Vec3, Vec3, Vec3)> {
    let b = &pair.cuboid;
    if beyond_a_face(&pair.segment, b, pair.radius) {
        return None;
    }
    Some(match overlap(&pair.segment, b, pair.radius)? {
        Overlap::Crosses(normal, depth) => {
            let shift = depth * normal;
            let core = shift - pair.radius * normal;
            let point = segment_contact_point(&pair.segment, b, core, normal);
            (normal, point, shift)
        }
        Overlap::Near(normal, depth, point) => (normal, point, depth * normal),
    })
}

/// How to part segment `a` from box `b`, rounded by `radius` together, by the shortest move, if
/// they overlap (touching counts): the unit normal out of `b`, and how far. The segment's way out
/// of the box, by the separating axis test, and `radius` more, if it is in it, and otherwise out
/// from the box's point nearest it, by [`Core::nearest`]. First, a face of the box that has the
/// segment more than `radius` beyond it parts them at once, by [`beyond_a_face`].
///
/// It stays out of line, as GJK's distance was before #163, so that
/// [`capsules::way_out`](super::capsules::way_out), which two turned capsules' `collides` and
/// `penetrates` take, is `main`'s code but for the callee's name.
#[inline(never)]
pub(super) fn segment_cuboid_way_out(a: &Segment, b: &Cuboid, radius: f32) -> Option<(Vec3, f32)> {
    if beyond_a_face(a, b, radius) {
        return None;
    }
    way_out_past_faces(a, b, radius)
}

/// A point where segment `a`, moved by `shift`, touches box `b`, with `normal` the contact's
/// normal, as [`segment_cuboid_way_out`] parts them: where the segment crosses the box, as
/// [`segment_contact_point`] has it, and otherwise the box's point nearest the segment, where they
/// touch once it is out.
///
/// The normal is too rough there for [`segment_contact_point`] to tell which of the box's faces,
/// edges or corners faces the segment: off by 4e-5 rad, as GJK found it, it took a box's edge
/// that a segment crosses for its corner, and put the point 1.27 outside a capsule (#157).
pub(super) fn segment_cuboid_point(a: &Segment, b: &Cuboid, shift: Vec3, normal: Vec3) -> Vec3 {
    if segment_overlap(a, b) {
        return segment_contact_point(a, b, shift, normal);
    }
    let (_, on_b) = Core::of(a, b).nearest(b.half);
    b.center + b.in_world(on_b)
}
