//! The 3D queries as a game would write them by hand, for the pairs with a short formula.
//!
//! As in 2D, each pair comes down to a point against a shape at the origin: the moving shape's
//! center against the other shape grown by it. Two balls are a point against a sphere of both
//! radii, two boxes a point against a box of both half sizes, and a ball against a box a point
//! against a rounded box. A turned box does the same in its own frame.
//!
//! A ball cast against a box has no short formula, as the rounded box has edges as well as
//! corners, and neither do two boxes turned different ways.
//!
//! In every pair, `a` moves at `vel` and `b` stands still.
//!
//! Every function is `#[inline(always)]`, as a game writes its formula into its loop.

use auburn3d::prelude::CastHit;
use auburn3d::{Quat, Vec3};

/// A shape as a game would keep it: where it is, how it's turned, and how big it is.
pub struct Body {
    pub pos: Vec3,
    pub rot: Quat,
    /// The radius, if it is a ball.
    pub radius: f32,
    /// The half size, if it is a box, and the core's, if it is a segment or a capsule: the box
    /// of no width along it, from `-half_size` to `half_size`.
    pub half_size: Vec3,
}

/// The time, the normal out of the shape, and how deep the point is in it then: 0 unless it
/// is inside from the start.
pub type Entry = (f32, Vec3, f32);

/// A sphere of `radius` at the origin, and a point at `p` moving at `v`.
pub mod sphere {
    use super::{Entry, Vec3};

    #[inline(always)]
    pub fn contains(p: Vec3, radius: f32) -> bool {
        p.length_squared() <= radius * radius
    }

    #[inline(always)]
    pub fn push(p: Vec3, radius: f32) -> Option<Vec3> {
        let squared = p.length_squared();
        if squared > radius * radius {
            return None;
        }
        let d = squared.sqrt();
        Some(if d > 0.0 {
            p * ((radius - d) / d)
        } else {
            Vec3::new(radius, 0.0, 0.0)
        })
    }

    #[inline(always)]
    pub fn toi(p: Vec3, radius: f32, v: Vec3) -> Option<f32> {
        let c = p.length_squared() - radius * radius;
        if c <= 0.0 {
            return Some(0.0);
        }
        let b = p.dot(v);
        if b >= 0.0 {
            return None;
        }
        let discriminant = b * b - v.length_squared() * c;
        if discriminant < 0.0 {
            return None;
        }
        Some(c / (-b + discriminant.sqrt()))
    }

    #[inline(always)]
    pub fn entry(p: Vec3, radius: f32, v: Vec3) -> Option<Entry> {
        let t = toi(p, radius, v)?;
        let q = p + v * t;
        let d = q.length();
        let normal = if d > 0.0 { q / d } else { Vec3::X };
        Some((t, normal, (radius - d).max(0.0)))
    }

    /// When the point is in the sphere from now on: from when to when. None of the pairs is at
    /// rest, where the exit would be 0/0.
    #[inline(always)]
    pub fn toi_and_exit(p: Vec3, radius: f32, v: Vec3) -> Option<(f32, f32)> {
        let c = p.length_squared() - radius * radius;
        let b = p.dot(v);
        let a = v.length_squared();
        let discriminant = b * b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        // The exit times `a`: negative once the point has gone through.
        let far = discriminant.sqrt() - b;
        if far < 0.0 {
            return None;
        }
        let entry = if c <= 0.0 { 0.0 } else { c / far };
        Some((entry, far / a))
    }
}

/// A box of `half` size at the origin, and a point at `p` moving at `v`: the slab test.
pub mod aabb {
    use super::{Entry, Vec3};

    #[inline(always)]
    pub fn contains(p: Vec3, half: Vec3) -> bool {
        p.abs().cmple(half).all()
    }

    #[inline(always)]
    pub fn push(p: Vec3, half: Vec3) -> Option<Vec3> {
        let depth = half - p.abs();
        if depth.min_element() < 0.0 {
            return None;
        }
        Some(if depth.x < depth.y && depth.x < depth.z {
            Vec3::new(depth.x.copysign(p.x), 0.0, 0.0)
        } else if depth.y < depth.z {
            Vec3::new(0.0, depth.y.copysign(p.y), 0.0)
        } else {
            Vec3::new(0.0, 0.0, depth.z.copysign(p.z))
        })
    }

    #[inline(always)]
    pub fn toi(p: Vec3, half: Vec3, v: Vec3) -> Option<f32> {
        let inv = v.recip();
        let (t1, t2) = ((-half - p) * inv, (half - p) * inv);
        let (entry, exit) = (t1.min(t2).max_element(), t1.max(t2).min_element());
        (entry <= exit && exit >= 0.0).then_some(entry.max(0.0))
    }

    #[inline(always)]
    pub fn toi_and_exit(p: Vec3, half: Vec3, v: Vec3) -> Option<(f32, f32)> {
        let inv = v.recip();
        let (t1, t2) = ((-half - p) * inv, (half - p) * inv);
        let (entry, exit) = (t1.min(t2).max_element(), t1.max(t2).min_element());
        (entry <= exit && exit >= 0.0).then_some((entry.max(0.0), exit))
    }

    #[inline(always)]
    pub fn entry(p: Vec3, half: Vec3, v: Vec3) -> Option<Entry> {
        let inv = v.recip();
        let (t1, t2) = ((-half - p) * inv, (half - p) * inv);
        let near = t1.min(t2);
        let (entry, exit) = (near.max_element(), t1.max(t2).min_element());
        if entry > exit || exit < 0.0 {
            return None;
        }
        if entry < 0.0 {
            // Inside already: out across the nearest side.
            let depth = half - p.abs();
            return Some(if depth.x < depth.y && depth.x < depth.z {
                (0.0, Vec3::new(1f32.copysign(p.x), 0.0, 0.0), depth.x)
            } else if depth.y < depth.z {
                (0.0, Vec3::new(0.0, 1f32.copysign(p.y), 0.0), depth.y)
            } else {
                (0.0, Vec3::new(0.0, 0.0, 1f32.copysign(p.z)), depth.z)
            });
        }
        let normal = if near.x > near.y && near.x > near.z {
            Vec3::new(-v.x.signum(), 0.0, 0.0)
        } else if near.y > near.z {
            Vec3::new(0.0, -v.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, -v.z.signum())
        };
        Some((entry, normal, 0.0))
    }
}

/// A box of `half` size at the origin rounded by `radius`, and a point at `p`.
pub mod rounded {
    use super::Vec3;

    #[inline(always)]
    pub fn contains(p: Vec3, half: Vec3, radius: f32) -> bool {
        (p.abs() - half).max(Vec3::ZERO).length_squared() <= radius * radius
    }

    #[inline(always)]
    pub fn push(p: Vec3, half: Vec3, radius: f32) -> Option<Vec3> {
        let out = p.abs() - half;
        if out.max_element() <= 0.0 {
            // The center is in the box: out across the nearest side.
            return Some(if out.x > out.y && out.x > out.z {
                Vec3::new((radius - out.x).copysign(p.x), 0.0, 0.0)
            } else if out.y > out.z {
                Vec3::new(0.0, (radius - out.y).copysign(p.y), 0.0)
            } else {
                Vec3::new(0.0, 0.0, (radius - out.z).copysign(p.z))
            });
        }
        let out = out.max(Vec3::ZERO);
        let squared = out.length_squared();
        if squared > radius * radius {
            return None;
        }
        let d = squared.sqrt();
        Some(out.copysign(p) * ((radius - d) / d))
    }
}

/// `a`'s center where it first touches `b`, from an entry relative to `b`'s center: moved out
/// along the normal if it starts inside.
#[inline(always)]
pub fn hit((time, normal, depth): Entry, a: &Body, vel: Vec3) -> (f32, Vec3, Vec3) {
    (time, normal, a.pos + vel * time + normal * depth)
}

#[inline(always)]
pub fn point_ball_collides(a: &Body, b: &Body) -> bool {
    sphere::contains(a.pos - b.pos, b.radius)
}

#[inline(always)]
pub fn point_ball_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    sphere::push(a.pos - b.pos, b.radius)
}

#[inline(always)]
pub fn point_ball_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    sphere::toi(a.pos - b.pos, b.radius, vel)
}

#[inline(always)]
pub fn point_ball_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let (time, normal, point) = hit(sphere::entry(a.pos - b.pos, b.radius, vel)?, a, vel);
    Some(CastHit {
        time,
        normal,
        point,
    })
}

#[inline(always)]
pub fn point_ball_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    sphere::toi_and_exit(a.pos - b.pos, b.radius, vel)
}

#[inline(always)]
pub fn ball_ball_collides(a: &Body, b: &Body) -> bool {
    sphere::contains(a.pos - b.pos, a.radius + b.radius)
}

#[inline(always)]
pub fn ball_ball_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    sphere::push(a.pos - b.pos, a.radius + b.radius)
}

#[inline(always)]
pub fn ball_ball_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    sphere::toi(a.pos - b.pos, a.radius + b.radius, vel)
}

#[inline(always)]
pub fn ball_ball_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let entry = sphere::entry(a.pos - b.pos, a.radius + b.radius, vel)?;
    let (time, normal, center) = hit(entry, a, vel);
    Some(CastHit {
        time,
        normal,
        point: center - normal * a.radius,
    })
}

#[inline(always)]
pub fn ball_ball_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    sphere::toi_and_exit(a.pos - b.pos, a.radius + b.radius, vel)
}

#[inline(always)]
pub fn point_box_collides(a: &Body, b: &Body) -> bool {
    aabb::contains(a.pos - b.pos, b.half_size)
}

#[inline(always)]
pub fn point_box_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    aabb::push(a.pos - b.pos, b.half_size)
}

#[inline(always)]
pub fn point_box_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    aabb::toi(a.pos - b.pos, b.half_size, vel)
}

#[inline(always)]
pub fn point_box_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let (time, normal, point) = hit(aabb::entry(a.pos - b.pos, b.half_size, vel)?, a, vel);
    Some(CastHit {
        time,
        normal,
        point,
    })
}

#[inline(always)]
pub fn point_box_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    aabb::toi_and_exit(a.pos - b.pos, b.half_size, vel)
}

#[inline(always)]
pub fn ball_box_collides(a: &Body, b: &Body) -> bool {
    rounded::contains(a.pos - b.pos, b.half_size, a.radius)
}

#[inline(always)]
pub fn ball_box_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    rounded::push(a.pos - b.pos, b.half_size, a.radius)
}

#[inline(always)]
pub fn box_box_collides(a: &Body, b: &Body) -> bool {
    aabb::contains(a.pos - b.pos, a.half_size + b.half_size)
}

#[inline(always)]
pub fn box_box_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    aabb::push(a.pos - b.pos, a.half_size + b.half_size)
}

#[inline(always)]
pub fn box_box_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    aabb::toi(a.pos - b.pos, a.half_size + b.half_size, vel)
}

#[inline(always)]
pub fn box_box_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let entry = aabb::entry(a.pos - b.pos, a.half_size + b.half_size, vel)?;
    let (time, normal, center) = hit(entry, a, vel);
    // The middle of where the boxes meet.
    let lo = (center - a.half_size).max(b.pos - b.half_size);
    let hi = (center + a.half_size).min(b.pos + b.half_size);
    Some(CastHit {
        time,
        normal,
        point: 0.5 * (lo + hi),
    })
}

#[inline(always)]
pub fn box_box_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    aabb::toi_and_exit(a.pos - b.pos, a.half_size + b.half_size, vel)
}

#[inline(always)]
pub fn point_turned_box_collides(a: &Body, b: &Body) -> bool {
    aabb::contains(b.rot.inverse() * (a.pos - b.pos), b.half_size)
}

#[inline(always)]
pub fn point_turned_box_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    aabb::push(b.rot.inverse() * (a.pos - b.pos), b.half_size).map(|push| b.rot * push)
}

#[inline(always)]
pub fn point_turned_box_toi(a: &Body, b: &Body, vel: Vec3) -> Option<f32> {
    let to_local = b.rot.inverse();
    aabb::toi(to_local * (a.pos - b.pos), b.half_size, to_local * vel)
}

#[inline(always)]
pub fn point_turned_box_cast(a: &Body, b: &Body, vel: Vec3) -> Option<CastHit> {
    let to_local = b.rot.inverse();
    let local = to_local * (a.pos - b.pos);
    let (time, normal, depth) = aabb::entry(local, b.half_size, to_local * vel)?;
    let (time, normal, point) = hit((time, b.rot * normal, depth), a, vel);
    Some(CastHit {
        time,
        normal,
        point,
    })
}

#[inline(always)]
pub fn point_turned_box_toi_and_exit(a: &Body, b: &Body, vel: Vec3) -> Option<(f32, f32)> {
    let to_local = b.rot.inverse();
    aabb::toi_and_exit(to_local * (a.pos - b.pos), b.half_size, to_local * vel)
}

#[inline(always)]
pub fn ball_turned_box_collides(a: &Body, b: &Body) -> bool {
    rounded::contains(b.rot.inverse() * (a.pos - b.pos), b.half_size, a.radius)
}

#[inline(always)]
pub fn ball_turned_box_penetrates(a: &Body, b: &Body) -> Option<Vec3> {
    let push = rounded::push(b.rot.inverse() * (a.pos - b.pos), b.half_size, a.radius)?;
    Some(b.rot * push)
}
