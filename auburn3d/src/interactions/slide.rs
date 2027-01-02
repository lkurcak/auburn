//! [`Collider::move_and_slide`] and [`Collider::move_and_collide`]: casts of the moving collider
//! grown by its skin, in a loop, as in 2D.
//!
//! Growing a shape by the skin rounds it by that radius. For the basic pairs, the grown pair is
//! a pair the casts have exact formulas for: the one that is a point or a ball takes the skin,
//! and two boxes turned the same way are a ball the size of the skin, at the moving box's
//! center, against a box with both half sizes. A moving capsule takes the skin on its radius,
//! and a moving box grown by it is a box rounded by it, as a capsule is its segment rounded by
//! its radius: so a point, a ball, a box or a capsule against a capsule or a segment is a pair of
//! [`capsules`], which has exact casts where it is a [`RoundedPair`], as an upright capsule
//! against boxes that don't turn is. A point, a ball or a capsule against a polyhedron takes the
//! polyhedron's test of its core, with the skin on its radius, a capsule against a box turned
//! another way the sweep of its segment, in [`turned_capsules`], and the way out of it by their
//! distance, as a box's out of a segment turned another way, a capsule against a segment or a
//! capsule turned another way the sweep of its segment against the other's, in
//! [`rounded_segments`], and every other pair goes through the support functions, with the skin
//! added to the moving shape's rounding.
//!
//! A cast of the grown pair stops the shape a skin away from what it hits, and moving it back
//! along the normal by the skin, from there, makes it touch: [`contact_point`] finds where, for
//! the move's first hit alone ([`hit_point`]).
//!
//! Each obstacle's cast, and the start's test of whether the shape is in it, is inlined into the
//! move's loop, as in 2D: the basic pairs by their own formulas, by an `if` on [`Shape::BASIC`],
//! and a capsule's pairs by the [`RoundedPair`] of the grown shapes. Only the casts through
//! support functions, a polyhedron's, and a capsule's against a box, a segment or a capsule
//! turned another way, are out of line. See [`grown_hit`]. A path that a formula takes as a ball's, and that comes beside a
//! box's edge or corner, is found only if nothing else is hit sooner, out of line: see
//! [`beside_edges_hit`].

use super::bounding_box::is_even;
use super::capsules::{self, RoundedPair};
use super::cast::{
    Form, Found, Touch, cores_hit, radii, reach_past, touch, touch_by_faces, way_out,
};
use super::cylinders::{self, FacePair};
use super::generic::{length_and_direction, penetration};
use super::polyhedra::{self, can_be_polyhedron};
use super::rounded_segments::{self, Segments};
use super::turned_capsules::{self, Turned};
use crate::Vec3;
use crate::algorithm::toi::{Radii, depth_along, nearest_to_origin};
use crate::cast::{is_at_rest, unit};
use crate::collider::Collider;
use crate::shape::{Primitive, Shape};
use crate::slide::{Slide, SlideHit};
use crate::transformation::Transformation3d;

/// How thick the skin is, as a fraction of the shape's size.
const SKIN: f32 = 1.0 / 256.0;

/// How far a hit leaves the shape beyond the skin, as a fraction of it.
const STEP_BACK: f32 = 1.0 / 16.0;

/// How far beyond the skin of an obstacle the shape touches it already, as a fraction of the
/// skin, along the normal of where `vel` would take it into the skin: twice as far as a hit
/// leaves it, so that rounding can't take a shape at rest out of it. What it touches, it goes no
/// nearer, however long the step.
const TOUCHING: f32 = 2.0 * STEP_BACK;

/// How far into an obstacle a velocity can go and still count as along it, as the sine of the
/// angle: about 1e-6, more than rounding leaves in a velocity slid along it, and too little to
/// take the shape further into the skin than a millionth of the way it went.
const ALONG: f32 = 1.0 / 1_048_576.0;

/// See [`Collider::move_and_slide`] and [the module](crate::slide).
pub(crate) fn move_and_slide<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    obstacles: I,
    vel: Vec3,
    time: f32,
) -> Slide
where
    S1: Shape,
    T1: Transformation3d,
    S2: Shape + 'b,
    T2: Transformation3d + 'b,
    I: IntoIterator<Item = Collider<'b, S2, T2>>,
    I::IntoIter: Clone,
{
    debug_assert!(time >= 0.0, "a move takes no less than no time, not {time}");
    let obstacles = obstacles.into_iter();
    let x = Form::of(a);
    let skin = skin(a, &x);
    let step_back = skin * STEP_BACK;
    // The start, and the search for the first hit, are `out_of`'s and `first_hit`'s, which
    // `move_and_collide` calls, written out: called here too, they left LLVM to lay out this
    // function otherwise, and 3D's random scenes took 7% longer.
    let touching = skin * TOUCHING;
    let mut slide = Slide::new(vel);
    // Where the move set out: no slide turns it back against that.
    let ahead = unit(vel).unwrap_or(Vec3::ZERO);
    for b in obstacles.clone() {
        if let Some((normal, depth)) = grown_way_out(a, &x, slide.moved, &b, skin) {
            slide.moved += normal * (depth + step_back);
        }
    }
    let mut left = time;
    while !is_at_rest(slide.vel) && !slide.is_full() {
        let vel = slide.vel;
        let mut first: Option<(usize, GrownHit, Collider<'b, S2, T2>)> = None;
        let mut beside: Option<BesideEdges> = None;
        for (obstacle, b) in obstacles.clone().enumerate() {
            let hit = match grown_hit(a, &x, slide.moved, &b, skin, vel, Edges::Later) {
                Some(Grown::Hit(hit)) => hit,
                Some(Grown::BesideEdge(time)) => {
                    if first.is_none_or(|(_, first, _)| time < first.time) {
                        beside = Some(BesideEdges::with(beside, obstacle, time));
                    }
                    continue;
                }
                None => continue,
            };
            // A step too short to reach the skin still hits what it touches already.
            let reaches = hit.time <= left || gap(hit.time, hit.normal, vel) <= touching;
            let sooner = first.is_none_or(|(_, first, _)| hit.time < first.time);
            if reaches && sooner && goes_into(vel, hit.normal) {
                first = Some((obstacle, hit, b));
            }
        }
        if let Some(beside) = beside
            && first.is_none_or(|(_, first, _)| beside.soonest < first.time)
        {
            let obstacles = obstacles.clone();
            first = beside_edges_hit(a, &x, slide.moved, obstacles, skin, vel, left, beside, first);
        }
        let Some((obstacle, hit, b)) = first else {
            slide.moved += vel * left;
            break;
        };
        let gap = gap(hit.time, hit.normal, vel);
        let point = if gap > touching {
            let point = hit_point::<S1, _, _>(&x, slide.moved, &b, &hit);
            slide.moved += vel * hit.time + hit.normal * step_back;
            left -= hit.time;
            point
        } else {
            // It touches already, so it goes no nearer, whether the step would reach the skin or
            // not, and out to where a hit leaves it if it is nearer than that. Up to the skin and
            // a step back from it, along this normal alone, a mover at rest between two obstacles
            // that are nearly opposed went into the other's skin, a little more on every step.
            let point = touching_point::<S1, _, _>(&x, slide.moved, &b, skin, &hit, vel);
            slide.moved += hit.normal * (step_back - gap).max(0.0);
            point
        };
        slide.vel = along(vel, hit.normal, slide.hits(), ahead);
        slide.push(SlideHit {
            obstacle,
            time: time - left,
            normal: hit.normal,
            point,
        });
    }
    slide
}

/// See [`Collider::move_and_collide`] and [the module](crate::slide#stopping-at-the-first-hit).
pub(crate) fn move_and_collide<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    obstacles: I,
    vel: Vec3,
    time: f32,
) -> Slide
where
    S1: Shape,
    T1: Transformation3d,
    S2: Shape + 'b,
    T2: Transformation3d + 'b,
    I: IntoIterator<Item = Collider<'b, S2, T2>>,
    I::IntoIter: Clone,
{
    debug_assert!(time >= 0.0, "a move takes no less than no time, not {time}");
    let obstacles = obstacles.into_iter();
    let x = Form::of(a);
    let skin = skin(a, &x);
    let mut slide = Slide::new(vel);
    slide.moved = out_of(a, &x, obstacles.clone(), skin);
    if is_at_rest(vel) {
        return slide;
    }
    let Some((obstacle, hit, b)) = first_hit(a, &x, slide.moved, obstacles, skin, vel, time)
    else {
        slide.moved += vel * time;
        return slide;
    };
    let (time, point) = if gap(hit.time, hit.normal, vel) > skin * TOUCHING {
        let point = hit_point::<S1, _, _>(&x, slide.moved, &b, &hit);
        // Back along `vel` from the hit, to where a hit of `move_and_slide` leaves it along the
        // normal, so that a move straight down moves it only down: less than half the way it
        // came, as it set out from further off than it touches.
        let back = skin * STEP_BACK / -vel.dot(hit.normal);
        slide.moved += vel * (hit.time - back);
        (hit.time, point)
    } else {
        // It touches already, so it goes no nearer, as in `move_and_slide`. Moving it out along
        // the normal to where a hit leaves it, as that does, rounding would move it out a little
        // on some moves and never in: at the edge of a ledge, off it.
        let point = touching_point::<S1, _, _>(&x, slide.moved, &b, skin, &hit, vel);
        (0.0, point)
    };
    slide.vel = vel - hit.normal * vel.dot(hit.normal);
    slide.push(SlideHit {
        obstacle,
        time,
        normal: hit.normal,
        point,
    });
    slide
}

/// How far `a`, at its form `x`, moves out of the `obstacles` that it is within the skin of, to
/// as far beyond the skin as a hit leaves it, by the shortest way out of each in turn.
fn out_of<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    obstacles: I,
    skin: f32,
) -> Vec3
where
    S1: Shape,
    T1: Transformation3d,
    S2: Shape + 'b,
    T2: Transformation3d + 'b,
    I: Iterator<Item = Collider<'b, S2, T2>>,
{
    let mut moved = Vec3::ZERO;
    for b in obstacles {
        if let Some((normal, depth)) = grown_way_out(a, x, moved, &b, skin) {
            moved += normal * (depth + skin * STEP_BACK);
        }
    }
    moved
}

/// What `a`, at its form `x` moved by `shift`, first hits of `obstacles`, moving at `vel` into
/// it, within `left` or touching it already: the obstacle's place among them, the hit, and the
/// obstacle.
fn first_hit<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    shift: Vec3,
    obstacles: I,
    skin: f32,
    vel: Vec3,
    left: f32,
) -> Option<(usize, GrownHit, Collider<'b, S2, T2>)>
where
    S1: Shape,
    T1: Transformation3d,
    S2: Shape + 'b,
    T2: Transformation3d + 'b,
    I: Iterator<Item = Collider<'b, S2, T2>> + Clone,
{
    let touching = skin * TOUCHING;
    let mut first: Option<(usize, GrownHit, Collider<'b, S2, T2>)> = None;
    let mut beside: Option<BesideEdges> = None;
    for (obstacle, b) in obstacles.clone().enumerate() {
        let hit = match grown_hit(a, x, shift, &b, skin, vel, Edges::Later) {
            Some(Grown::Hit(hit)) => hit,
            Some(Grown::BesideEdge(time)) => {
                if first.is_none_or(|(_, first, _)| time < first.time) {
                    beside = Some(BesideEdges::with(beside, obstacle, time));
                }
                continue;
            }
            None => continue,
        };
        // A step too short to reach the skin still hits what it touches already.
        let reaches = hit.time <= left || gap(hit.time, hit.normal, vel) <= touching;
        let sooner = first.is_none_or(|(_, first, _)| hit.time < first.time);
        if reaches && sooner && goes_into(vel, hit.normal) {
            first = Some((obstacle, hit, b));
        }
    }
    if let Some(beside) = beside
        && first.is_none_or(|(_, first, _)| beside.soonest < first.time)
    {
        first = beside_edges_hit(a, x, shift, obstacles, skin, vel, left, beside, first);
    }
    first
}

/// The obstacles beside whose edges or corners a path comes sooner than the first hit found before
/// each of them, as [`Grown::BesideEdge`] has it: when the first of them does, as none of them is
/// hit sooner, and the first and the last of their places among the obstacles, between which
/// [`beside_edges_hit`] finds their hits once the rest are found.
///
/// The move's loop keeps it in an `Option`: a plain struct with an infinite time for none, and a
/// variant of the hit, each took a capsule's move on 16 tiles back to 520 ns, from 320.
#[derive(Clone, Copy)]
struct BesideEdges {
    soonest: f32,
    from: usize,
    to: usize,
}

impl BesideEdges {
    /// `beside`, with the obstacle at `obstacle`, after those, beside whose edge or corner the
    /// path comes at `time`.
    fn with(beside: Option<Self>, obstacle: usize, time: f32) -> Self {
        match beside {
            Some(beside) => Self {
                soonest: beside.soonest.min(time),
                to: obstacle,
                ..beside
            },
            None => Self {
                soonest: time,
                from: obstacle,
                to: obstacle,
            },
        }
    }
}

/// The first hit of `obstacles` for `a`, at its form `x` moved by `shift`, moving at `vel` within
/// `left` or touching it already, from `first`, the first that [`grown_hit`] found with
/// [`Edges::Later`]: it finds the hits of the obstacles among `beside` whose edges or corners the
/// path comes beside sooner than that, and of two hits at once, keeps the one before in
/// `obstacles`, as a single pass would.
///
/// Out of line, as it is rare: a ball on a floor of tiles comes beside the edges of each tile ahead
/// of it, as a cast looks ahead as far as it takes, but it hits the tile under it first, no later
/// than it comes beside the edges of the tiles next to it.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn beside_edges_hit<'b, S1, T1, S2, T2, I>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    shift: Vec3,
    obstacles: I,
    skin: f32,
    vel: Vec3,
    left: f32,
    beside: BesideEdges,
    mut first: Option<(usize, GrownHit, Collider<'b, S2, T2>)>,
) -> Option<(usize, GrownHit, Collider<'b, S2, T2>)>
where
    S1: Shape,
    T1: Transformation3d,
    S2: Shape + 'b,
    T2: Transformation3d + 'b,
    I: Iterator<Item = Collider<'b, S2, T2>>,
{
    let touching = skin * TOUCHING;
    let places = obstacles.enumerate().skip(beside.from);
    for (obstacle, b) in places.take(beside.to + 1 - beside.from) {
        let Some(Grown::BesideEdge(time)) = grown_hit(a, x, shift, &b, skin, vel, Edges::Later)
        else {
            continue;
        };
        if first.is_some_and(|(_, first, _)| time >= first.time) {
            continue;
        }
        let Some(Grown::Hit(hit)) = grown_hit(a, x, shift, &b, skin, vel, Edges::Find) else {
            continue;
        };
        let reaches = hit.time <= left || gap(hit.time, hit.normal, vel) <= touching;
        let sooner = first.is_none_or(|(before, first, _)| {
            hit.time < first.time || (hit.time == first.time && obstacle < before)
        });
        if reaches && sooner && goes_into(vel, hit.normal) {
            first = Some((obstacle, hit, b));
        }
    }
    first
}

/// What of `vel` goes on along what it hit last, with `normal`, after what it hit before,
/// `hits`: along the last, unless that goes into one of those, or back against `ahead`, the way
/// the move set out. Then along its crease with the one before that it would go into, or else
/// with the last one before it, unless that does too, or the two face each other: then nothing.
///
/// `ahead` is Quake's guard. `vel` has slid along what the move hit before, so sliding it along
/// the last can turn it back, as in a corner of three slopes: down the crease of two of them, and
/// against the third, it would slide up the third, which goes into neither of the two, and the
/// crease of the third with either points up too, as the corner's edges are more than a right
/// angle apart. Falling between two slopes wider apart than a right angle, it would slide up the
/// second, where their crease keeps what of `vel` goes along the gutter they make.
fn along(vel: Vec3, normal: Vec3, hits: &[SlideHit], ahead: Vec3) -> Vec3 {
    let blocked = |v: Vec3| hits.iter().any(|h| goes_into(v, h.normal)) || goes_into(v, ahead);
    let along = vel - normal * vel.dot(normal);
    if !blocked(along) {
        return along;
    }
    // The one it hit last, as the most likely to be beside it still.
    let other = hits.iter().rev().find(|h| goes_into(along, h.normal));
    let Some(other) = other.or(hits.last()) else {
        return Vec3::ZERO;
    };
    let Some(crease) = unit(normal.cross(other.normal)) else {
        return Vec3::ZERO;
    };
    let along = crease * vel.dot(crease);
    if blocked(along) { Vec3::ZERO } else { along }
}

/// The skin of collider `a`, whose form is `x`.
fn skin<S: Shape, T: Transformation3d>(a: &Collider<'_, S, T>, x: &Form) -> f32 {
    let size = match x {
        // No width, so no skin.
        Form::Point(_) | Form::Segment(_) => 0.0,
        Form::Ball(_, radius) => *radius,
        Form::Cuboid(cuboid) => cuboid.half.min_element(),
        // How far it reaches across its segment.
        Form::Rounded(cuboid, radius) => cuboid.half.min_element() + radius,
        Form::Other => match (a.shape.primitive(), a.transformation.rotation_and_scale()) {
            // Its radius or half its length, however it is turned: the box around a wheel that leans
            // is wider than the wheel.
            (Primitive::Cylinder3d(cylinder), Some((_, scale))) if is_even(scale) => {
                cylinder.radius.min(0.5 * cylinder.a.distance(cylinder.b)) * scale.x.abs()
            }
            // The shortest half side of the box around it.
            _ => {
                let (min, max) = a.bounding_box();
                0.5 * (max - min).min_element()
            }
        },
    };
    size * SKIN
}

/// How far beyond the skin the shape is from what it hits at `time`, moving at `vel`, along the
/// contact's `normal`: how far into it `vel` takes it until then.
fn gap(time: f32, normal: Vec3, vel: Vec3) -> f32 {
    -time * vel.dot(normal)
}

/// Whether `vel` goes into what it touches with `normal`, by more than [`ALONG`].
fn goes_into(vel: Vec3, normal: Vec3) -> bool {
    vel.dot(normal) < -ALONG * vel.length()
}

/// The form of a point, ball, box or capsule moved by `shift`, or `None` for any other.
#[cfg_attr(not(debug_assertions), inline(always))]
fn shifted(x: &Form, shift: Vec3) -> Option<Form> {
    Some(match x {
        Form::Point(p) => Form::Point(*p + shift),
        Form::Ball(p, r) => Form::Ball(*p + shift, *r),
        Form::Cuboid(cuboid) => Form::Cuboid(cuboid.shifted(shift)),
        Form::Rounded(cuboid, r) => Form::Rounded(cuboid.shifted(shift), *r),
        Form::Segment(_) | Form::Other => return None,
    })
}

/// The pair `a` and `b`, with `a` grown by `skin`, as two forms with exact casts, or `None` if
/// it has none. A box grown by the skin is a box rounded by it, as a capsule is its box rounded
/// by its radius: against a capsule or a segment, it has exact casts where a capsule would.
#[cfg_attr(not(debug_assertions), inline(always))]
fn grown(a: &Form, b: &Form, skin: f32) -> Option<(Form, Form)> {
    use Form::{Ball, Cuboid, Point, Rounded, Segment};
    let copied = match b {
        Point(q) => Point(*q),
        Ball(q, s) => Ball(*q, *s),
        Cuboid(s) => Cuboid(*s),
        Rounded(s, r) => Rounded(*s, *r),
        Segment(s) => Segment(*s),
        Form::Other => return None,
    };
    Some(match (a, b) {
        (Point(p), Rounded(..) | Segment(_)) => (Ball(*p, skin), copied),
        (Ball(p, r), Rounded(..) | Segment(_)) => (Ball(*p, r + skin), copied),
        (Rounded(c, r), _) => (Rounded(*c, r + skin), copied),
        (Cuboid(c), Rounded(..) | Segment(_)) => (Rounded(*c, skin), copied),
        _ => return basic_grown(a, b, skin),
    })
}

/// [`grown`] for points, balls and boxes: `None` for two boxes turned different ways, and for
/// any other pair.
#[cfg_attr(not(debug_assertions), inline(always))]
fn basic_grown(a: &Form, b: &Form, skin: f32) -> Option<(Form, Form)> {
    use Form::{Ball, Cuboid, Point};
    Some(match (a, b) {
        (Point(p), Point(q)) => (Ball(*p, skin), Point(*q)),
        (Point(p), Ball(q, s)) => (Ball(*p, skin), Ball(*q, *s)),
        (Point(p), Cuboid(s)) => (Ball(*p, skin), Cuboid(*s)),
        (Ball(p, r), Point(q)) => (Ball(*p, r + skin), Point(*q)),
        (Ball(p, r), Ball(q, s)) => (Ball(*p, r + skin), Ball(*q, *s)),
        (Ball(p, r), Cuboid(s)) => (Ball(*p, r + skin), Cuboid(*s)),
        (Cuboid(r), Point(q)) => (Cuboid(*r), Ball(*q, skin)),
        (Cuboid(r), Ball(q, s)) => (Cuboid(*r), Ball(*q, s + skin)),
        (Cuboid(r), Cuboid(s)) if r.turned_as(s) => {
            (Ball(r.center, skin), Cuboid(s.widened(r.half)))
        }
        _ => return None,
    })
}

/// How to part `a` from `b`, a pair that [`grown`] gives, by the shortest move, if it overlaps
/// it (touching counts): the unit normal out of `b`, and how far. `None` if the pair has no
/// formula for it.
#[cfg_attr(not(debug_assertions), inline(always))]
fn grown_overlap(a: &Form, b: &Form) -> Option<Option<(Vec3, f32)>> {
    if capsules::is_pair(a, b) {
        return match RoundedPair::of(a, b) {
            Some(pair) => Some(pair.overlaps().then(|| pair.penetration())),
            None => capsules::way_out(a, b, Vec3::ZERO),
        };
    }
    super::generic::way_out(a, b)
}

/// A point where `a`, moved by `shift`, touches `b`, with `normal` the contact's normal, for a
/// pair whose grown pair has exact casts: a capsule's or a segment's as a [`RoundedPair`]'s, and
/// the basic pairs' by their formulas.
fn contact_point(a: &Form, b: &Form, shift: Vec3, normal: Vec3) -> Vec3 {
    use Form::{Rounded, Segment};
    match (a, b) {
        (Rounded(..) | Segment(_), _) | (_, Rounded(..) | Segment(_)) => {
            capsules::rounded_contact_point(a, b, shift, normal)
        }
        _ => super::cast::contact_point(a, b, shift, normal),
    }
}

/// When and how a hit of the shape grown by its skin touches an obstacle, and where, as
/// [`grown_hit`] finds it.
#[derive(Clone, Copy)]
struct GrownHit {
    time: f32,
    /// The contact's normal, a unit vector out of the obstacle.
    normal: Vec3,
    contact: Contact,
}

/// What [`grown_hit`] finds of how the shape grown by its skin first touches an obstacle.
#[derive(Clone, Copy)]
enum Grown {
    Hit(GrownHit),
    /// With [`Edges::Later`], when a path that a formula takes as a ball's, against a box rounded
    /// by its radius, enters the box widened by the radius beside an edge or a corner: it is
    /// outside the rounded box there, and touches it only after. See [`beside_edges_hit`].
    BesideEdge(f32),
}

/// Whether [`grown_hit`] finds a hit beside a box's edge or corner, or leaves it for later, as
/// [`Grown::BesideEdge`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Edges {
    Find,
    Later,
}

/// Where a hit touches an obstacle, but for the skin, or how to find it: only a move's first hit
/// needs it.
#[derive(Clone, Copy)]
enum Contact {
    /// The point, as the cast through support functions found it.
    At(Vec3),
    /// How far the shape moves, from where the cast set out, until it would touch the obstacle
    /// but for the skin, for a pair with a formula, which finds the point from it: see
    /// [`hit_point`].
    After(Vec3),
}

/// How `a`, at its form `x` moved by `shift` and grown by `skin`, first touches `b` from now
/// on, moving at `vel`, as [`Collider::cast`] has it, but for where: a cast through support
/// functions finds the point where they would touch but for the skin as it goes, and a pair with
/// a formula leaves it to [`hit_point`], for the move's first hit alone, as in 2D.
///
/// Points, balls and boxes take their own formulas, by an `if` on [`Shape::BASIC`], as the
/// queries do, so that their code has none of the other pairs'. A capsule's pairs, and a ball's
/// against a segment, take the [`RoundedPair`] of the grown shapes, which it builds from the
/// forms as they are, and the other pairs the basic pairs' formulas, for an enum's shapes. It is
/// inlined into the loop, which knows `x`'s form, and so which pair it is, as `move_and_slide`
/// finds it before the loop. On a floor of tiles (`slide3d`), a box takes 12.6 ns a tile, a ball
/// 10.5 and an upright capsule 13.7, where with the matches on the grown forms out of line, which
/// took them by reference, they took 101 to 106.
///
/// With [`Edges::Later`], a path that comes beside a box's edge or corner gives when it does,
/// and [`beside_edges_hit`] finds the hit only if nothing else is hit sooner. A ball's path down
/// onto a floor of 16 tiles came beside the edges of 5.4 of them a move, ahead of it, as a cast
/// looks ahead as far as it takes, and a ball took 21 ns a tile, and a capsule 35.
///
/// The casts through support functions are out of line, in [`grown_support_hit`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn grown_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    shift: Vec3,
    b: &Collider<'_, S2, T2>,
    skin: f32,
    vel: Vec3,
    edges: Edges,
) -> Option<Grown>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    // Where `a` would touch `b` but for the skin: back from where the grown shape touches it,
    // along the normal, by the skin. An overlap's is `depth * normal - skin * normal`, which was
    // `(depth - skin) * normal`, within a rounding: taken off so at each call, or in `hit_point`,
    // a 2D capsule took 1 to 5 ns a tile more on a floor of tiles, as LLVM laid out its loop
    // otherwise.
    let hit = |time, normal, moved: Vec3| {
        Grown::Hit(GrownHit {
            time,
            normal,
            contact: Contact::After(moved - skin * normal),
        })
    };
    let y = Form::of(b);
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        if let Some(x) = shifted(x, shift)
            && let Some((grown_a, grown_b)) = basic_grown(&x, &y, skin)
            && let Some(found) = grown_touch(&grown_a, &grown_b, vel, edges)
        {
            let Touch { time, normal } = match found? {
                Found::Touch(touch) => touch,
                Found::BesideEdge(time) => return Some(Grown::BesideEdge(time)),
            };
            return Some(if time > 0.0 {
                hit(time, normal, time * vel)
            } else {
                // They overlap now, touching counts: out by the shortest move.
                let (normal, depth) = penetration(&grown_a, &grown_b, vel);
                hit(0.0, normal, depth * normal)
            });
        }
    } else if let Some(x) = shifted(x, shift) {
        if let Some(pair) = RoundedPair::grown(&x, &y, skin) {
            let found = match edges {
                Edges::Find => pair.touch(vel).map(Found::Touch),
                Edges::Later => pair.touch_by_faces(vel),
            };
            let Touch { time, normal } = match found? {
                Found::Touch(touch) => touch,
                Found::BesideEdge(time) => return Some(Grown::BesideEdge(time)),
            };
            return Some(if time > 0.0 {
                hit(time, normal, time * vel)
            } else {
                let (normal, depth) = pair.penetration();
                hit(0.0, normal, depth * normal)
            });
        }
        // The other pairs that `grown` gives have no formula for a cast here, as a capsule
        // against a box turned another way, whose sweep is out of line, but points, balls and
        // boxes, as a game's enum of shapes hands them out.
        if let Some((grown_a, grown_b)) = basic_grown(&x, &y, skin)
            && let Some(found) = grown_touch(&grown_a, &grown_b, vel, edges)
        {
            let Touch { time, normal } = match found? {
                Found::Touch(touch) => touch,
                Found::BesideEdge(time) => return Some(Grown::BesideEdge(time)),
            };
            return Some(if time > 0.0 {
                hit(time, normal, time * vel)
            } else {
                let (normal, depth) = penetration(&grown_a, &grown_b, vel);
                hit(0.0, normal, depth * normal)
            });
        }
    }
    grown_support_hit(a, x, shift, b, skin, vel).map(Grown::Hit)
}

/// How `a`, a grown shape, moving at `vel`, first touches `b` from now on, by the pair's exact
/// formula, as [`touch`] has it, or with [`Edges::Later`], [`touch_by_faces`]. A function: a
/// closure in [`grown_hit`] was a call, which took the forms by reference, and the basic pairs'
/// loops kept the casts through support functions, which they never take. A box's move on a floor
/// of 16 tiles took 714 ns, to 286 on `main`.
#[cfg_attr(not(debug_assertions), inline(always))]
fn grown_touch(a: &Form, b: &Form, vel: Vec3, edges: Edges) -> Option<Option<Found>> {
    match edges {
        Edges::Find => touch(a, b, vel).map(|touch| touch.map(Found::Touch)),
        Edges::Later => touch_by_faces(a, b, vel),
    }
}

/// [`grown_hit`] through the support functions of the shapes' cores, out of line, or for a point,
/// a ball or a capsule against a polyhedron, by the polyhedron's test of its core, after an `if` on
/// [`Shape::POLYHEDRON`], so that rustc leaves it out of every other pair's code, or for a capsule
/// against a box, a segment or a capsule turned another way, by the sweep of its segment, with the
/// skin on its radius, after an `if` on [`turned_capsules::can_be_pair`] or
/// [`rounded_segments::can_be_pair`].
///
/// A capsule's move on a ramp of 16 turned boxes (`slide3d`) took 25.1 µs through the support
/// functions, and 5.3 by the sweep, and takes 2.4 since the way out of each box, at the move's
/// start, answers by the box's faces before GJK. Leaving the boxes whose slabs the path enters
/// only later for a pass of their own, as [`beside_edges_hit`] is for a path beside a box's
/// edge, gained nothing: 5.36 µs, to 5.28.
#[inline(never)]
fn grown_support_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    shift: Vec3,
    b: &Collider<'_, S2, T2>,
    skin: f32,
    vel: Vec3,
) -> Option<GrownHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    // A point, a ball or a capsule against a polyhedron, by its test of their cores.
    if const { can_be_polyhedron::<S1, S2>() }
        && let Some(x) = shifted(x, shift)
        && let Some(pair) = polyhedra::grown(&x, skin, b)
    {
        let (hit, _) = pair.hit(vel)?;
        return Some(GrownHit {
            time: hit.time,
            normal: hit.normal,
            contact: Contact::At(hit.point),
        });
    }
    let y = Form::of(b);
    // A capsule against a box turned another way, by the sweep of its segment.
    if const { turned_capsules::can_be_pair::<S1, S2>() }
        && !is_at_rest(vel)
        && let Some(x) = shifted(x, shift)
        && let Some(pair) = Turned::grown(&x, &y, skin)
        && pair.is_rounded()
    {
        let hit = pair.hit(vel)?;
        return Some(GrownHit {
            time: hit.time,
            normal: hit.normal,
            contact: Contact::At(hit.point),
        });
    }
    // A capsule against a segment or a capsule turned another way, by the sweep of its segment.
    if const { rounded_segments::can_be_pair::<S1, S2>() }
        && !is_at_rest(vel)
        && let Some(x) = shifted(x, shift)
        && let Some(pair) = Segments::grown(&x, &y, skin)
        && pair.is_rounded()
    {
        let hit = pair.hit(vel)?;
        return Some(GrownHit {
            time: hit.time,
            normal: hit.normal,
            contact: Contact::At(hit.point),
        });
    }
    grown_cores_hit(a, x, shift, b, skin, vel)
}

/// [`grown_support_hit`] through the support functions of the shapes' cores.
#[inline(never)]
fn grown_cores_hit<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    shift: Vec3,
    b: &Collider<'_, S2, T2>,
    skin: f32,
    vel: Vec3,
) -> Option<GrownHit>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let y = Form::of(b);
    let radii = grown_radii(a, x, b, &y, skin);
    let hit = cores_hit((a, x), (b, &y), shift, radii, vel)?;
    Some(GrownHit {
        time: hit.time,
        normal: hit.normal,
        contact: Contact::At(hit.point),
    })
}

/// The point where the shape, at its form `x` moved by `shift`, would touch `b` but for the
/// skin, for `hit`, which [`grown_hit`] found from there.
fn hit_point<S1: Shape, S2: Shape, T: Transformation3d>(
    x: &Form,
    shift: Vec3,
    b: &Collider<'_, S2, T>,
    hit: &GrownHit,
) -> Vec3 {
    match hit.contact {
        Contact::At(point) => point,
        Contact::After(moved) => formula_point::<S1, _, _>(x, shift, b, moved, hit.normal),
    }
}

/// For a hit of the shape at its form `x` moved by `shift`, which it touches already but for
/// less than [`TOUCHING`] of the skin: the point where it would touch `b`, but for the skin,
/// moving straight into it along the normal, instead of on along `vel` as far as `hit` has it.
/// Within the skin, `hit` has it from where the shape is, and how deep.
fn touching_point<S1: Shape, S2: Shape, T: Transformation3d>(
    x: &Form,
    shift: Vec3,
    b: &Collider<'_, S2, T>,
    skin: f32,
    hit: &GrownHit,
    vel: Vec3,
) -> Vec3 {
    if hit.time <= 0.0 {
        return hit_point::<S1, _, _>(x, shift, b, hit);
    }
    let ahead = hit.time * vel;
    let straight_in = hit.normal * ahead.dot(hit.normal);
    match hit.contact {
        Contact::After(_) => {
            let moved = straight_in - skin * hit.normal;
            formula_point::<S1, _, _>(x, shift, b, moved, hit.normal)
        }
        // Through the support functions, back along the side where it touches.
        Contact::At(point) => point - (ahead - straight_in),
    }
}

/// The point where the shape, at its form `x` moved by `shift`, and then by `moved`, touches
/// `b`, with `normal` the contact's normal, for a pair that [`grown_hit`] takes by a formula.
fn formula_point<S1: Shape, S2: Shape, T: Transformation3d>(
    x: &Form,
    shift: Vec3,
    b: &Collider<'_, S2, T>,
    moved: Vec3,
    normal: Vec3,
) -> Vec3 {
    let y = Form::of(b);
    let Some(x) = shifted(x, shift) else {
        unreachable!("a pair with a formula is of a point, a ball, a box or a capsule");
    };
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        super::cast::contact_point(&x, &y, moved, normal)
    } else {
        contact_point(&x, &y, moved, normal)
    }
}

/// The shortest way out of `b` for `a`, at its form `x` moved by `shift` and grown by `skin`,
/// if they overlap: the unit normal out of `b`, and how far. Inlined, and points, balls and
/// boxes by their own formulas, as in [`grown_hit`].
#[cfg_attr(not(debug_assertions), inline(always))]
fn grown_way_out<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    shift: Vec3,
    b: &Collider<'_, S2, T2>,
    skin: f32,
) -> Option<(Vec3, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let y = Form::of(b);
    if const { S1::BASIC.0 && S2::BASIC.0 } {
        if let Some(x) = shifted(x, shift)
            && let Some((grown_a, grown_b)) = basic_grown(&x, &y, skin)
            && let Some(way_out) = super::generic::way_out(&grown_a, &grown_b)
        {
            return way_out;
        }
    } else if let Some(x) = shifted(x, shift) {
        if let Some(pair) = RoundedPair::grown(&x, &y, skin) {
            return pair.overlaps().then(|| pair.penetration());
        }
        if const { turned_capsules::can_be_pair::<S1, S2>() }
            && let Some(pair) = Turned::grown_or_segment(&x, &y, skin)
        {
            return pair.way_out();
        }
        if let Some((grown_a, grown_b)) = grown(&x, &y, skin)
            && let Some(way_out) = grown_overlap(&grown_a, &grown_b)
        {
            return way_out;
        }
    }
    grown_support_way_out(a, x, shift, b, skin)
}

/// [`grown_way_out`] through the support functions of the shapes' cores, out of line, or by a
/// polyhedron's test, as [`grown_support_hit`] has it.
#[inline(never)]
fn grown_support_way_out<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    shift: Vec3,
    b: &Collider<'_, S2, T2>,
    skin: f32,
) -> Option<(Vec3, f32)>
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    if const { can_be_polyhedron::<S1, S2>() }
        && let Some(x) = shifted(x, shift)
        && let Some(pair) = polyhedra::grown(&x, skin, b)
    {
        return pair.way_out();
    }
    let y = Form::of(b);
    // `shift` goes on outside the core, as in 2D, whose loop over tiles is slower otherwise.
    let core = x.core(a, x.origin(a) - y.origin(b));
    let core_a = move |dir| core(dir) + shift;
    let core_b = y.core(b, Vec3::ZERO);
    let radii = grown_radii(a, x, b, &y, skin);
    if const { cylinders::can_be_pair::<S1, S2>() }
        && let Some(now) = FacePair::of(a, b, shift, radii.a + radii.b).and_then(|pair| pair.now())
    {
        return now.map(|out| (out.normal, out.depth));
    }
    // Cores apart overlap within their roundings, straight away from their nearest points, unless
    // they are only a rounding apart.
    if let Some((near, _)) = nearest_to_origin(core_a, core_b)
        && let Some((distance, normal)) = length_and_direction(-near)
    {
        let depth = radii.a + radii.b - distance;
        if depth < 0.0 {
            return None;
        }
        if reach_past(core_a, core_b, normal) <= 0.0 {
            return Some((normal, depth));
        }
    }
    let normal = way_out::<(S1, S2, T1, T2), _, _>(core_a, core_b, radii)?;
    Some((normal, depth_along(core_a, core_b, radii, normal)))
}

/// The radii that round the cores of `a` and `b`, at their forms `x` and `y`, in a cast through
/// support functions, with `a` grown by `skin`.
fn grown_radii<S1, S2, T1, T2>(
    a: &Collider<'_, S1, T1>,
    x: &Form,
    b: &Collider<'_, S2, T2>,
    y: &Form,
    skin: f32,
) -> Radii
where
    S1: Shape,
    S2: Shape,
    T1: Transformation3d,
    T2: Transformation3d,
{
    let radii = radii(a, x, b, y);
    Radii {
        a: radii.a + skin,
        ..radii
    }
}
