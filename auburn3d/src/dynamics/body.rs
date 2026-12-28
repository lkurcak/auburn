//! A rigid body: where it is, how it moves, and what an impulse does to it.

use super::turn_by;
use crate::{DQuat, DVec3};

/// A rigid body, by its center of mass.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Body {
    /// In kilograms.
    pub mass: f64,
    /// Its moments of inertia about its center of mass, along its own axes, in kg m². Those are its
    /// principal axes, about which it spins without wobbling: a block's are along its edges.
    pub inertia: DVec3,
    /// Its center of mass, in the world.
    pub pos: DVec3,
    /// How it is turned: from its own axes to the world's.
    pub turn: DQuat,
    /// Its center of mass's velocity, in m/s.
    pub vel: DVec3,
    /// Its angular velocity, in the world's axes, in rad/s.
    pub spin: DVec3,
}

impl Body {
    /// A body of a mass and its moments of inertia along its own axes, at rest at the origin,
    /// all more than 0 and finite.
    pub fn new(mass: f64, inertia: DVec3) -> Self {
        debug_assert!(
            mass > 0.0 && mass.is_finite(),
            "a body's mass is more than 0 and finite: {mass}"
        );
        debug_assert!(
            inertia.min_element() > 0.0 && inertia.is_finite(),
            "a body's moments of inertia are more than 0 and finite: {inertia}"
        );
        Self {
            mass,
            inertia,
            pos: DVec3::ZERO,
            turn: DQuat::IDENTITY,
            vel: DVec3::ZERO,
            spin: DVec3::ZERO,
        }
    }

    /// A solid block of a mass and a half size, at rest at the origin.
    pub fn block(mass: f64, half: DVec3) -> Self {
        let sq = half * half;
        let inertia = DVec3::new(sq.y + sq.z, sq.x + sq.z, sq.x + sq.y) * (mass / 3.0);
        Self::new(mass, inertia)
    }

    /// A solid ball of a mass and a radius, at rest at the origin.
    pub fn ball(mass: f64, radius: f64) -> Self {
        Self::new(mass, DVec3::splat(0.4 * mass * radius * radius))
    }

    /// A solid capsule along its own y axis, as a limb, at rest at the origin: every place within
    /// `radius` of the segment from `half` below its middle to `half` above.
    pub fn capsule(mass: f64, half: f64, radius: f64) -> Self {
        // A cylinder and two half balls, by how much of it each is.
        let round = 2.0 * radius / (3.0 * half + 2.0 * radius) * mass;
        let straight = mass - round;
        let sq = radius * radius;
        let along = (0.5 * straight + 0.4 * round) * sq;
        let across = straight * (0.25 * sq + half * half / 3.0)
            + round * (0.4 * sq + half * half + 0.75 * half * radius);
        Self::new(mass, DVec3::new(across, along, across))
    }

    /// A body that nothing pushes: what stands still, or moves only as the game says, by the `vel`
    /// and the `spin` it is given, as a lift. Others are joined to it as to any body.
    ///
    /// It weighs infinitely much, so its momentum and its energy are none to count, and are 0.
    pub fn unmoved(pos: DVec3, turn: DQuat) -> Self {
        Self {
            mass: f64::INFINITY,
            inertia: DVec3::INFINITY,
            pos,
            turn,
            vel: DVec3::ZERO,
            spin: DVec3::ZERO,
        }
    }

    /// Where a point of the body is in the world, given in its own frame.
    pub fn point(&self, local: DVec3) -> DVec3 {
        self.pos + self.turn * local
    }

    /// The velocity of the body's point that is at a place in the world.
    pub fn vel_at(&self, at: DVec3) -> DVec3 {
        self.vel + self.spin.cross(at - self.pos)
    }

    /// Its angular momentum about its center of mass.
    pub fn angular_momentum(&self) -> DVec3 {
        if self.mass == f64::INFINITY {
            return DVec3::ZERO;
        }
        self.turn * (self.inertia * (self.turn.inverse() * self.spin))
    }

    /// The angular velocity that an angular momentum is, for the body as it is turned now.
    pub fn spin_of(&self, angular_momentum: DVec3) -> DVec3 {
        spin_of(self.inertia, self.turn, angular_momentum)
    }

    /// Pushes it by an impulse, in N s, at a place in the world.
    pub fn push(&mut self, impulse: DVec3, at: DVec3) {
        self.vel += impulse / self.mass;
        self.spin += self.spin_of((at - self.pos).cross(impulse));
    }

    /// Twists it by an angular impulse, in N m s.
    pub fn twist(&mut self, angular_impulse: DVec3) {
        self.spin += self.spin_of(angular_impulse);
    }

    /// How much an impulse of 1 along a direction, at a place, speeds that place up along it:
    /// the inverse of the mass that the push meets there.
    pub fn give(&self, along: DVec3, at: DVec3) -> f64 {
        let lever = (at - self.pos).cross(along);
        1.0 / self.mass + lever.dot(self.spin_of(lever))
    }

    /// Its kinetic energy, in joules.
    pub fn energy(&self) -> f64 {
        if self.mass == f64::INFINITY {
            return 0.0;
        }
        0.5 * self.mass * self.vel.length_squared() + 0.5 * self.spin.dot(self.angular_momentum())
    }

    /// Moves it on through a step, with nothing acting on it. Its angular momentum is kept, so a
    /// body that tumbles neither gains any nor loses it.
    pub fn advance(&mut self, dt: f64) {
        self.advance_carrying(dt, |_| DVec3::ZERO);
    }

    /// The same, for a body that carries what spins on it, as a flywheel or a car's wheels.
    ///
    /// `carried` is the angular momentum of that, for a way the body may be turned. The body's own
    /// and that keep their sum, so a spinning wheel resists being turned, as a gyroscope does.
    pub fn advance_carrying(&mut self, dt: f64, carried: impl Fn(DQuat) -> DVec3) {
        if self.mass == f64::INFINITY {
            self.pos += self.vel * dt;
            self.turn = (turn_by(self.spin * dt) * self.turn).normalize();
            return;
        }
        let kept = self.angular_momentum() + carried(self.turn);
        // The spin halfway through the step turns it the whole way: the midpoint rule, which
        // holds a tumbling body's energy far better than its spin at the start would.
        let halfway = (turn_by(self.spin * (0.5 * dt)) * self.turn).normalize();
        let spin = spin_of(self.inertia, halfway, kept - carried(halfway));
        self.pos += self.vel * dt;
        self.turn = (turn_by(spin * dt) * self.turn).normalize();
        self.spin = spin_of(self.inertia, self.turn, kept - carried(self.turn));
    }
}

fn spin_of(inertia: DVec3, turn: DQuat, angular_momentum: DVec3) -> DVec3 {
    turn * ((turn.inverse() * angular_momentum) / inertia)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block that tumbles about no axis of its own, as a car thrown off a jump.
    fn tumbling() -> Body {
        let mut body = Body::block(1200.0, DVec3::new(0.8, 0.3, 2.0));
        body.spin = DVec3::new(3.0, 1.0, 0.4);
        body.vel = DVec3::new(1.0, 2.0, 3.0);
        body
    }

    #[test]
    fn a_tumbling_body_keeps_its_angular_momentum_and_its_energy() {
        let mut body = tumbling();
        let (momentum, energy) = (body.angular_momentum(), body.energy());
        for _ in 0..240 * 20 {
            body.advance(1.0 / 240.0);
        }
        let drift = (body.angular_momentum() - momentum).length() / momentum.length();
        // Kept but for the rounding of 4800 steps.
        assert!(drift < 1e-10, "angular momentum drifted by {drift}");
        let drift = (body.energy() - energy).abs() / energy;
        assert!(drift < 1e-4, "energy drifted by {drift}");
    }

    #[test]
    fn it_moves_straight_at_its_velocity() {
        let mut body = tumbling();
        for _ in 0..240 {
            body.advance(1.0 / 240.0);
        }
        assert!((body.pos - DVec3::new(1.0, 2.0, 3.0)).length() < 1e-12);
    }

    #[test]
    fn a_push_off_center_spins_it() {
        let mut body = Body::block(2.0, DVec3::splat(0.5));
        // Up, at its right side: it rises, and rolls about +z, the way that takes x to y.
        body.push(DVec3::Y, DVec3::X * 0.5);
        assert_eq!(body.vel, DVec3::new(0.0, 0.5, 0.0));
        assert!(body.spin.z > 0.0 && body.spin.x == 0.0 && body.spin.y == 0.0);
        // The place it was pushed at sped up by `give`.
        let sped = body.vel_at(DVec3::X * 0.5).y;
        let rest = Body::block(2.0, DVec3::splat(0.5));
        assert!((sped - rest.give(DVec3::Y, DVec3::X * 0.5)).abs() < 1e-15);
    }

    /// Against its own sum over many small cubes.
    #[test]
    fn a_capsule_is_as_hard_to_turn_as_its_parts_together() {
        let (mass, half, radius) = (3.0, 0.2, 0.1);
        let cubes = 60;
        let side = 2.0 * (half + radius) / f64::from(cubes);
        let (mut count, mut sum) = (0.0, DVec3::ZERO);
        let middle = |i: i32| (f64::from(i) + 0.5) * side - half - radius;
        for (x, y, z) in (0..cubes).flat_map(|x| {
            (0..cubes).flat_map(move |y| (0..cubes).map(move |z| (x, y, z)))
        }) {
            let at = DVec3::new(middle(x), middle(y), middle(z));
            let core = DVec3::Y * at.y.clamp(-half, half);
            if (at - core).length() <= radius {
                let sq = at * at;
                count += 1.0;
                sum += DVec3::new(sq.y + sq.z, sq.x + sq.z, sq.x + sq.y);
            }
        }
        let inertia = sum * (mass / count);
        let body = Body::capsule(mass, half, radius);
        assert!(((body.inertia - inertia) / inertia).abs().max_element() < 0.02);
        // With no length, it is a ball.
        let ball = Body::ball(mass, radius).inertia;
        assert!((Body::capsule(mass, 0.0, radius).inertia - ball).length() < 1e-15);
    }

    #[test]
    fn an_unmoved_body_goes_only_where_it_is_told() {
        let mut lift = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
        lift.push(DVec3::splat(1e6), DVec3::X);
        lift.twist(DVec3::splat(1e6));
        lift.advance(1.0);
        assert_eq!(lift, Body::unmoved(DVec3::ZERO, DQuat::IDENTITY));
        lift.vel = DVec3::Y;
        lift.advance(0.5);
        assert_eq!(lift.pos, DVec3::Y * 0.5);
        assert_eq!((lift.energy(), lift.angular_momentum()), (0.0, DVec3::ZERO));
    }
}
