//! What holds two bodies together, and how far it lets them turn.

use super::Body;
use crate::{DMat3, DQuat, DVec3};

/// How fast a joint that has come apart, or gone past a limit, is brought back, at most, in m/s and
/// in rad/s. What a step adds is far below it, so it only holds back a joint that a game set down
/// apart: without it, one a meter apart would come together at 240 m/s.
const MENDS: f64 = 2.0;

/// A joint between two bodies: a place on each that stays in one place, and the ways they may turn
/// about it.
///
/// It is what the joint is, the same for every step, and both bodies' own frames are what it is
/// given in. Unless [`with_rest`](Self::with_rest) says otherwise, it is at rest, all its angles 0,
/// while the two are turned alike.
///
/// Each step, [`hold`](Self::hold) makes a [`Hold`] of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    /// Where it is on each body, in its own frame.
    on: [DVec3; 2],
    /// How the second body is turned at rest, in the first one's frame.
    rest: DQuat,
    turns: Turns,
}

/// The ways a joint lets its bodies turn. The axes are of unit length, in the first body's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turns {
    Any,
    Within { axis: DVec3, swing: f64, twist: f64 },
    About { axis: DVec3, range: Option<[f64; 2]> },
}

impl Joint {
    /// A ball joint, as a shoulder or a hip: the bodies turn about it any way.
    ///
    /// `on_a` and `on_b` are where it is on each body, in the body's own frame, from its center of
    /// mass.
    pub fn ball(on_a: DVec3, on_b: DVec3) -> Self {
        Self {
            on: [on_a, on_b],
            rest: DQuat::IDENTITY,
            turns: Turns::Any,
        }
    }

    /// A ball joint with limits, by an axis of the first body's at rest, as the way down an arm.
    ///
    /// - `swing`: how far that axis of the second body may lean away from the first one's, any
    ///   way: a cone.
    /// - `twist`: how far the second may turn about it, either way.
    ///
    /// Both are in radians, from 0 to less than π.
    pub fn ball_within(on_a: DVec3, on_b: DVec3, axis: DVec3, swing: f64, twist: f64) -> Self {
        let limits = 0.0..std::f64::consts::PI;
        debug_assert!(
            limits.contains(&swing) && limits.contains(&twist),
            "a ball joint's limits are from 0 to less than π: {swing}, {twist}"
        );
        let axis = unit(axis);
        Self {
            turns: Turns::Within { axis, swing, twist },
            ..Self::ball(on_a, on_b)
        }
    }

    /// A hinge, as a knee or a door's: the bodies turn about one axis alone, which is given in the
    /// first body's frame.
    pub fn hinge(on_a: DVec3, on_b: DVec3, axis: DVec3) -> Self {
        let axis = unit(axis);
        Self {
            turns: Turns::About { axis, range: None },
            ..Self::ball(on_a, on_b)
        }
    }

    /// A hinge that turns no further than from `least` to `most`, in radians: the
    /// [`angle`](Self::angle) of the second body, from more than -π to less than π.
    pub fn hinge_within(on_a: DVec3, on_b: DVec3, axis: DVec3, least: f64, most: f64) -> Self {
        let pi = std::f64::consts::PI;
        debug_assert!(
            -pi < least && least <= most && most < pi,
            "a hinge turns from its least angle to its most, between -π and π: {least}, {most}"
        );
        let axis = unit(axis);
        let range = Some([least, most]);
        Self {
            turns: Turns::About { axis, range },
            ..Self::ball(on_a, on_b)
        }
    }

    /// The same, at rest while the second body is turned by `rest` in the first one's frame.
    pub fn with_rest(self, rest: DQuat) -> Self {
        Self { rest, ..self }
    }

    /// Where it is in the world, by each of the bodies: one place, but for what the
    /// joint is apart.
    pub fn places(&self, a: &Body, b: &Body) -> [DVec3; 2] {
        [a.point(self.on[0]), b.point(self.on[1])]
    }

    /// How the second body is turned from rest, in the first one's frame.
    pub fn turned(&self, a: &Body, b: &Body) -> DQuat {
        a.turn.inverse() * b.turn * self.rest.inverse()
    }

    /// How far a hinge is turned from rest: the second body about the axis, counterclockwise as
    /// seen from the axis' tip, in radians from -π to π. For a ball joint with limits, how
    /// far it is twisted about its axis, and for one with none, 0.
    pub fn angle(&self, a: &Body, b: &Body) -> f64 {
        match self.turns {
            Turns::Any => 0.0,
            Turns::Within { axis, .. } | Turns::About { axis, .. } => {
                twist(self.turned(a, b), axis)
            }
        }
    }

    /// How far the axis of the second body leans away from the first one's, in radians: what a
    /// ball joint's `swing` limits. For a hinge, how far its two halves are out of line, about 0,
    /// and for a ball joint without limits, 0.
    pub fn swing(&self, a: &Body, b: &Body) -> f64 {
        match self.turns {
            Turns::Any => 0.0,
            Turns::Within { axis, .. } | Turns::About { axis, .. } => {
                between(axis, self.turned(a, b) * axis)
            }
        }
    }

    /// What holds the bodies together through a step of `dt` seconds, from how they are and move
    /// as it starts: after what else acts on them has pushed them, and before
    /// [`Body::advance`].
    pub fn hold(&self, a: &Body, b: &Body, dt: f64) -> Hold {
        debug_assert!(dt > 0.0, "a step takes more than no time: {dt}");
        let places = self.places(a, b);
        let arms = [places[0] - a.pos, places[1] - b.pos];
        let inverse = [a, b].map(inverse_inertia);
        let mut hold = Hold {
            joint: *self,
            dt,
            arms,
            inverse,
            apart: places[1] - places[0],
            due: DVec3::ZERO,
            give: inverted(give_at(a, b, arms, inverse)),
            rows: [Row::default(); 4],
            count: 0,
        };
        match self.turns {
            Turns::Any => {}
            Turns::Within { axis, swing, twist } => {
                let axes = self.axes(a, b, axis);
                let across = axes[0].cross(axes[1]);
                let length = across.length();
                // In line, it leans no way yet, so any way across does.
                let leaning = if length > 1e-9 {
                    across / length
                } else {
                    axes[0].any_orthonormal_vector()
                };
                hold.row(Reads::Swing, leaning, Some(swing));
                // What twists it turns it about the way between the two axes.
                let about = (axes[0] + axes[1]) / (1.0 + axes[0].dot(axes[1])).max(1e-3);
                hold.row(Reads::Twist(1.0), about, Some(twist));
                hold.row(Reads::Twist(-1.0), -about, Some(twist));
            }
            Turns::About { axis, range } => {
                let along = a.turn * axis;
                let first = along.any_orthonormal_vector();
                for across in [first, along.cross(first)] {
                    hold.row(Reads::Out(across), across, None);
                }
                if let Some([least, most]) = range {
                    hold.row(Reads::Twist(1.0), along, Some(most));
                    hold.row(Reads::Twist(-1.0), -along, Some(-least));
                }
            }
        }
        for row in &mut hold.rows[..hold.count] {
            row.now = self.reads(row.reads, a, b);
        }
        hold.look_ahead(a, b);
        hold
    }

    /// Its axis by each of the bodies, in the world.
    fn axes(&self, a: &Body, b: &Body, axis: DVec3) -> [DVec3; 2] {
        [a.turn * axis, b.turn * (self.rest.inverse() * axis)]
    }

    fn reads(&self, reads: Reads, a: &Body, b: &Body) -> f64 {
        match (reads, self.turns) {
            (_, Turns::Any) => 0.0,
            (Reads::Swing, _) => self.swing(a, b),
            (Reads::Twist(way), _) => way * self.angle(a, b),
            (Reads::Out(across), Turns::Within { axis, .. } | Turns::About { axis, .. }) => {
                let axes = self.axes(a, b, axis);
                across.dot(axes[0].cross(axes[1]))
            }
        }
    }
}

/// A [`Joint`] through one step. The next makes its own.
///
/// [`solve`](Self::solve) gives the bodies the speeds by which they are together where the step
/// ends, and not only where it starts, as they turn on the way. So nothing has to move them back
/// together after, and what swings keeps its energy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    joint: Joint,
    dt: f64,
    arms: [DVec3; 2],
    inverse: [DMat3; 2],
    /// From the first body's place to the second's, as the step starts.
    apart: DVec3,
    /// How fast the places have to come together to meet as the step ends.
    due: DVec3,
    /// The impulse that takes away a speed between them.
    give: DMat3,
    rows: [Row; 4],
    count: usize,
}

/// One way to turn that is held, or that has a limit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Row {
    reads: Reads,
    /// What the second body turns about, past the first, for what is read to grow.
    along: DVec3,
    /// The most that may be read. None where it is held to 0.
    most: Option<f64>,
    /// What is read as the step starts.
    now: f64,
    /// How fast it has to turn back to be where it may as the step ends.
    due: f64,
    give: f64,
    twisted: f64,
}

/// What a [`Row`] holds, in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Reads {
    #[default]
    Swing,
    /// The angle about the axis, or that backwards.
    Twist(f64),
    /// How far a hinge's two halves are out of line, about a direction.
    Out(DVec3),
}

impl Hold {
    fn row(&mut self, reads: Reads, along: DVec3, most: Option<f64>) {
        self.rows[self.count] = Row {
            reads,
            along,
            most,
            give: along.dot((self.inverse[0] + self.inverse[1]) * along),
            ..Row::default()
        };
        self.count += 1;
    }

    /// Looks anew at where the step will take the bodies, as they move now. [`Joint::hold`] has,
    /// from how they moved before any round. The rounds change how they turn, and so how their
    /// paths bend: looked at again halfway through the rounds, a swinging arm of two parts keeps
    /// its energy more than ten times as well.
    pub fn look_ahead(&mut self, a: &Body, b: &Body) {
        let dt = self.dt;
        let ahead = [a, b].map(|body| {
            let mut ahead = *body;
            ahead.advance(dt);
            ahead
        });
        let [end_a, end_b] = self.joint.places(&ahead[0], &ahead[1]);
        // By how much more than in a straight line they come apart, and any that they are.
        let bends = end_b - end_a - self.apart - self.moving(a, b) * dt;
        self.due = (bends + self.apart.clamp_length_max(MENDS * dt)) / dt;
        for row in &mut self.rows[..self.count] {
            let turns = row.along.dot(b.spin - a.spin) * dt;
            let end = self.joint.reads(row.reads, &ahead[0], &ahead[1]);
            let bends = wrap(end - row.now) - turns;
            let past = match row.most {
                Some(most) => (row.now - most).min(MENDS * dt),
                None => row.now.clamp(-MENDS * dt, MENDS * dt),
            };
            row.due = (bends + past) / dt;
        }
    }

    /// One round: holds the bodies together, and to the ways they may turn. As each joint and
    /// [`Contact`](super::Contact) of a body changes what the others have to do, a game solves
    /// them all, a few rounds.
    pub fn solve(&mut self, a: &mut Body, b: &mut Body) {
        for row in &mut self.rows[..self.count] {
            let turning = row.along.dot(b.spin - a.spin) + row.due;
            let mut twisted = row.twisted - turning / row.give;
            if row.most.is_some() {
                // A limit only holds back.
                twisted = twisted.min(0.0);
            }
            let more = row.along * (twisted - row.twisted);
            row.twisted = twisted;
            a.spin -= self.inverse[0] * more;
            b.spin += self.inverse[1] * more;
        }
        let push = self.give * -(self.moving(a, b) + self.due);
        a.vel -= push / a.mass;
        a.spin -= self.inverse[0] * self.arms[0].cross(push);
        b.vel += push / b.mass;
        b.spin += self.inverse[1] * self.arms[1].cross(push);
    }

    /// How fast the second body's place leaves the first one's.
    fn moving(&self, a: &Body, b: &Body) -> DVec3 {
        b.vel + b.spin.cross(self.arms[1]) - a.vel - a.spin.cross(self.arms[0])
    }
}

/// How much an impulse of 1 at the joint, each way, speeds the bodies' places there apart.
fn give_at(a: &Body, b: &Body, arms: [DVec3; 2], inverse: [DMat3; 2]) -> DMat3 {
    let mut give = DMat3::from_diagonal(DVec3::splat(1.0 / a.mass + 1.0 / b.mass));
    for (arm, inverse) in arms.into_iter().zip(inverse) {
        let lever = DMat3::from_cols(
            DVec3::new(0.0, arm.z, -arm.y),
            DVec3::new(-arm.z, 0.0, arm.x),
            DVec3::new(arm.y, -arm.x, 0.0),
        );
        give += lever.transpose() * inverse * lever;
    }
    give
}

/// The inverse of a symmetric matrix. `DMat3::inverse` rounds otherwise in glam 0.32 than in 0.33,
/// which bevy takes, and a run is to be the same with both.
fn inverted(m: DMat3) -> DMat3 {
    let across = [
        m.y_axis.cross(m.z_axis),
        m.z_axis.cross(m.x_axis),
        m.x_axis.cross(m.y_axis),
    ];
    let per = 1.0 / m.x_axis.dot(across[0]);
    DMat3::from_cols(across[0] * per, across[1] * per, across[2] * per)
}

/// What an angular impulse in the world is divided by, as it is turned now.
fn inverse_inertia(body: &Body) -> DMat3 {
    let turn = DMat3::from_quat(body.turn);
    turn * DMat3::from_diagonal(1.0 / body.inertia) * turn.transpose()
}

/// How far `turned` turns about `axis`, from -π to π, of a swing of the axis and then that.
fn twist(turned: DQuat, axis: DVec3) -> f64 {
    let along = DVec3::new(turned.x, turned.y, turned.z).dot(axis);
    wrap(2.0 * libm::atan2(along, turned.w))
}

/// The angle between two directions, exact near 0 too.
fn between(a: DVec3, b: DVec3) -> f64 {
    libm::atan2(a.cross(b).length(), a.dot(b))
}

/// An angle of no more than two turns, from -π to π.
fn wrap(angle: f64) -> f64 {
    let pi = std::f64::consts::PI;
    if angle > pi {
        angle - 2.0 * pi
    } else if angle < -pi {
        angle + 2.0 * pi
    } else {
        angle
    }
}

fn unit(axis: DVec3) -> DVec3 {
    debug_assert!(
        axis.is_finite() && axis.length_squared() > 0.0,
        "a joint's axis has a direction: {axis}"
    );
    axis.normalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dynamics::turn_by;

    const DT: f64 = 1.0 / 240.0;
    const SECOND: usize = 240;
    const GRAVITY: f64 = 9.81;

    /// An upper arm and a forearm, straight out to the side of a shoulder at the origin.
    struct Arm {
        bodies: [Body; 3],
        joints: [Joint; 2],
    }

    impl Arm {
        fn new(limits: bool) -> Self {
            let shoulder = [DVec3::ZERO, DVec3::Y * 0.15];
            let elbow = [DVec3::Y * -0.15, DVec3::Y * 0.14];
            let joints = if limits {
                [
                    Joint::ball_within(shoulder[0], shoulder[1], DVec3::NEG_Y, 1.5, 0.6),
                    Joint::hinge_within(elbow[0], elbow[1], DVec3::X, -2.4, 0.0),
                ]
            } else {
                [
                    Joint::ball(shoulder[0], shoulder[1]),
                    Joint::hinge(elbow[0], elbow[1], DVec3::X),
                ]
            };
            let turn = turn_by(DVec3::Z * 1.3);
            let mut upper = Body::capsule(2.0, 0.10, 0.045);
            let mut fore = Body::capsule(1.5, 0.10, 0.04);
            upper.turn = turn;
            upper.pos = -(turn * shoulder[1]);
            fore.turn = turn;
            fore.pos = upper.point(elbow[0]) - turn * elbow[1];
            // Thrown about the shoulder, twisting.
            for body in [&mut upper, &mut fore] {
                body.spin = turn * DVec3::new(1.0, 2.0, 0.0);
                body.vel = body.spin.cross(body.pos);
            }
            let still = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
            Self {
                bodies: [still, upper, fore],
                joints,
            }
        }

        /// A step, and its energy halfway through it, where its places and its speeds are of one
        /// time.
        fn step(&mut self, gravity: f64) -> f64 {
            let [still, upper, fore] = &mut self.bodies;
            upper.vel.y -= gravity * DT;
            fore.vel.y -= gravity * DT;
            let mut shoulder = self.joints[0].hold(still, upper, DT);
            let mut elbow = self.joints[1].hold(upper, fore, DT);
            for round in 0..16 {
                if round == 8 {
                    shoulder.look_ahead(still, upper);
                    elbow.look_ahead(upper, fore);
                }
                shoulder.solve(still, upper);
                elbow.solve(upper, fore);
            }
            let mut energy = 0.0;
            for body in &mut self.bodies {
                if body.mass.is_finite() {
                    let height = body.pos.y + 0.5 * DT * body.vel.y;
                    energy += body.energy() + body.mass * gravity * height;
                }
                body.advance(DT);
            }
            energy
        }

        fn gap(&self) -> f64 {
            let gap = |joint: usize| {
                let [a, b] =
                    self.joints[joint].places(&self.bodies[joint], &self.bodies[joint + 1]);
                (b - a).length()
            };
            gap(0).max(gap(1))
        }
    }

    #[test]
    fn an_arm_that_swings_for_a_minute_stays_together_and_keeps_its_energy() {
        let mut arm = Arm::new(false);
        let start = arm.step(GRAVITY);
        // What it has to swing by, from there to hanging down.
        let hanging = -GRAVITY * (2.0 * 0.15 + 1.5 * 0.44);
        let (mut most, mut least) = (start, start);
        for _ in 0..60 * SECOND {
            let energy = arm.step(GRAVITY);
            (most, least) = (most.max(energy), least.min(energy));
            assert!(arm.gap() < 1e-4, "{} m apart", arm.gap());
            let out = arm.joints[1].swing(&arm.bodies[1], &arm.bodies[2]);
            assert!(out < 0.2_f64.to_radians(), "the elbow is {out} out of line");
        }
        let swing = start - hanging;
        assert!(most - start < 0.03 * swing, "{start} rose to {most}");
        assert!(start - least < 0.03 * swing, "{start} fell to {least}");
    }

    #[test]
    fn limits_hold_and_give_no_energy() {
        let mut arm = Arm::new(true);
        let mut before = arm.step(GRAVITY);
        let start = before;
        let slack = 0.5_f64.to_radians();
        let mut reached = [false; 2];
        for _ in 0..60 * SECOND {
            let energy = arm.step(GRAVITY);
            assert!(energy < start + 0.01, "{start} rose to {energy}");
            before = energy.min(before);
            assert!(arm.gap() < 1e-3, "{} m apart", arm.gap());
            let [still, upper, fore] = &arm.bodies;
            let [shoulder, elbow] = &arm.joints;
            assert!(shoulder.swing(still, upper) < 1.5 + slack);
            assert!(shoulder.angle(still, upper).abs() < 0.6 + slack);
            let bent = elbow.angle(upper, fore);
            assert!(bent > -2.4 - slack && bent < slack, "bent by {bent}");
            reached[0] |= bent > -slack;
            reached[1] |= shoulder.angle(still, upper).abs() > 0.6 - slack;
        }
        // It did run into them.
        assert_eq!(reached, [true; 2]);
        assert!(before < start - 1.0);
    }

    #[test]
    fn two_joined_bodies_in_the_air_keep_their_momentum() {
        let mut bodies = [
            Body::capsule(2.0, 0.1, 0.045),
            Body::capsule(1.5, 0.1, 0.04),
        ];
        bodies[1].pos = DVec3::Y * -0.29;
        bodies[0].spin = DVec3::new(6.0, 3.0, 1.0);
        let joint = Joint::hinge_within(DVec3::Y * -0.15, DVec3::Y * 0.14, DVec3::X, -2.0, 0.5);
        let momentum = |bodies: &[Body; 2]| {
            bodies.iter().fold([DVec3::ZERO; 2], |[p, l], body| {
                let straight = body.vel * body.mass;
                [
                    p + straight,
                    l + body.pos.cross(straight) + body.angular_momentum(),
                ]
            })
        };
        let start = momentum(&bodies);
        for _ in 0..10 * SECOND {
            let [a, b] = &mut bodies;
            let mut hold = joint.hold(a, b, DT);
            for _ in 0..8 {
                hold.solve(a, b);
            }
            hold.look_ahead(a, b);
            for _ in 0..8 {
                hold.solve(a, b);
            }
            a.advance(DT);
            b.advance(DT);
        }
        let end = momentum(&bodies);
        assert!((end[0] - start[0]).length() < 1e-10);
        // The two push each other at places a gap apart, so a trace of the turning goes.
        let turned = (end[1] - start[1]).length() / start[1].length();
        assert!(turned < 1e-3, "it changed by {turned}");
    }

    #[test]
    fn a_joint_set_down_apart_comes_together_slowly() {
        let mut still = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
        let mut ball = Body::ball(1.0, 0.1);
        ball.pos = DVec3::X;
        let joint = Joint::ball(DVec3::ZERO, DVec3::ZERO);
        for _ in 0..SECOND {
            let mut hold = joint.hold(&still, &ball, DT);
            hold.solve(&mut still, &mut ball);
            assert!(ball.vel.length() < MENDS + 1e-9);
            ball.advance(DT);
        }
        assert!(ball.pos.length() < 1e-9);
        assert_eq!(still, Body::unmoved(DVec3::ZERO, DQuat::IDENTITY));
    }

    #[test]
    fn a_joint_reads_its_angles_from_its_rest() {
        let a = Body::ball(1.0, 0.1);
        let mut b = a;
        let rest = turn_by(DVec3::Z * 1.0);
        let hinge = Joint::hinge(DVec3::ZERO, DVec3::ZERO, DVec3::X).with_rest(rest);
        b.turn = rest;
        assert!(hinge.angle(&a, &b).abs() < 1e-12);
        b.turn = turn_by(DVec3::X * 0.7) * rest;
        assert!((hinge.angle(&a, &b) - 0.7).abs() < 1e-12);
        assert!(hinge.swing(&a, &b) < 1e-12);
        let ball = Joint::ball_within(DVec3::ZERO, DVec3::ZERO, DVec3::Y, 1.0, 1.0);
        b.turn = turn_by(DVec3::Z * 0.4) * turn_by(DVec3::Y * -0.3);
        assert!((ball.swing(&a, &b) - 0.4).abs() < 1e-12);
        assert!((ball.angle(&a, &b) + 0.3).abs() < 1e-12);
    }

    /// As `a_run_is_the_same_on_every_machine` of the module, for joints.
    #[test]
    fn a_swing_is_the_same_on_every_machine() {
        let mut arm = Arm::new(true);
        let mut bits: u64 = 0;
        for _ in 0..10 * SECOND {
            arm.step(GRAVITY);
            for body in &arm.bodies[1..] {
                for x in [body.pos, body.vel, body.spin]
                    .iter()
                    .flat_map(DVec3::to_array)
                {
                    bits = (bits ^ x.to_bits()).wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
        assert_eq!(bits, 0x985b_a058_2d0f_e3b4, "{bits:#x}");
    }
}
