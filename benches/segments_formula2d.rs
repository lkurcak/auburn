//! The 2D queries of segments and capsules as a game would write them by hand, for the pairs
//! with a short formula, next to the basic pairs' in `formula2d.rs`, whose `Body` they take.
//!
//! A segment's or a capsule's body has its core as its half size: the box of no width along
//! it, which a capsule rounds by its radius. So a ball against a segment is a ball against a
//! box, a box against a segment two boxes, and a capsule against a box, a segment or a capsule
//! turned the same way a point against a rounded box, of both half sizes and both radii. A
//! point against a segment is where their lines cross, as a game's ray cast against a wall.
//! Turned different ways, a capsule and another shape have no short formula.
//!
//! In every pair, `a` moves at `vel` and `b` stands still.
//!
//! Every function is `#[inline(always)]`, as a game writes its formula into its loop.

use auburn2d::Vec2;
use auburn2d::prelude::CastHit;

use crate::formula2d::{Body, Entry, hit, in_frame_of, rounded, to_local, to_world};

/// A segment from `-d` to `d` about the origin, and a point at `p` moving at `v`: where their
/// lines cross, as a game's ray cast against a wall. A point touches a segment only where it is
/// on it, which none of the pairs' points is.
pub mod segment {
    use super::{Entry, Vec2};

    #[inline(always)]
    pub fn contains(p: Vec2, d: Vec2) -> bool {
        p.perp_dot(d) == 0.0 && p.dot(d).abs() <= d.length_squared()
    }

    /// On the segment, the point is out of it already.
    #[inline(always)]
    pub fn push(p: Vec2, d: Vec2) -> Option<Vec2> {
        contains(p, d).then_some(Vec2::ZERO)
    }

    /// `p + v t = s d`: crossed with `d`, `t (v × d) = -(p × d)`, and with `v`,
    /// `s (v × d) = -(p × v)`. A path along the segment's line crosses it nowhere, as none of the
    /// pairs' does.
    #[inline(always)]
    pub fn toi(p: Vec2, d: Vec2, v: Vec2) -> Option<f32> {
        let cross = v.perp_dot(d);
        let (t, s) = (-p.perp_dot(d) / cross, -p.perp_dot(v) / cross);
        (t >= 0.0 && s.abs() <= 1.0).then_some(t)
    }

    /// Out of the side the point comes from.
    #[inline(always)]
    pub fn entry(p: Vec2, d: Vec2, v: Vec2) -> Option<Entry> {
        let t = toi(p, d, v)?;
        let normal = d.perp().normalize();
        Some((t, normal * -normal.dot(v).signum(), 0.0))
    }

    /// A point that crosses a segment enters and leaves it at once.
    #[inline(always)]
    pub fn toi_and_exit(p: Vec2, d: Vec2, v: Vec2) -> Option<(f32, f32)> {
        toi(p, d, v).map(|t| (t, t))
    }
}

/// Where `a`, its centre at `centre`, touches `b`, both rounded boxes that don't turn, with the
/// unit normal out of `b`: the middle of where `a`'s core, moved against the normal by both
/// radii, meets `b`'s, out of `b`'s by its radius, as two boxes meet.
#[inline(always)]
fn touching(centre: Vec2, normal: Vec2, a_half: Vec2, radii: f32, b: &Body, b_radius: f32) -> Vec2 {
    let core = centre - normal * radii;
    let lo = (core - a_half).max(b.pos - b.half_size);
    let hi = (core + a_half).min(b.pos + b.half_size);
    0.5 * (lo + hi) + normal * b_radius
}

#[inline(always)]
pub fn point_segment_collides(a: &Body, b: &Body) -> bool {
    segment::contains(a.pos - b.pos, b.half_size)
}

#[inline(always)]
pub fn point_segment_penetrates(a: &Body, b: &Body) -> Option<Vec2> {
    segment::push(a.pos - b.pos, b.half_size)
}

#[inline(always)]
pub fn point_segment_toi(a: &Body, b: &Body, vel: Vec2) -> Option<f32> {
    segment::toi(a.pos - b.pos, b.half_size, vel)
}

#[inline(always)]
pub fn point_segment_cast(a: &Body, b: &Body, vel: Vec2) -> Option<CastHit> {
    let (time, normal, point) = hit(segment::entry(a.pos - b.pos, b.half_size, vel)?, a, vel);
    Some(CastHit {
        time,
        normal,
        point,
    })
}

#[inline(always)]
pub fn point_segment_toi_and_exit(a: &Body, b: &Body, vel: Vec2) -> Option<(f32, f32)> {
    segment::toi_and_exit(a.pos - b.pos, b.half_size, vel)
}

/// A turned segment, with its ends where it turns them: the segment is the same in the world.
#[inline(always)]
fn turned_segment(b: &Body) -> Body {
    Body {
        half_size: b.rot.rotate(b.half_size),
        ..*b
    }
}

#[inline(always)]
pub fn point_turned_segment_collides(a: &Body, b: &Body) -> bool {
    point_segment_collides(a, &turned_segment(b))
}

#[inline(always)]
pub fn point_turned_segment_penetrates(a: &Body, b: &Body) -> Option<Vec2> {
    point_segment_penetrates(a, &turned_segment(b))
}

#[inline(always)]
pub fn point_turned_segment_toi(a: &Body, b: &Body, vel: Vec2) -> Option<f32> {
    point_segment_toi(a, &turned_segment(b), vel)
}

#[inline(always)]
pub fn point_turned_segment_cast(a: &Body, b: &Body, vel: Vec2) -> Option<CastHit> {
    point_segment_cast(a, &turned_segment(b), vel)
}

#[inline(always)]
pub fn point_turned_segment_toi_and_exit(a: &Body, b: &Body, vel: Vec2) -> Option<(f32, f32)> {
    point_segment_toi_and_exit(a, &turned_segment(b), vel)
}

#[inline(always)]
pub fn ball_capsule_collides(a: &Body, b: &Body) -> bool {
    rounded::contains(a.pos - b.pos, b.half_size, a.radius + b.radius)
}

#[inline(always)]
pub fn ball_capsule_penetrates(a: &Body, b: &Body) -> Option<Vec2> {
    rounded::push(a.pos - b.pos, b.half_size, a.radius + b.radius)
}

#[inline(always)]
pub fn ball_capsule_toi(a: &Body, b: &Body, vel: Vec2) -> Option<f32> {
    rounded::toi(a.pos - b.pos, b.half_size, a.radius + b.radius, vel)
}

#[inline(always)]
pub fn ball_capsule_cast(a: &Body, b: &Body, vel: Vec2) -> Option<CastHit> {
    let entry = rounded::entry(a.pos - b.pos, b.half_size, a.radius + b.radius, vel)?;
    let (time, normal, centre) = hit(entry, a, vel);
    Some(CastHit {
        time,
        normal,
        point: centre - normal * a.radius,
    })
}

#[inline(always)]
pub fn ball_capsule_toi_and_exit(a: &Body, b: &Body, vel: Vec2) -> Option<(f32, f32)> {
    rounded::toi_and_exit(a.pos - b.pos, b.half_size, a.radius + b.radius, vel)
}

#[inline(always)]
pub fn ball_turned_capsule_collides(a: &Body, b: &Body) -> bool {
    let radii = a.radius + b.radius;
    rounded::contains(to_local(a.pos - b.pos, b.rot), b.half_size, radii)
}

#[inline(always)]
pub fn ball_turned_capsule_penetrates(a: &Body, b: &Body) -> Option<Vec2> {
    let radii = a.radius + b.radius;
    let push = rounded::push(to_local(a.pos - b.pos, b.rot), b.half_size, radii)?;
    Some(b.rot.rotate(push))
}

#[inline(always)]
pub fn ball_turned_capsule_toi(a: &Body, b: &Body, vel: Vec2) -> Option<f32> {
    let (a, b, vel) = in_frame_of(a, b, vel);
    ball_capsule_toi(&a, &b, vel)
}

#[inline(always)]
pub fn ball_turned_capsule_cast(a: &Body, b: &Body, vel: Vec2) -> Option<CastHit> {
    let (local_a, local_b, local_vel) = in_frame_of(a, b, vel);
    ball_capsule_cast(&local_a, &local_b, local_vel).map(|hit| to_world(hit, b))
}

#[inline(always)]
pub fn ball_turned_capsule_toi_and_exit(a: &Body, b: &Body, vel: Vec2) -> Option<(f32, f32)> {
    let (a, b, vel) = in_frame_of(a, b, vel);
    ball_capsule_toi_and_exit(&a, &b, vel)
}

/// Against a box, or a segment, the box of its core.
#[inline(always)]
pub fn capsule_box_collides(a: &Body, b: &Body) -> bool {
    rounded::contains(a.pos - b.pos, a.half_size + b.half_size, a.radius)
}

#[inline(always)]
pub fn capsule_box_penetrates(a: &Body, b: &Body) -> Option<Vec2> {
    rounded::push(a.pos - b.pos, a.half_size + b.half_size, a.radius)
}

#[inline(always)]
pub fn capsule_box_toi(a: &Body, b: &Body, vel: Vec2) -> Option<f32> {
    rounded::toi(a.pos - b.pos, a.half_size + b.half_size, a.radius, vel)
}

#[inline(always)]
pub fn capsule_box_cast(a: &Body, b: &Body, vel: Vec2) -> Option<CastHit> {
    let entry = rounded::entry(a.pos - b.pos, a.half_size + b.half_size, a.radius, vel)?;
    let (time, normal, centre) = hit(entry, a, vel);
    Some(CastHit {
        time,
        normal,
        point: touching(centre, normal, a.half_size, a.radius, b, 0.0),
    })
}

#[inline(always)]
pub fn capsule_box_toi_and_exit(a: &Body, b: &Body, vel: Vec2) -> Option<(f32, f32)> {
    rounded::toi_and_exit(a.pos - b.pos, a.half_size + b.half_size, a.radius, vel)
}

#[inline(always)]
pub fn capsule_capsule_collides(a: &Body, b: &Body) -> bool {
    rounded::contains(
        a.pos - b.pos,
        a.half_size + b.half_size,
        a.radius + b.radius,
    )
}

#[inline(always)]
pub fn capsule_capsule_penetrates(a: &Body, b: &Body) -> Option<Vec2> {
    rounded::push(
        a.pos - b.pos,
        a.half_size + b.half_size,
        a.radius + b.radius,
    )
}

#[inline(always)]
pub fn capsule_capsule_toi(a: &Body, b: &Body, vel: Vec2) -> Option<f32> {
    rounded::toi(
        a.pos - b.pos,
        a.half_size + b.half_size,
        a.radius + b.radius,
        vel,
    )
}

#[inline(always)]
pub fn capsule_capsule_cast(a: &Body, b: &Body, vel: Vec2) -> Option<CastHit> {
    let radii = a.radius + b.radius;
    let entry = rounded::entry(a.pos - b.pos, a.half_size + b.half_size, radii, vel)?;
    let (time, normal, centre) = hit(entry, a, vel);
    Some(CastHit {
        time,
        normal,
        point: touching(centre, normal, a.half_size, radii, b, b.radius),
    })
}

#[inline(always)]
pub fn capsule_capsule_toi_and_exit(a: &Body, b: &Body, vel: Vec2) -> Option<(f32, f32)> {
    rounded::toi_and_exit(
        a.pos - b.pos,
        a.half_size + b.half_size,
        a.radius + b.radius,
        vel,
    )
}
