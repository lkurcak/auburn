//! What holds two bodies together, and how far it lets them turn.

use super::Body;
use crate::{DMat3, DQuat, DVec3};

/// How fast a joint that has come apart, or gone past a limit, is brought back, at most, in m/s and
/// in rad/s. What a step adds is far below it, so it only holds back a joint that a game set down
/// apart: without it, one a meter apart would come together at 240 m/s.
const MENDS: f64 = 2.0;

/// How much of what a joint is past a limit by each step takes back. All of it at once would leave
/// the body with the speed it came back at.
const EASES: f64 = 0.1;

/// How far past a limit, in radians, a joint is brought back at no more than its own pace, whatever
/// else moves it, so that it comes back slowly and doesn't fly on. A swing into a limit goes past it
/// by far less.
const FORCED: f64 = 0.01;

/// The most that a limit may let a joint turn by, in radians, either way: well short of half a turn,
/// where one way round is the other.
const FURTHEST: f64 = 3.0;

/// The most that a step is taken to bend how a joint turns, in radians, beside turning it straight on.
/// Between rounds a thin limb can be told to spin far faster than it will, and what is seen ahead by
/// that is no bend: taken as one, it was answered by more spin, and the limb flew apart.
const BENDS: f64 = 0.05;

/// How much of what a joint is apart, or a motor from where it is told, a step takes back at most, where
/// the step starts from what the last one pushed. That holds what took back the last step's part, and a
/// few rounds don't take all of it away again: by all of it each step, a chain of rods held out to the
/// side gained speed out of nothing.
const TAKES: f64 = 0.1;

/// After how many rounds a [`Hold`] looks anew at where the step takes the bodies.
const LOOKS: usize = 4;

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
    /// How hard it is to turn, in N m for each rad/s.
    drag: f64,
}

/// The ways a joint lets its bodies turn. The axes are of unit length, in the first body's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turns {
    Any,
    Within { axis: DVec3, swing: f64, twist: f64 },
    About { axis: DVec3, range: Option<[f64; 2]> },
}

impl Turns {
    /// The axis their angles are read by: one of no length where they turn any way, by which every
    /// angle is 0.
    fn axis(&self) -> DVec3 {
        match *self {
            Self::Any => DVec3::ZERO,
            Self::Within { axis, .. } | Self::About { axis, .. } => axis,
        }
    }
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
            drag: 0.0,
        }
    }

    /// A ball joint with limits, by an axis of the first body's at rest, as the way down an arm.
    ///
    /// - `swing`: how far that axis of the second body may lean away from the first one's, any
    ///   way: a cone.
    /// - `twist`: how far the second may turn about it, either way.
    ///
    /// Both are in radians, from 0 to 3. By 0 and 0, the two bodies are held as one.
    pub fn ball_within(on_a: DVec3, on_b: DVec3, axis: DVec3, swing: f64, twist: f64) -> Self {
        let limits = 0.0..=FURTHEST;
        debug_assert!(
            limits.contains(&swing) && limits.contains(&twist),
            "a ball joint's limits are from 0 to 3 radians: {swing}, {twist}"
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
    /// [`angle`](Self::angle) of the second body, from -π to π, and by no more than 6 in all.
    pub fn hinge_within(on_a: DVec3, on_b: DVec3, axis: DVec3, least: f64, most: f64) -> Self {
        let pi = std::f64::consts::PI;
        debug_assert!(
            -pi <= least && least <= most && most <= pi && most - least <= 2.0 * FURTHEST,
            "a hinge turns from its least angle to its most, between -π and π, by 6 at most: {least}, {most}"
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
        debug_assert!(rest.is_normalized(), "a turn is of unit length: {rest}");
        Self { rest, ..self }
    }

    /// The same, which resists turning by `drag` N m for each rad/s that the one body turns past the
    /// other, as flesh or oil does. It can't overshoot, however much it is.
    pub fn with_drag(self, drag: f64) -> Self {
        debug_assert!(drag >= 0.0 && drag.is_finite(), "a joint's drag is 0 or more: {drag}");
        Self { drag, ..self }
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
        twist(self.turned(a, b), self.turns.axis())
    }

    /// How far the axis of the second body leans away from the first one's, in radians: what a
    /// ball joint's `swing` limits. For a hinge, how far its two halves are out of line, about 0,
    /// and for a ball joint without limits, 0.
    pub fn swing(&self, a: &Body, b: &Body) -> f64 {
        let axis = self.turns.axis();
        between(axis, self.turned(a, b) * axis)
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
            start: [*a, *b],
            rounds: 0,
            takes: 1.0,
            pushed: DVec3::ZERO,
            arms,
            inverse,
            apart: places[1] - places[0],
            due: DVec3::ZERO,
            give: inverted(give_at(a, b, arms, inverse)),
            rows: [Row::default(); 4],
            count: 0,
            drag: None,
            motor: None,
        };
        hold.drag = hold.eased(1.0 / (self.drag * dt), None);
        match self.turns {
            Turns::Any => {}
            Turns::Within { swing, twist, .. } => {
                let axes = self.axes(a, b);
                hold.row(Reads::Swing(DVec3::ZERO), DVec3::ZERO, Some(swing));
                // What twists it turns it about the way between the two axes.
                let about = (axes[0] + axes[1]) / (1.0 + axes[0].dot(axes[1])).max(1e-3);
                hold.row(Reads::Twist(1.0, 0.0), about, Some(twist));
                hold.row(Reads::Twist(-1.0, 0.0), -about, Some(twist));
            }
            Turns::About { axis, range } => {
                let along = a.turn * axis;
                let first = along.any_orthonormal_vector();
                for across in [first, along.cross(first)] {
                    hold.row(Reads::Out(across), across, None);
                }
                if let Some([least, most]) = range {
                    let middle = 0.5 * (least + most);
                    hold.row(Reads::Twist(1.0, middle), along, Some(most));
                    hold.row(Reads::Twist(-1.0, middle), -along, Some(-least));
                }
            }
        }
        hold.look_ahead(a, b);
        hold
    }

    /// Its axis by each of the bodies, in the world.
    fn axes(&self, a: &Body, b: &Body) -> [DVec3; 2] {
        let axis = self.turns.axis();
        [a.turn * axis, b.turn * (self.rest.inverse() * axis)]
    }

    fn reads(&self, reads: Reads, a: &Body, b: &Body) -> f64 {
        match reads {
            Reads::Swing(way) => {
                let (leaning, by) = self.leans(a, b);
                by * way.dot(leaning)
            }
            // From the middle of what it may be, so that just past either limit it is just past.
            Reads::Twist(way, middle) => way * (middle + wrap(self.angle(a, b) - middle)),
            Reads::Out(across) => {
                let axes = self.axes(a, b);
                across.dot(axes[0].cross(axes[1]))
            }
        }
    }

    /// The way that the second body's axis leans from the first one's, as what it turned about to
    /// get there, and how far.
    fn leans(&self, a: &Body, b: &Body) -> (DVec3, f64) {
        let axes = self.axes(a, b);
        let across = axes[0].cross(axes[1]);
        let length = across.length();
        // In line, it leans no way, and any across will do.
        let way = if length > 1e-12 {
            across / length
        } else {
            axes[0].any_orthonormal_vector()
        };
        (way, libm::atan2(length, axes[0].dot(axes[1])))
    }
}

/// What turns a joint to where it is told, as a muscle or a servo: a spring and a damper that give no
/// more torque than they have.
///
/// It turns the second body past the first by `stiffness` times how far that is from the way it is
/// told, less `damping` times how fast it turns, and never by more than `most`. Like a joint's drag, it
/// is solved for where the step ends, so none is too stiff for a joint alone. In a chain, the stiffer
/// they are, the more rounds they take: rods held out by three of 1e6 N m/rad lie still by 16.
///
/// It has no speed to be told: one that is to keep up with what moves is told where that will be.
///
/// See [`Hold::towards`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motor {
    /// In N m for each radian.
    pub stiffness: f64,
    /// In N m for each rad/s. About `2.0 * (stiffness * inertia).sqrt()` stops it where it is told
    /// without swinging past, by the inertia of all that it turns, about the joint. It is never less
    /// than `9.0 * stiffness * dt`, for steps of `dt` seconds, by which it goes a tenth of the way each
    /// step: sooner than that, a chain of them would shake.
    pub damping: f64,
    /// The most torque it has, in N m, or infinity.
    pub most: f64,
}

/// A [`Joint`] through one step. The next makes its own.
///
/// [`solve`](Self::solve) gives the bodies the speeds by which they are together where the step
/// ends, and not only where it starts, as they turn on the way. So nothing has to move them back
/// together after, and what swings gains next to no energy. How much it loses is by the rounds and
/// by how wildly it swings: in a minute at 240 steps a second, thrown arms of two parts lost up to
/// 28% of what they had to swing by at 8 rounds, 6% at 16 and nothing at 24, and gained 2% at most.
/// A long chain of thin links that whips round, by a third of a radian a step, can still gain more,
/// by shorter steps less.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    joint: Joint,
    dt: f64,
    /// The bodies as the step starts.
    start: [Body; 2],
    rounds: usize,
    /// How much of what it is apart it takes back.
    takes: f64,
    pushed: DVec3,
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
    drag: Option<Eased>,
    motor: Option<Eased>,
}

/// What a [`Hold`] has pushed in its step, for the next step's to [start from](Hold::start).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kept {
    pushed: DVec3,
    twisted: [f64; 4],
    dragged: DVec3,
    driven: DVec3,
}

/// What turns the second body past the first at a speed, and gives way by how much it has to push.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Eased {
    /// How fast it lets them turn otherwise, for each unit of what it has pushed.
    soft: f64,
    give: DMat3,
    /// The speed that it turns them at if nothing resists.
    to: DVec3,
    pushed: DVec3,
    /// The most that it pushes in a step.
    most: f64,
}

/// One way to turn that is held, or that has a limit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Row {
    reads: Reads,
    /// What the second body turns about, past the first, for what is read to grow.
    along: DVec3,
    /// The most that may be read. None where it is held to 0.
    most: Option<f64>,
    /// How fast it has to turn back to be where it may as the step ends.
    due: f64,
    give: f64,
    /// Whether it only holds back, as a limit, and doesn't pull.
    one_way: bool,
    twisted: f64,
}

/// What a [`Row`] holds, in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reads {
    /// How far the axis leans the way that turning about a direction leans it.
    Swing(DVec3),
    /// The angle about the axis, by 1, or that backwards, by -1, and the middle of what it may be.
    Twist(f64, f64),
    /// How far a hinge's two halves are out of line, about a direction.
    Out(DVec3),
}

impl Default for Reads {
    fn default() -> Self {
        Self::Swing(DVec3::ZERO)
    }
}

impl Hold {
    /// The impulse that has held the second body at the joint so far in this step, in N s, and the
    /// first one by as much the other way. Over the step's length, it is the force that the joint
    /// bears, as to break it by.
    pub fn pushed(&self) -> DVec3 {
        self.pushed
    }

    /// The angular impulse that the motor has turned the second body by so far in this step, in
    /// N m s, and the first one by as much the other way. Over the step's length, it is its torque.
    pub fn driven(&self) -> DVec3 {
        self.motor.map_or(DVec3::ZERO, |motor| motor.pushed)
    }

    /// The same, with a motor that turns the second body to `turned`: how it is to be turned from rest,
    /// in the first one's frame, as [`Joint::turned`] reads it. A hinge's is
    /// [`turn_by`](super::turn_by) its axis times an angle.
    ///
    /// It goes the shortest way there, and knows nothing of the joint's limits, which stop it as they
    /// stop anything else. For the way round, or a slower one, tell it a little further each step.
    pub fn towards(mut self, turned: DQuat, motor: Motor) -> Self {
        let Motor {
            stiffness,
            damping,
            most,
        } = motor;
        debug_assert!(
            stiffness >= 0.0 && stiffness.is_finite() && damping >= 0.0 && damping.is_finite(),
            "a motor's stiffness and damping are 0 or more: {stiffness}, {damping}"
        );
        debug_assert!(most >= 0.0, "a motor's most torque is 0 or more: {most}");
        debug_assert!(turned.is_normalized(), "a turn is of unit length: {turned}");
        let [a, b] = &self.start;
        let left = rotation(a.turn * turned * self.joint.rest * b.turn.inverse());
        // The torque `stiffness * (left - spin * dt) - damping * spin`, by the spin the step ends with.
        // By too little damping it would be there in a step or two, which `TAKES` says why not.
        let least = stiffness * self.dt * (1.0 / TAKES - 1.0);
        let slows = stiffness * self.dt + damping.max(least);
        let along = match self.joint.turns {
            Turns::About { axis, .. } => Some(a.turn * axis),
            Turns::Any | Turns::Within { .. } => None,
        };
        self.motor = self
            .eased(1.0 / (slows * self.dt), along)
            .map(|eased| Eased {
                to: left * (stiffness / slows),
                most: most * self.dt,
                ..eased
            });
        self
    }

    /// What eases the two towards no turning past each other, every way or about one direction alone.
    /// None where it is too soft to hold anything back, or neither can turn.
    fn eased(&self, soft: f64, along: Option<DVec3>) -> Option<Eased> {
        // Softer than this, its square is more than an `f64` can be.
        if soft >= 1e90 || self.start.iter().all(|body| body.mass == f64::INFINITY) {
            return None;
        }
        let turns = self.inverse[0] + self.inverse[1];
        let give = match along {
            Some(along) => {
                let give = along / (along.dot(turns * along) + soft);
                DMat3::from_cols(give * along.x, give * along.y, give * along.z)
            }
            None => inverted(turns + DMat3::from_diagonal(DVec3::splat(soft))),
        };
        Some(Eased {
            soft,
            give,
            to: DVec3::ZERO,
            pushed: DVec3::ZERO,
            most: f64::INFINITY,
        })
    }

    /// What it has pushed so far in this step, for the next step's to [start from](Self::start).
    pub fn kept(&self) -> Kept {
        let pushed = |eased: Option<Eased>| eased.map_or(DVec3::ZERO, |eased| eased.pushed);
        Kept {
            pushed: self.pushed,
            twisted: self.rows.map(|row| row.twisted),
            dragged: pushed(self.drag),
            driven: pushed(self.motor),
        }
    }

    /// Pushes at once by what the same joint pushed in the step before, for the rounds to correct:
    /// before the first of them, and after every joint and contact of the step is made.
    ///
    /// What stands or holds still is pushed the same each step, so that a few rounds go on from there to
    /// what holds it, where from nothing they would leave a leg that bears a body short of it, and its
    /// foot creeping. For it, start the [contacts](super::Contact::start) too, and solve each round from
    /// what bears the weight on up: the contacts with the ground, the ankles, the knees. The other way
    /// round, it shakes.
    ///
    /// Not what a limit pushed: that starts from nothing, so a limb that leans on one still creeps a
    /// little. And a started joint that is apart comes together over some steps, not in one.
    ///
    /// A step as long as the last one is taken for granted. A default [`Kept`] pushes nothing.
    pub fn start(&mut self, kept: &Kept, a: &mut Body, b: &mut Body) {
        if a.mass == f64::INFINITY && b.mass == f64::INFINITY {
            return;
        }
        debug_assert!(
            self.rounds == 0 && self.takes == 1.0,
            "a joint is started once, before its first round"
        );
        self.takes = TAKES;
        self.look_ahead(a, b);
        let driven = match self.joint.turns {
            // About where the hinge's axis is now, as nothing would take back what is across it.
            Turns::About { axis, .. } => {
                let along = self.start[0].turn * axis;
                along * along.dot(kept.driven)
            }
            Turns::Any | Turns::Within { .. } => kept.driven,
        };
        let mut twist = DVec3::ZERO;
        for (eased, pushed) in [
            (&mut self.drag, kept.dragged),
            (&mut self.motor, driven),
        ] {
            if let Some(eased) = eased {
                eased.pushed = pushed.clamp_length_max(eased.most);
                twist += eased.pushed;
            }
        }
        for (row, twisted) in self.rows[..self.count].iter_mut().zip(kept.twisted) {
            // Not what a limit pushed: a limb that only came up against it, or lies on it, would be
            // pushed off and come back, and never lie still.
            if row.most.is_none() {
                row.twisted = twisted;
                twist += row.along * twisted;
            }
        }
        self.pushed = kept.pushed;
        self.push(a, b, kept.pushed);
        a.spin -= self.inverse[0] * twist;
        b.spin += self.inverse[1] * twist;
    }

    fn push(&self, a: &mut Body, b: &mut Body, push: DVec3) {
        a.vel -= push / a.mass;
        a.spin -= self.inverse[0] * self.arms[0].cross(push);
        b.vel += push / b.mass;
        b.spin += self.inverse[1] * self.arms[1].cross(push);
    }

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

    /// Looks at where the step will take the bodies, as they move now. The rounds change how they
    /// turn, and so how their paths bend, so it is looked at again as they go: once alone, before
    /// them, a chain that swings gains energy out of nothing.
    fn look_ahead(&mut self, a: &Body, b: &Body) {
        let dt = self.dt;
        let ahead = [a, b].map(|body| {
            let mut ahead = *body;
            ahead.advance(dt);
            ahead
        });
        let [end_a, end_b] = self.joint.places(&ahead[0], &ahead[1]);
        // By how much more than in a straight line they come apart, and any that they are.
        let bends = end_b - end_a - self.apart - self.moving(a, b) * dt;
        self.due = (bends + self.apart.clamp_length_max(MENDS * dt) * self.takes) / dt;
        for row in &mut self.rows[..self.count] {
            if let Reads::Swing(_) = row.reads {
                // The way it leans as the step ends, which is the one to stop: in line, it leans
                // none yet, and through the middle, another.
                let (way, _) = self.joint.leans(&ahead[0], &ahead[1]);
                // What it was held back by so far, as far as that is about the new way too.
                row.twisted = (row.twisted * row.along.dot(way)).min(0.0);
                row.reads = Reads::Swing(way);
                row.along = way;
                row.give = way.dot((self.inverse[0] + self.inverse[1]) * way);
            }
            let now = self.joint.reads(row.reads, &self.start[0], &self.start[1]);
            let end = self.joint.reads(row.reads, &ahead[0], &ahead[1]);
            let bends = wrap(end - now) - row.along.dot(b.spin - a.spin) * dt;
            let bends = bends.clamp(-BENDS, BENDS);
            let past = match row.most {
                Some(most) if now > most => ((now - most) * EASES).min(MENDS * dt),
                Some(most) => now - most,
                None => now.clamp(-MENDS * dt, MENDS * dt) * self.takes,
            };
            row.one_way = row.most.is_some_and(|most| now < most + FORCED);
            row.due = (bends + past) / dt;
        }
    }

    /// One round: holds the bodies together, and to the ways they may turn. As each joint and
    /// [`Contact`](super::Contact) of a body changes what the others have to do, a game solves
    /// them all, a few rounds: 8 hold a limb together, and more keep more of its swing.
    pub fn solve(&mut self, a: &mut Body, b: &mut Body) {
        if a.mass == f64::INFINITY && b.mass == f64::INFINITY {
            return;
        }
        if self.rounds > 0 && self.rounds.is_multiple_of(LOOKS) {
            self.look_ahead(a, b);
        }
        self.rounds += 1;
        for eased in [&mut self.drag, &mut self.motor].into_iter().flatten() {
            let more = eased.more(b.spin - a.spin);
            a.spin -= self.inverse[0] * more;
            b.spin += self.inverse[1] * more;
        }
        for row in &mut self.rows[..self.count] {
            let turning = row.along.dot(b.spin - a.spin) + row.due;
            let mut twisted = row.twisted - turning / row.give;
            if row.one_way {
                twisted = twisted.min(0.0);
            }
            let more = row.along * (twisted - row.twisted);
            row.twisted = twisted;
            a.spin -= self.inverse[0] * more;
            b.spin += self.inverse[1] * more;
        }
        let push = self.give * -(self.moving(a, b) + self.due);
        self.pushed += push;
        self.push(a, b, push);
    }

    /// How fast the second body's place leaves the first one's.
    fn moving(&self, a: &Body, b: &Body) -> DVec3 {
        b.vel + b.spin.cross(self.arms[1]) - a.vel - a.spin.cross(self.arms[0])
    }
}

impl Eased {
    /// What it pushes now, by how the second body turns past the first.
    fn more(&mut self, turning: DVec3) -> DVec3 {
        let more = self.give * -(turning - self.to + self.pushed * self.soft);
        let pushed = self.pushed + more;
        if pushed.length_squared() <= self.most * self.most {
            self.pushed = pushed;
            return more;
        }
        let pushed = pushed.normalize() * self.most;
        let more = pushed - self.pushed;
        self.pushed = pushed;
        more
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

/// The rotation vector of a turn, the shortest way: what [`turn_by`](super::turn_by) takes.
fn rotation(turn: DQuat) -> DVec3 {
    let turn = if turn.w < 0.0 { -turn } else { turn };
    let half = DVec3::new(turn.x, turn.y, turn.z);
    let sine = half.length();
    // Below this the angle is its sine, to the last bit.
    if sine < 1e-8 {
        return half * 2.0;
    }
    half * (2.0 * libm::atan2(sine, turn.w) / sine)
}

/// How far `turned` turns about `axis`, from -π to π, of a swing of the axis and then that.
fn twist(turned: DQuat, axis: DVec3) -> f64 {
    let along = DVec3::new(turned.x, turned.y, turned.z).dot(axis);
    wrap(2.0 * libm::atan2(along, turned.w))
}

/// The angle between two directions of any length, exact near 0 too.
pub(crate) fn between(a: DVec3, b: DVec3) -> f64 {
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
    use crate::dynamics::{Contact, turn_by, unsink};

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
        fn step(&mut self, gravity: f64, rounds: usize) -> f64 {
            let [still, upper, fore] = &mut self.bodies;
            upper.vel.y -= gravity * DT;
            fore.vel.y -= gravity * DT;
            let mut shoulder = self.joints[0].hold(still, upper, DT);
            let mut elbow = self.joints[1].hold(upper, fore, DT);
            for _ in 0..rounds {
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
        // How far the joints come apart, and the elbow out of line in degrees: twice the rounds,
        // far less.
        for (rounds, apart, bent) in [(8, 5e-4, 0.5_f64), (16, 1e-4, 0.2)] {
            let mut arm = Arm::new(false);
            let start = arm.step(GRAVITY, rounds);
            // What it has to swing by, from there to hanging down.
            let hanging = -GRAVITY * (2.0 * 0.15 + 1.5 * 0.44);
            let (mut most, mut least) = (start, start);
            for _ in 0..60 * SECOND {
                let energy = arm.step(GRAVITY, rounds);
                (most, least) = (most.max(energy), least.min(energy));
                assert!(arm.gap() < apart, "{} m apart", arm.gap());
                let out = arm.joints[1].swing(&arm.bodies[1], &arm.bodies[2]);
                assert!(out < bent.to_radians(), "the elbow is {out} out of line");
            }
            let swing = start - hanging;
            assert!(most - start < 0.03 * swing, "{start} rose to {most}");
            assert!(start - least < 0.03 * swing, "{start} fell to {least}");
        }
    }

    #[test]
    fn limits_hold_and_give_no_energy() {
        let mut arm = Arm::new(true);
        let mut before = arm.step(GRAVITY, 8);
        let start = before;
        let slack = 0.5_f64.to_radians();
        let mut reached = [false; 2];
        for _ in 0..60 * SECOND {
            let energy = arm.step(GRAVITY, 8);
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
    fn a_thin_limb_spun_hard_against_its_limits_stays_in_one_piece() {
        // Without `BENDS`, some of these throws flew apart.
        let mut bits: u64 = 88_172_645_463_325_252;
        let mut spread = || {
            bits ^= bits << 13;
            bits ^= bits >> 7;
            bits ^= bits << 17;
            (bits >> 11) as f64 / (1_u64 << 52) as f64 - 1.0
        };
        for throw in 0..100 {
            let mut arm = Arm::new(true);
            for body in &mut arm.bodies[1..] {
                let along = body.turn * DVec3::Y;
                body.spin += along * (400.0 * spread());
                body.spin += DVec3::new(spread(), spread(), spread()) * 8.0;
            }
            let mut before = f64::INFINITY;
            for step in 0..2 * SECOND {
                let energy = arm.step(GRAVITY, 8);
                // The first steps take the spins that the joints can't have.
                if step > 2 {
                    assert!(energy < before + 0.1, "throw {throw}: {before} J, {energy}");
                    assert!(arm.gap() < 5e-3, "throw {throw}: {} m apart", arm.gap());
                }
                before = energy;
            }
        }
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
        // One with no limits has no axis to read them by, whichever way round it is turned.
        let free = Joint::ball(DVec3::ZERO, DVec3::ZERO);
        for turn in [b.turn, -b.turn] {
            b.turn = turn;
            assert_eq!([free.swing(&a, &b), free.angle(&a, &b)], [0.0; 2]);
        }
    }

    /// Steps two bodies held by one joint, the first of them unmoved.
    fn step(joint: &Joint, still: &mut Body, body: &mut Body, gravity: f64) -> DVec3 {
        body.vel.y -= gravity * DT;
        let mut hold = joint.hold(still, body, DT);
        for _ in 0..8 {
            hold.solve(still, body);
        }
        body.advance(DT);
        hold.pushed()
    }

    #[test]
    fn a_chain_that_swings_gains_little_however_many_rounds() {
        // Three links, let go straight out to the side. By one look ahead, before the rounds, they
        // gained up to 0.9 of what they have to swing by.
        for rounds in [8, 16, 32] {
            let turn = turn_by(DVec3::Z * 1.57);
            let reach = 0.145;
            let link = |i: u32| {
                let mut body = Body::capsule(2.0, 0.1, 0.045);
                body.turn = turn;
                body.pos = turn * (DVec3::Y * -reach * f64::from(2 * i + 1));
                body
            };
            let still = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
            let mut bodies = [still, link(0), link(1), link(2)];
            let next = Joint::ball(DVec3::Y * -reach, DVec3::Y * reach);
            let joints = [Joint::ball(DVec3::ZERO, DVec3::Y * reach), next, next];
            let swing = 2.0 * GRAVITY * reach * (1.0 + 3.0 + 5.0);
            for _ in 0..20 * SECOND {
                for body in &mut bodies[1..] {
                    body.vel.y -= GRAVITY * DT;
                }
                let mut holds =
                    [0, 1, 2].map(|i| joints[i].hold(&bodies[i], &bodies[i + 1], DT));
                for _ in 0..rounds {
                    for (i, hold) in holds.iter_mut().enumerate() {
                        let (a, b) = bodies.split_at_mut(i + 1);
                        hold.solve(&mut a[i], &mut b[0]);
                    }
                }
                let mut energy = 0.0;
                for body in &mut bodies[1..] {
                    let height = body.pos.y + 0.5 * DT * body.vel.y;
                    energy += body.energy() + body.mass * GRAVITY * height;
                    body.advance(DT);
                }
                assert!(energy < 0.1 * swing, "{rounds} rounds: rose to {energy}");
            }
        }
    }

    #[test]
    fn two_bodies_with_no_way_to_turn_are_held_as_one() {
        // A rod held out to the side by its end, as a flagpole.
        let mut still = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
        let mut rod = Body::capsule(2.0, 0.4, 0.1);
        rod.pos = DVec3::X * 0.5;
        rod.turn = turn_by(DVec3::Z * std::f64::consts::FRAC_PI_2);
        let joint = Joint::ball_within(DVec3::ZERO, DVec3::Y * 0.5, DVec3::X, 0.0, 0.0)
            .with_rest(rod.turn);
        rod.spin = DVec3::new(3.0, 2.0, 1.0);
        rod.vel = rod.spin.cross(rod.pos);
        for _ in 0..10 * SECOND {
            step(&joint, &mut still, &mut rod, GRAVITY);
            let turned = joint.turned(&still, &rod);
            assert!(turned.w.abs() > libm::cos(0.02), "it turned to {turned}");
        }
        assert!(rod.spin.length() < 0.05, "it spins at {}", rod.spin);
    }

    #[test]
    fn a_small_cone_holds_and_gives_no_energy() {
        for swing in [0.0, 0.001, 0.05] {
            let mut still = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
            let mut rod = Body::capsule(2.0, 0.4, 0.1);
            rod.pos = DVec3::Y * -0.5;
            rod.spin = DVec3::new(2.0, 5.0, 1.0);
            rod.vel = rod.spin.cross(rod.pos);
            let joint = Joint::ball_within(DVec3::ZERO, DVec3::Y * 0.5, DVec3::NEG_Y, swing, 3.0);
            let start = rod.energy();
            for _ in 0..10 * SECOND {
                step(&joint, &mut still, &mut rod, 0.0);
                assert!(rod.energy() < start * 1.001, "{swing}: {}", rod.energy());
                let leans = joint.swing(&still, &rod);
                assert!(leans < swing + 0.02, "{swing}: it leans by {leans}");
            }
        }
    }

    /// A door 0.8 m wide on a hinge along y.
    fn door(angle: f64) -> [Body; 2] {
        let mut door = Body::block(20.0, DVec3::new(0.4, 1.0, 0.02));
        door.turn = turn_by(DVec3::Y * angle);
        door.pos = door.turn * (DVec3::X * 0.4);
        [Body::unmoved(DVec3::ZERO, DQuat::IDENTITY), door]
    }

    #[test]
    fn a_door_that_opens_nearly_all_the_way_round_stops_there() {
        let pi = std::f64::consts::PI;
        for (least, most) in [(0.0, pi), (0.0, 3.1), (-pi, 0.0), (-3.0, 3.0)] {
            for spin in [8.0, -8.0] {
                let joint =
                    Joint::hinge_within(DVec3::ZERO, DVec3::X * -0.4, DVec3::Y, least, most);
                let middle = 0.5 * (least + most);
                let [mut still, mut door] = door(middle);
                door.spin = DVec3::Y * spin;
                door.vel = door.spin.cross(door.pos);
                for _ in 0..5 * SECOND {
                    step(&joint, &mut still, &mut door, 0.0);
                    let past = wrap(joint.angle(&still, &door) - middle).abs() - (most - middle);
                    assert!(past < 0.02, "{least} to {most}: {past} past");
                }
            }
        }
    }

    #[test]
    fn a_joint_set_down_past_a_limit_comes_back_and_stays() {
        let joint = Joint::hinge_within(DVec3::ZERO, DVec3::X * -0.4, DVec3::Y, 0.0, 1.0);
        let [mut still, mut door] = door(1.8);
        let mut least = f64::INFINITY;
        for _ in 0..5 * SECOND {
            step(&joint, &mut still, &mut door, 0.0);
            assert!(door.spin.length() < MENDS + 1e-9);
            least = least.min(joint.angle(&still, &door));
        }
        let end = joint.angle(&still, &door);
        assert!(end < 1.0 + FORCED, "still at {end}");
        // It is let go at the limit's own slowest pace, and not at the one it came back at.
        assert!(door.spin.length() < 0.3, "it flies on at {}", door.spin.y);
        assert!(least > -0.02);
    }

    #[test]
    fn drag_slows_a_joint_by_as_much_as_it_says_and_never_turns_it_back() {
        for drag in [0.0, 1e-200, 0.5, 1e6] {
            let joint = Joint::hinge(DVec3::ZERO, DVec3::X * -0.4, DVec3::Y).with_drag(drag);
            let [mut still, mut door] = door(0.0);
            door.spin = DVec3::Y * 2.0;
            door.vel = door.spin.cross(door.pos);
            for _ in 0..SECOND {
                let before = door.spin.y;
                step(&joint, &mut still, &mut door, 0.0);
                // The hinge itself takes up a trace of speed as it first holds.
                assert!(door.spin.y < before + 1e-4 && door.spin.y > -1e-9);
            }
            // About the hinge: a third of the mass times the width squared, and a trace of its depth.
            let inertia = 20.0 * (0.64 + 0.0004) / 3.0;
            let left = 2.0 * libm::exp(-drag / inertia);
            assert!(
                (door.spin.y - left).abs() < 0.01,
                "{} for {left}",
                door.spin.y
            );
        }
    }

    /// Rods of 2 kg and 0.5 m, end to end, held out to the side from rest for 10 s, each step started
    /// from the last: how fast the fastest part moves in the last second.
    fn chain(count: usize, joints: &[Joint], motor: Option<Motor>, rounds: usize) -> f64 {
        let out = turn_by(DVec3::Z * std::f64::consts::FRAC_PI_2);
        let mut bodies = vec![Body::unmoved(DVec3::ZERO, DQuat::IDENTITY)];
        for i in 0..count {
            let mut rod = Body::capsule(2.0, 0.2, 0.05);
            rod.turn = out;
            rod.pos = DVec3::X * (0.25 + 0.5 * i as f64);
            bodies.push(rod);
        }
        let mut kept = vec![Kept::default(); count];
        let mut fastest: f64 = 0.0;
        for step in 0..10 * SECOND {
            for body in &mut bodies[1..] {
                body.vel.y -= GRAVITY * DT;
            }
            let mut holds: Vec<_> = (0..count)
                .map(|i| {
                    let hold = joints[i].hold(&bodies[i], &bodies[i + 1], DT);
                    match motor {
                        Some(motor) => hold.towards(DQuat::IDENTITY, motor),
                        None => hold,
                    }
                })
                .collect();
            for (i, hold) in holds.iter_mut().enumerate() {
                let (a, b) = bodies.split_at_mut(i + 1);
                hold.start(&kept[i], &mut a[i], &mut b[0]);
            }
            for _ in 0..rounds {
                for (i, hold) in holds.iter_mut().enumerate() {
                    let (a, b) = bodies.split_at_mut(i + 1);
                    hold.solve(&mut a[i], &mut b[0]);
                }
            }
            for (kept, hold) in kept.iter_mut().zip(&holds) {
                *kept = hold.kept();
            }
            for body in &mut bodies[1..] {
                body.advance(DT);
                if step >= 9 * SECOND {
                    fastest = fastest.max(body.vel.length());
                }
            }
        }
        fastest
    }

    #[test]
    fn a_chain_started_from_the_last_step_comes_to_rest_however_stiff_its_motors() {
        let out = turn_by(DVec3::Z * std::f64::consts::FRAC_PI_2);
        let ends = |i: usize| [DVec3::Y * if i == 0 { 0.0 } else { -0.25 }, DVec3::Y * 0.25];
        // About its own length and the way it can't fall: held by the hinges alone.
        let hinges = [DVec3::X, DVec3::Y].iter().enumerate().map(|(i, &axis)| {
            let [on_a, on_b] = ends(i);
            let rest = if i == 0 { out } else { DQuat::IDENTITY };
            Joint::hinge(on_a, on_b, axis).with_rest(rest)
        });
        let hinges: Vec<_> = hinges.collect();
        for rounds in [8, 16] {
            let moves = chain(2, &hinges, None, rounds);
            assert!(moves < 0.01, "{rounds} rounds: at {moves}");
        }
        let balls: Vec<_> = (0..3)
            .map(|i| {
                let [on_a, on_b] = ends(i);
                let rest = if i == 0 { out } else { DQuat::IDENTITY };
                Joint::ball(on_a, on_b).with_rest(rest)
            })
            .collect();
        for (stiffness, damping) in [(1e3, 60.0), (5e4, 500.0), (1e6, 0.0), (1e9, 0.0)] {
            let motor = Motor {
                stiffness,
                damping,
                most: f64::INFINITY,
            };
            let moves = chain(3, &balls, Some(motor), 16);
            assert!(moves < 1e-6, "by {stiffness}: at {moves}");
        }
    }

    /// A rod held out level from a post that turns, by a hinge across it: the motor's torque stays the
    /// one that holds it, about the axis alone, however far the post has turned.
    #[test]
    fn a_motor_on_what_turns_keeps_to_its_axis_and_its_torque() {
        let post = DVec3::Y * 1.0;
        let mut base = Body::unmoved(DVec3::ZERO, turn_by(DVec3::Y * 0.4));
        base.spin = post;
        let mut rod = Body::capsule(2.0, 0.45, 0.05);
        let out = turn_by(DVec3::Z * std::f64::consts::FRAC_PI_2);
        rod.turn = base.turn * out;
        rod.pos = base.turn * (DVec3::X * 0.5);
        rod.spin = post;
        rod.vel = post.cross(rod.pos);
        let hinge = Joint::hinge(DVec3::ZERO, DVec3::Y * 0.5, DVec3::Z).with_rest(out);
        let motor = Motor {
            stiffness: 1e3,
            damping: 50.0,
            most: 20.0,
        };
        let raised = 0.3;
        let mut kept = Kept::default();
        for _ in 0..40 * SECOND {
            rod.vel.y -= GRAVITY * DT;
            let to = turn_by(DVec3::Z * raised);
            let mut hold = hinge.hold(&base, &rod, DT).towards(to, motor);
            hold.start(&kept, &mut base, &mut rod);
            for _ in 0..8 {
                hold.solve(&mut base, &mut rod);
            }
            kept = hold.kept();
            let (torque, axis) = (hold.driven() / DT, base.turn * DVec3::Z);
            assert!(torque.cross(axis).length() < 1e-9, "{torque}, about {axis}");
            base.advance(DT);
            rod.advance(DT);
        }
        let angle = hinge.angle(&base, &rod);
        // Its weight, and being swung round, which pulls it down to level, by its inertia about its end.
        let cos = libm::cos(angle);
        let weighs = 2.0 * GRAVITY * 0.5 * cos;
        let inertia = rod.angular_momentum().dot(post) / (cos * cos) + 2.0 * 0.25;
        let swings = inertia * libm::sin(angle) * cos;
        let torque = kept.driven.length() / DT;
        assert!(
            (torque - weighs - swings).abs() < 0.02,
            "{torque} for {weighs} and {swings}"
        );
        assert!((angle - raised).abs() < 0.02, "it is at {angle}");
    }

    #[test]
    fn a_motor_turns_the_second_body_in_the_first_ones_frame_from_its_rest() {
        let a = turn_by(DVec3::new(0.5, -1.1, 0.3));
        let rest = turn_by(DVec3::new(-0.4, 0.2, 0.9));
        let to = turn_by(DVec3::new(0.3, 0.6, -0.5));
        let mut still = Body::unmoved(DVec3::ZERO, a);
        let mut ball = Body::block(2.0, DVec3::new(0.1, 0.2, 0.3));
        ball.turn = a * rest;
        let start = ball;
        let joint = Joint::ball(DVec3::ZERO, DVec3::ZERO).with_rest(rest);
        let motor = Motor {
            stiffness: 50.0,
            damping: 5.0,
            most: f64::INFINITY,
        };
        let way = joint.hold(&still, &ball, DT).towards(to, motor).motor;
        for _ in 0..5 * SECOND {
            let mut hold = joint.hold(&still, &ball, DT).towards(to, motor);
            hold.solve(&mut still, &mut ball);
            ball.advance(DT);
        }
        let off = rotation(joint.turned(&still, &ball) * to.inverse());
        assert!(off.length() < 1e-9, "it is {off} off");
        // By the other quaternion of the same turn, it goes the same way there, and not round by
        // the other.
        assert_eq!(
            joint.hold(&still, &start, DT).towards(-to, motor).motor,
            way
        );
    }

    #[test]
    fn what_starts_pushes_both_ways_and_by_no_more_than_it_can() {
        let mut bodies = [
            Body::ball(2.0, 0.1),
            Body::block(3.0, DVec3::splat(0.2)),
        ];
        bodies[1].pos = DVec3::Y * -0.3;
        bodies[0].vel = DVec3::new(3.0, -2.0, 0.0);
        bodies[1].spin = DVec3::new(1.0, 2.0, 3.0);
        let momentum = |bodies: &[Body; 2]| {
            bodies.iter().fold([DVec3::ZERO; 2], |[p, l], body| {
                let straight = body.vel * body.mass;
                let turning = body.pos.cross(straight) + body.angular_momentum();
                [p + straight, l + turning]
            })
        };
        let before = momentum(&bodies);
        let [a, b] = &mut bodies;
        let joint = Joint::ball(DVec3::Y * -0.1, DVec3::Y * 0.2).with_drag(0.4);
        let motor = Motor {
            stiffness: 10.0,
            damping: 1.0,
            most: 1.0,
        };
        let mut hold = joint.hold(a, b, DT).towards(turn_by(DVec3::X), motor);
        let kept = Kept {
            pushed: DVec3::new(1.0, 2.0, 3.0),
            twisted: [0.0; 4],
            dragged: DVec3::new(0.1, 0.0, 0.2),
            driven: DVec3::new(0.0, 5.0, 0.0),
        };
        hold.start(&kept, a, b);
        assert!((hold.driven() / DT - DVec3::Y).length() < 1e-12);
        assert_eq!(hold.kept().dragged, kept.dragged);
        let mut contact = Contact::new(DVec3::Y * -0.1, DVec3::Y, 0.0, 0.5);
        contact.start_between(DVec3::new(3.0, 2.0, 4.0), a, b);
        // Its grip holds against sliding by half of what presses it.
        assert!((contact.pushed() - DVec3::new(0.6, 2.0, 0.8)).length() < 1e-12);
        contact.solve_between(a, b);
        hold.solve(a, b);
        let after = momentum(&bodies);
        for (after, before) in after.iter().zip(before) {
            assert!((after - before).length() < 1e-12, "{after} from {before}");
        }
    }

    #[test]
    fn what_a_limit_pushed_isnt_started() {
        let joint = Joint::hinge_within(DVec3::ZERO, DVec3::X * -0.4, DVec3::Y, -1.0, 1.0);
        let [mut still, mut door] = door(0.0);
        let kept = Kept {
            twisted: [0.0, 0.0, -5.0, -5.0],
            ..Kept::default()
        };
        joint
            .hold(&still, &door, DT)
            .start(&kept, &mut still, &mut door);
        assert_eq!(door.spin, DVec3::ZERO);
    }

    /// A rod of 2 kg, 1 m long, held by its end by a motor, straight out to the side of a hinge or a ball
    /// joint, for some seconds: how far down it is turned at most, in radians, and the motor's torque as
    /// they end.
    fn held_out(joint: Joint, motor: Motor, seconds: usize) -> (f64, DVec3) {
        let mut still = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
        let mut rod = Body::capsule(2.0, 0.45, 0.05);
        rod.turn = turn_by(DVec3::Z * std::f64::consts::FRAC_PI_2);
        rod.pos = DVec3::X * 0.5;
        let (mut torque, mut lowest) = (DVec3::ZERO, 0.0_f64);
        for _ in 0..seconds * SECOND {
            rod.vel.y -= GRAVITY * DT;
            let mut hold = joint
                .hold(&still, &rod, DT)
                .towards(DQuat::IDENTITY, motor);
            for _ in 0..8 {
                hold.solve(&mut still, &mut rod);
            }
            torque = hold.driven() / DT;
            assert!(torque.length() < motor.most * (1.0 + 1e-9));
            rod.advance(DT);
            let along = rod.turn * DVec3::Y;
            lowest = lowest.max(libm::atan2(along.y, -along.x));
        }
        (lowest, torque)
    }

    /// The two joints that [`held_out`] is by: at rest straight out.
    fn held_by() -> [Joint; 2] {
        let out = turn_by(DVec3::Z * std::f64::consts::FRAC_PI_2);
        [
            Joint::hinge(DVec3::ZERO, DVec3::Y * 0.5, DVec3::Z),
            Joint::ball(DVec3::ZERO, DVec3::Y * 0.5),
        ]
        .map(|joint| joint.with_rest(out))
    }

    #[test]
    fn a_motor_gives_as_a_spring_does_and_its_torque_is_what_it_holds() {
        for joint in held_by() {
            let motor = Motor {
                stiffness: 100.0,
                damping: 20.0,
                most: f64::INFINITY,
            };
            let (angle, torque) = held_out(joint, motor, 10);
            let weighs = 2.0 * GRAVITY * 0.5 * libm::cos(angle);
            assert!((torque.z - weighs).abs() < 1e-3, "{torque} for {weighs}");
            assert!((angle - weighs / 100.0).abs() < 1e-3, "it hangs at {angle}");
        }
    }

    #[test]
    fn a_motor_however_stiff_holds_still_and_one_too_weak_gives_way() {
        for joint in held_by() {
            for stiffness in [1e4, 1e9] {
                let motor = Motor {
                    stiffness,
                    damping: 0.0,
                    most: f64::INFINITY,
                };
                let (angle, _) = held_out(joint, motor, 2);
                assert!(angle.abs() < 2e-3, "by {stiffness}, it is at {angle}");
            }
            // It takes 9.8 N m to hold it out.
            for (most, holds) in [(12.0, true), (6.0, false)] {
                let motor = Motor {
                    stiffness: 1e4,
                    damping: 100.0,
                    most,
                };
                let (angle, _) = held_out(joint, motor, 2);
                assert_eq!(angle.abs() < 0.01, holds, "by {most} N m, at {angle}");
            }
        }
    }

    #[test]
    fn a_motor_turns_a_joint_to_where_it_is_told_and_stops_at_a_limit() {
        let motor = Motor {
            stiffness: 200.0,
            damping: 60.0,
            most: 80.0,
        };
        let on = [DVec3::ZERO, DVec3::X * -0.4];
        for (joint, to, reaches) in [
            (Joint::hinge(on[0], on[1], DVec3::Y), 2.0, 2.0),
            (
                Joint::hinge_within(on[0], on[1], DVec3::Y, -1.0, 1.0),
                2.0,
                1.0,
            ),
            (Joint::ball(on[0], on[1]), -2.0, -2.0),
        ] {
            let [mut still, mut door] = door(0.0);
            for _ in 0..10 * SECOND {
                let mut hold = joint
                    .hold(&still, &door, DT)
                    .towards(turn_by(DVec3::Y * to), motor);
                for _ in 0..8 {
                    hold.solve(&mut still, &mut door);
                }
                door.advance(DT);
            }
            let turned = rotation(door.turn).y;
            assert!((turned - reaches).abs() < 2e-3, "{turned} for {reaches}");
            assert!(door.spin.length() < 1e-2, "{}", door.spin);
        }
    }

    /// A leg of three parts that bears 60 kg on a light foot, its knee bent and held by motors.
    #[test]
    fn a_leg_under_a_load_stands_still_from_where_the_last_step_ended() {
        let creeps = |starts: bool, rounds: usize| {
            let bend = 0.2;
            let mut foot = Body::block(1.0, DVec3::new(0.15, 0.03, 0.15));
            let mut shin = Body::capsule(3.0, 0.2, 0.05);
            let mut load = Body::block(60.0, DVec3::new(0.2, 0.2, 0.2));
            foot.pos.y = 0.03;
            shin.turn = turn_by(DVec3::Z * bend);
            shin.pos = DVec3::Y * 0.06 + shin.turn * (DVec3::Y * 0.2);
            load.pos = DVec3::Y * 0.26 + shin.turn * (DVec3::Y * 0.4);
            let joints = [
                Joint::ball(DVec3::Y * 0.03, DVec3::Y * -0.2),
                Joint::hinge(DVec3::Y * 0.2, DVec3::Y * -0.2, DVec3::Z),
            ];
            let to = [turn_by(DVec3::Z * bend), turn_by(DVec3::Z * -bend)];
            let motor = Motor {
                stiffness: 2000.0,
                damping: 200.0,
                most: 500.0,
            };
            let mut kept = [Kept::default(); 2];
            let mut bore = [DVec3::ZERO; 4];
            for _ in 0..10 * SECOND {
                for body in [&mut foot, &mut shin, &mut load] {
                    body.vel.y -= GRAVITY * DT;
                }
                let mut contacts = [0, 1, 2, 3].map(|corner| {
                    let side = |bit: i32| if corner & bit == 0 { -0.15 } else { 0.15 };
                    let at = foot.point(DVec3::new(side(1), -0.03, side(2)));
                    let down = DVec3::new(at.x, 0.0, at.z);
                    Contact::new(down, DVec3::Y, (-at.y).max(0.0), 0.7)
                        .with_room(at.y.max(0.0) / DT)
                        .easing_out(DT)
                });
                let mut ankle = joints[0].hold(&foot, &shin, DT).towards(to[0], motor);
                let mut knee = joints[1].hold(&shin, &load, DT).towards(to[1], motor);
                if starts {
                    ankle.start(&kept[0], &mut foot, &mut shin);
                    knee.start(&kept[1], &mut shin, &mut load);
                    for (contact, bore) in contacts.iter_mut().zip(bore) {
                        contact.start(bore, &mut foot);
                    }
                }
                for _ in 0..rounds {
                    for contact in &mut contacts {
                        contact.solve(&mut foot);
                    }
                    ankle.solve(&mut foot, &mut shin);
                    knee.solve(&mut shin, &mut load);
                }
                kept = [ankle.kept(), knee.kept()];
                bore = contacts.map(|contact| contact.pushed());
                for body in [&mut foot, &mut shin, &mut load] {
                    body.advance(DT);
                }
            }
            (foot.pos.with_y(0.0).length(), load.vel.length())
        };
        let (crept, moves) = creeps(true, 16);
        assert!(crept < 2e-3 && moves < 1e-3, "{crept} m, at {moves}");
        let (from_nothing, _) = creeps(false, 16);
        assert!(from_nothing > 0.1, "{from_nothing} m");
    }

    #[test]
    fn a_joint_tells_what_it_bears() {
        let mut still = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
        let mut ball = Body::ball(3.0, 0.1);
        ball.pos = DVec3::Y * -0.5;
        let joint = Joint::ball(DVec3::ZERO, DVec3::Y * 0.5);
        let mut pushed = DVec3::ZERO;
        for _ in 0..SECOND {
            pushed = step(&joint, &mut still, &mut ball, GRAVITY);
        }
        let bears = pushed / DT;
        assert!((bears - DVec3::Y * 3.0 * GRAVITY).length() < 1e-6, "{bears}");
    }

    #[test]
    fn what_is_unmoved_stays_so() {
        let mut a = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
        let mut b = Body::unmoved(DVec3::X, DQuat::IDENTITY);
        let before = [a, b];
        let mut hold =
            Joint::hinge_within(DVec3::ZERO, DVec3::ZERO, DVec3::Y, -1.0, 1.0).hold(&a, &b, DT);
        let kept = Kept {
            pushed: DVec3::X,
            ..Kept::default()
        };
        hold.start(&kept, &mut a, &mut b);
        hold.solve(&mut a, &mut b);
        assert_eq!([a, b], before);
        let mut contact = Contact::new(DVec3::ZERO, DVec3::Y, 0.1, 0.5);
        contact.solve(&mut a);
        unsink(&mut a, &[contact]);
        assert_eq!(a, before[0]);
    }

    #[test]
    fn a_limb_dropped_on_a_floor_comes_to_rest_in_one_piece() {
        let mut arm = Arm::new(true);
        for body in &mut arm.bodies {
            body.pos.y += 1.0;
        }
        let elbow = arm.joints[1];
        let [_, upper, fore] = &mut arm.bodies;
        let radii = [0.045, 0.04];
        for _ in 0..5 * SECOND {
            let mut contacts = [Vec::new(), Vec::new()];
            for (i, body) in [&mut *upper, &mut *fore].into_iter().enumerate() {
                body.vel.y -= GRAVITY * DT;
                for end in [-0.1, 0.1] {
                    let end = body.point(DVec3::Y * end);
                    let depth = radii[i] - end.y;
                    if depth > 0.0 {
                        let at = DVec3::new(end.x, 0.0, end.z);
                        contacts[i].push(Contact::new(at, DVec3::Y, depth, 0.8));
                    }
                }
            }
            let mut hold = elbow.hold(upper, fore, DT);
            for _ in 0..8 {
                hold.solve(upper, fore);
                for contact in &mut contacts[0] {
                    contact.solve(upper);
                }
                for contact in &mut contacts[1] {
                    contact.solve(fore);
                }
            }
            unsink(upper, &contacts[0]);
            unsink(fore, &contacts[1]);
            upper.advance(DT);
            fore.advance(DT);
            let [a, b] = elbow.places(upper, fore);
            assert!((b - a).length() < 0.02, "{} m apart", (b - a).length());
        }
        for body in [upper, fore] {
            assert!(body.vel.length() < 0.05, "it moves at {}", body.vel);
            assert!(body.pos.y > 0.0 && body.pos.y < 0.3);
        }
    }

    /// As `a_run_is_the_same_on_every_machine` of the module, for joints.
    #[test]
    fn a_swing_is_the_same_on_every_machine() {
        let mut arm = Arm::new(true);
        let mut bits: u64 = 0;
        for _ in 0..10 * SECOND {
            arm.step(GRAVITY, 8);
            for body in &arm.bodies[1..] {
                for x in [body.pos, body.vel, body.spin]
                    .iter()
                    .flat_map(DVec3::to_array)
                {
                    bits = (bits ^ x.to_bits()).wrapping_mul(0x0100_0000_01b3);
                }
            }
        }
        assert_eq!(bits, 0x75a6_eed2_6373_09b1, "{bits:#x}");
    }
}
