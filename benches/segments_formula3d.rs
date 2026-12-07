//! The 3D queries of segments and capsules as a game would write them by hand, for the pairs
//! with a short formula, next to the basic pairs' in `formula3d.rs`, whose `Body` they take.
//!
//! A segment's or a capsule's body has its core as its half size: the box of no width along
//! it, which a capsule rounds by its radius. So a box against a segment is two boxes, and a
//! ball against a segment or a capsule, or two upright capsules, a point against a capsule, of
//! both radii, which has a short formula: the cylinder around its segment, and the ball at an
//! end. A capsule against a box or a segment is a point against the box of both cores rounded
//! by its radius, as a ball against a box. A capsule against a shape turned another way has no
//! short formula.
//!
//! In every pair, `a` moves at `vel` and `b` stands still.
//!
//! Every function is `#[inline(always)]`, as a game writes its formula into its loop.

use auburn3d::Vec3;
use auburn3d::prelude::CastHit;

use crate::formula3d::{Body, Entry, hit, rounded, sphere};

/// A capsule about the origin, of `radius` around the segment from `-d` to `d`, and a point at
/// `p` moving at `v`: the cylinder around the segment's line, and the ball at an end where the
/// point meets the cylinder past it. None of the pairs moves along the segment, where the
/// cylinder's equation is 0/0.
pub mod capsule {
    use super::{Entry, Vec3, sphere};

    /// The segment's point nearest `p`.
    #[inline(always)]
    fn nearest(p: Vec3, d: Vec3) -> Vec3 {
        d * (p.dot(d) / d.length_squared()).clamp(-1.0, 1.0)
    }

    #[inline(always)]
    pub fn contains(p: Vec3, d: Vec3, radius: f32) -> bool {
        p.distance_squared(nearest(p, d)) <= radius * radius
    }

    #[inline(always)]
    pub fn push(p: Vec3, d: Vec3, radius: f32) -> Option<Vec3> {
        sphere::push(p - nearest(p, d), radius)
    }

    /// The times at which the point's line crosses the cylinder of `radius` around the
    /// segment's line, and where along it the point is then, times `d · d`.
    #[inline(always)]
    fn cylinder(p: Vec3, d: Vec3, radius: f32, v: Vec3) -> Option<[(f32, f32); 2]> {
        // `|q|² (d · d) - (q · d)² = r² (d · d)`, at `q = p + v t`.
        let dd = d.length_squared();
        let (pd, vd) = (p.dot(d), v.dot(d));
        let a = dd * v.length_squared() - vd * vd;
        let b = dd * p.dot(v) - pd * vd;
        let c = dd * (p.length_squared() - radius * radius) - pd * pd;
        let discriminant = b * b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        Some([(-b - root) / a, (-b + root) / a].map(|t| (t, pd + vd * t)))
    }

    /// When the point's line enters the capsule, if it does, before now or after.
    #[inline(always)]
    fn enter(p: Vec3, d: Vec3, radius: f32, v: Vec3) -> Option<f32> {
        let [(t, along), _] = cylinder(p, d, radius, v)?;
        if along.abs() <= d.length_squared() {
            return Some(t);
        }
        let p = p - d * along.signum();
        let (b, c) = (p.dot(v), p.length_squared() - radius * radius);
        let discriminant = b * b - v.length_squared() * c;
        (discriminant >= 0.0).then(|| (-b - discriminant.sqrt()) / v.length_squared())
    }

    #[inline(always)]
    pub fn toi(p: Vec3, d: Vec3, radius: f32, v: Vec3) -> Option<f32> {
        if contains(p, d, radius) {
            return Some(0.0);
        }
        enter(p, d, radius, v).filter(|&t| t >= 0.0)
    }

    #[inline(always)]
    pub fn entry(p: Vec3, d: Vec3, radius: f32, v: Vec3) -> Option<Entry> {
        let t = toi(p, d, radius, v)?;
        let q = p + v * t;
        let out = q - nearest(q, d);
        let distance = out.length();
        let normal = if distance > 0.0 {
            out / distance
        } else {
            Vec3::X
        };
        Some((t, normal, (radius - distance).max(0.0)))
    }

    /// Each end as [`enter`] finds the entry: where the line crosses the cylinder, or the ball at
    /// an end if it crosses it past that end.
    #[inline(always)]
    pub fn toi_and_exit(p: Vec3, d: Vec3, radius: f32, v: Vec3) -> Option<(f32, f32)> {
        let entry = enter(p, d, radius, v)?;
        let [_, (exit, along)] = cylinder(p, d, radius, v)?;
        let exit = if along.abs() <= d.length_squared() {
            exit
        } else {
            let p = p - d * along.signum();
            let (b, c) = (p.dot(v), p.length_squared() - radius * radius);
            let discriminant = (b * b - v.length_squared() * c).max(0.0);
            (discriminant.sqrt() - b) / v.length_squared()
        };
        (exit >= 0.0).then_some((entry.max(0.0), exit))
    }
}

/// Where `a`, its center at `center`, touches `b`, both rounded boxes that don't turn, with the
/// unit normal out of `b`: the middle of where `a`'s core, moved against the normal by both
/// radii, meets `b`'s, out of `b`'s by its radius, as two boxes meet.
#[inline(always)]
fn touching(center: Vec3, normal: Vec3, a_half: Vec3, radii: f32, b: &Body, b_radius: f32) -> Vec3 {
    let core = center - normal * radii;
    let lo = (core - a_half).max(b.pos - b.half_size);
    let hi = (core + a_half).min(b.pos + b.half_size);
    0.5 * (lo + hi) + normal * b_radius
}

/// A segment or a capsule turned, with its core where it turns it: the same in the world.
#[inline(always)]
fn turned(b: &Body) -> Body {
    Body {
        half_size: b.rot * b.half_size,
        ..*b
    }
}

#[inline(always)]
pub fn ball_segment_collides(a: &Body, b: &Body) -> bool {
    capsule::contains(a.pos - b.pos, b.half_size, a.radius)
}

#[inline(always)]
pub fn ball_segment_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    capsule::push(a.pos - b.pos, b.half_size, a.radius)
}

#[inline(always)]
pub fn ball_segment_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    capsule::toi(a.pos - b.pos, b.half_size, a.radius, vel)
}

#[inline(always)]
pub fn ball_segment_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let entry = capsule::entry(a.pos - b.pos, b.half_size, a.radius, vel)?;
    let (time, normal, center) = hit(entry, a, vel);
    Some(CastHit {
        time,
        normal,
        point: center - normal * a.radius,
    })
}

#[inline(always)]
pub fn ball_segment_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    capsule::toi_and_exit(a.pos - b.pos, b.half_size, a.radius, vel)
}

#[inline(always)]
pub fn ball_turned_segment_collides(a: &Body, b: &Body) -> bool {
    ball_segment_collides(a, &turned(b))
}

#[inline(always)]
pub fn ball_turned_segment_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    ball_segment_penetrates(a, &turned(b))
}

#[inline(always)]
pub fn ball_turned_segment_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    ball_segment_toi(a, &turned(b), vel)
}

#[inline(always)]
pub fn ball_turned_segment_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    ball_segment_cast(a, &turned(b), vel)
}

#[inline(always)]
pub fn ball_turned_segment_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    ball_segment_toi_and_exit(a, &turned(b), vel)
}

#[inline(always)]
pub fn ball_capsule_collides(a: &Body, b: &Body) -> bool {
    capsule::contains(a.pos - b.pos, b.half_size, a.radius + b.radius)
}

#[inline(always)]
pub fn ball_capsule_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    capsule::push(a.pos - b.pos, b.half_size, a.radius + b.radius)
}

#[inline(always)]
pub fn ball_capsule_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    capsule::toi(a.pos - b.pos, b.half_size, a.radius + b.radius, vel)
}

#[inline(always)]
pub fn ball_capsule_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let entry = capsule::entry(a.pos - b.pos, b.half_size, a.radius + b.radius, vel)?;
    let (time, normal, center) = hit(entry, a, vel);
    Some(CastHit {
        time,
        normal,
        point: center - normal * a.radius,
    })
}

#[inline(always)]
pub fn ball_capsule_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    capsule::toi_and_exit(a.pos - b.pos, b.half_size, a.radius + b.radius, vel)
}

#[inline(always)]
pub fn ball_turned_capsule_collides(a: &Body, b: &Body) -> bool {
    ball_capsule_collides(a, &turned(b))
}

#[inline(always)]
pub fn ball_turned_capsule_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    ball_capsule_penetrates(a, &turned(b))
}

#[inline(always)]
pub fn ball_turned_capsule_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    ball_capsule_toi(a, &turned(b), vel)
}

#[inline(always)]
pub fn ball_turned_capsule_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    ball_capsule_cast(a, &turned(b), vel)
}

#[inline(always)]
pub fn ball_turned_capsule_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    ball_capsule_toi_and_exit(a, &turned(b), vel)
}

/// Against a box, or a segment, the box of its core.
#[inline(always)]
pub fn capsule_box_collides(a: &Body, b: &Body) -> bool {
    rounded::contains(a.pos - b.pos, a.half_size + b.half_size, a.radius)
}

#[inline(always)]
pub fn capsule_box_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    rounded::push(a.pos - b.pos, a.half_size + b.half_size, a.radius)
}

#[inline(always)]
pub fn capsule_box_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    rounded::toi(a.pos - b.pos, a.half_size + b.half_size, a.radius, vel)
}

#[inline(always)]
pub fn capsule_box_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let entry = rounded::entry(a.pos - b.pos, a.half_size + b.half_size, a.radius, vel)?;
    let (time, normal, center) = hit(entry, a, vel);
    Some(CastHit {
        time,
        normal,
        point: touching(center, normal, a.half_size, a.radius, b, 0.0),
    })
}

#[inline(always)]
pub fn capsule_box_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    rounded::toi_and_exit(a.pos - b.pos, a.half_size + b.half_size, a.radius, vel)
}

/// Two upright capsules: a point against the capsule of both cores and both radii.
#[inline(always)]
pub fn capsule_capsule_collides(a: &Body, b: &Body) -> bool {
    capsule::contains(
        a.pos - b.pos,
        a.half_size + b.half_size,
        a.radius + b.radius,
    )
}

#[inline(always)]
pub fn capsule_capsule_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    capsule::push(
        a.pos - b.pos,
        a.half_size + b.half_size,
        a.radius + b.radius,
    )
}

#[inline(always)]
pub fn capsule_capsule_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    capsule::toi(
        a.pos - b.pos,
        a.half_size + b.half_size,
        a.radius + b.radius,
        vel,
    )
}

#[inline(always)]
pub fn capsule_capsule_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let radii = a.radius + b.radius;
    let entry = capsule::entry(a.pos - b.pos, a.half_size + b.half_size, radii, vel)?;
    let (time, normal, center) = hit(entry, a, vel);
    Some(CastHit {
        time,
        normal,
        point: touching(center, normal, a.half_size, radii, b, b.radius),
    })
}

#[inline(always)]
pub fn capsule_capsule_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    capsule::toi_and_exit(
        a.pos - b.pos,
        a.half_size + b.half_size,
        a.radius + b.radius,
        vel,
    )
}
