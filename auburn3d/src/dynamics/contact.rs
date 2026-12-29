//! Where a body touches what stands still, or another body, and the impulses that keep it out and
//! hold it back.

use super::{Body, turn_by};
use crate::DVec3;
use crate::touch::Touch;

/// How deep a body may stay in what it touches: [`unsink`] leaves that much, so that a body at rest
/// keeps touching, rather than touch one step and not the next.
const SLOP: f64 = 0.002;

/// How much of what is left of a sinking each pass of [`unsink`] takes out.
const SHARE: f64 = 0.5;

/// How much of what is left of a sinking [`Contact::easing_out`] takes back each step, and how fast at
/// most, in m/s.
const EASES: f64 = 0.1;
const RISES: f64 = 0.5;

/// A place where a body touches what stands still, or [another body](Self::solve_between). It is of one
/// step: the next makes its own.
///
/// [`solve`](Self::solve) stops the body going further in there, and rubs against its sliding, by
/// impulses that only ever take energy away: what sank in is moved back out by [`unsink`], which
/// moves the body and leaves its velocity alone. So a contact can't throw a body, however deep it
/// finds it. One made [`easing_out`](Self::easing_out) pushes it out instead, slowly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    at: DVec3,
    normal: DVec3,
    depth: f64,
    grip: f64,
    /// How fast the body may still close in here: see [`with_room`](Self::with_room).
    room: f64,
    /// How fast it is pushed out: see [`easing_out`](Self::easing_out).
    rises: f64,
    pressed: f64,
    tangents: [DVec3; 2],
    rubbed: [f64; 2],
}

impl Contact {
    /// A contact that has pushed nothing yet.
    ///
    /// - `at`: where, on the surface of what the body touches.
    /// - `normal`: out of that, of unit length.
    /// - `depth`: how far in the body is, in meters. For one that is still apart, 0, and
    ///   [`with_room`](Self::with_room), as [`from_touch`](Self::from_touch) has it.
    /// - `grip`: the coefficient of friction, how much of the push between them friction can be.
    pub fn new(at: DVec3, normal: DVec3, depth: f64, grip: f64) -> Self {
        debug_assert!(
            (normal.length_squared() - 1.0).abs() < 1e-4,
            "a contact's normal is of unit length: {normal}"
        );
        // Two directions along the surface, from an axis well away from the normal.
        let across = if normal.x.abs() < 0.57 {
            DVec3::X
        } else {
            DVec3::Y
        };
        let first = normal.cross(across).normalize();
        Self {
            at,
            normal,
            depth,
            grip,
            room: 0.0,
            rises: 0.0,
            pressed: 0.0,
            tangents: [first, normal.cross(first)],
            rubbed: [0.0; 2],
        }
    }

    /// The contact at a [`Touch`] of the body's shape with what it touches, for a step of `dt` seconds.
    /// One that is still apart there may [close in](Self::with_room) by as much as that within the step.
    ///
    /// `origin` is where in the world the query's shapes were placed from: 0, for a game that places
    /// them in the world. One whose world is large places them from near the body, as an `f32` is good
    /// to half a millimeter 5 km out.
    ///
    /// ```
    /// use auburn3d::dynamics::{Body, Contact};
    /// use auburn3d::prelude::*;
    /// use auburn3d::DVec3;
    ///
    /// // A ball falls at 3 m/s, and is 1 cm above a floor whose top is at y = 0.
    /// let mut body = Body::ball(1.0, 0.5);
    /// body.pos.y = 0.51;
    /// body.vel.y = -3.0;
    /// let floor = Box3d::new(Vec3::new(5.0, 1.0, 5.0));
    /// let floor_at = Vec3::new(0.0, -1.0, 0.0);
    ///
    /// let dt = 1.0 / 100.0;
    /// Ball::new(0.5).at(&body.pos.as_vec3()).each_touch(&floor.at(&floor_at), 0.05, |touch| {
    ///     Contact::from_touch(touch, DVec3::ZERO, 0.8, dt).solve(&mut body);
    /// });
    /// body.advance(dt);
    ///
    /// // It is stopped as it gets there.
    /// assert!((body.pos.y - 0.5).abs() < 1e-6);
    /// ```
    pub fn from_touch(touch: Touch, origin: DVec3, grip: f64, dt: f64) -> Self {
        debug_assert!(dt > 0.0, "a step takes more than no time: {dt}");
        let depth = f64::from(touch.depth);
        // Of unit length as `f64`s have it too.
        let normal = touch.normal.as_dvec3().normalize();
        let at = origin + touch.point.as_dvec3();
        Self::new(at, normal, depth.max(0.0), grip)
            .with_room((-depth).max(0.0) / dt)
    }

    /// Where it is, on the surface of what the body touches.
    pub fn at(&self) -> DVec3 {
        self.at
    }

    /// Out of what the body touches, of unit length.
    pub fn normal(&self) -> DVec3 {
        self.normal
    }

    /// How far in the body is, in meters.
    pub fn depth(&self) -> f64 {
        self.depth
    }

    /// The impulse that has kept the body out so far in this step, in N s.
    pub fn pressed(&self) -> f64 {
        self.pressed
    }

    /// The same, for a place the body hasn't reached yet: it may close in at up to this speed,
    /// which is the room it has left over the length of a step. So it is stopped as it gets
    /// there, rather than a step later and from inside.
    pub fn with_room(self, speed: f64) -> Self {
        debug_assert!(speed >= 0.0, "the room a contact leaves is 0 or more: {speed}");
        Self {
            room: speed,
            ..self
        }
    }

    /// The same, which also brings the body back out of what it has sunk into, over some steps of `dt`
    /// seconds. It is for a body held by joints, or on another body, in place of [`unsink`]: that moves
    /// one body alone, and so pulls its joints apart, where this pushes, which they pass on.
    ///
    /// The two part here at no more than 0.5 m/s, and slower the less it has sunk. The body keeps that
    /// speed, a little energy that it didn't have, and through a pile of bodies sunk into each other it
    /// adds up. So it is for the small sinking of a step, not for bodies set down deep in each other.
    pub fn easing_out(self, dt: f64) -> Self {
        debug_assert!(dt > 0.0, "a step takes more than no time: {dt}");
        let sunk = (self.depth - SLOP).max(0.0);
        Self {
            rises: (EASES * sunk / dt).min(RISES),
            ..self
        }
    }

    /// The impulse that has pushed the body so far in this step, in N s: out, and against its sliding.
    pub fn pushed(&self) -> DVec3 {
        self.normal * self.pressed
            + self.tangents[0] * self.rubbed[0]
            + self.tangents[1] * self.rubbed[1]
    }

    /// Pushes at once by what the same contact [pushed](Self::pushed) in the step before, for the rounds
    /// to correct: before the first of them, and after every contact and joint of the step is made. By
    /// it, what stands still under a load needs few rounds, as [`Hold::start`](super::Hold::start) says.
    ///
    /// Which contact is the same one is the game's to say, as by which corner of which body it is. One
    /// that is new isn't started.
    pub fn start(&mut self, pushed: DVec3, body: &mut Body) {
        let pushed = self.starts(pushed);
        body.push(pushed, self.at);
    }

    /// The same, for a contact with another body, as [`solve_between`](Self::solve_between).
    pub fn start_between(&mut self, pushed: DVec3, body: &mut Body, other: &mut Body) {
        let pushed = self.starts(pushed);
        body.push(pushed, self.at);
        other.push(-pushed, self.at);
    }

    /// As much of a push as this contact can give.
    fn starts(&mut self, pushed: DVec3) -> DVec3 {
        debug_assert!(
            self.pressed == 0.0,
            "a contact is started once, before its first round"
        );
        self.pressed = self.normal.dot(pushed).max(0.0);
        let rubbed = self.tangents.map(|tangent| tangent.dot(pushed));
        let (all, most) = (
            (rubbed[0] * rubbed[0] + rubbed[1] * rubbed[1]).sqrt(),
            self.grip * self.pressed,
        );
        let share = if all > most { most / all } else { 1.0 };
        self.rubbed = rubbed.map(|rub| rub * share);
        self.pushed()
    }

    /// One round of both: [`press`](Self::press), then [`rub`](Self::rub).
    pub fn solve(&mut self, body: &mut Body) {
        self.press(body);
        self.rub(body);
    }

    /// The same, for a body that touches another one, which moves too: what pushes the one pushes
    /// the other back. The contact is as the first one's: its place is on the other body, and its
    /// normal out of that.
    pub fn solve_between(&mut self, body: &mut Body, other: &mut Body) {
        self.press_on(body, Some(other));
        self.rub_on(body, Some(other));
    }

    /// Stops the body going further in here. It only pushes, and a round may take back
    /// some of what an earlier one pushed.
    pub fn press(&mut self, body: &mut Body) {
        self.press_on(body, None);
    }

    /// Holds the body back from sliding along the surface here, by no more than its grip on
    /// what presses them together, and then against the way it slides.
    pub fn rub(&mut self, body: &mut Body) {
        self.rub_on(body, None);
    }

    fn press_on(&mut self, body: &mut Body, other: Option<&mut Body>) {
        let mut closing = body.vel_at(self.at);
        let mut give = give(body, self.normal, self.at);
        if let Some(other) = &other {
            closing -= other.vel_at(self.at);
            give += self::give(other, self.normal, self.at);
        }
        if give <= 0.0 {
            return;
        }
        let closing = self.normal.dot(closing) + (self.room - self.rises);
        let push = (self.pressed - closing / give).max(0.0);
        let more = self.normal * (push - self.pressed);
        body.push(more, self.at);
        if let Some(other) = other {
            other.push(-more, self.at);
        }
        self.pressed = push;
    }

    fn rub_on(&mut self, body: &mut Body, other: Option<&mut Body>) {
        if self.grip <= 0.0 {
            return;
        }
        let mut sliding = body.vel_at(self.at);
        let mut give = self.gives(body);
        if let Some(other) = &other {
            sliding -= other.vel_at(self.at);
            let more = self.gives(other);
            for (row, more) in give.iter_mut().zip(more) {
                row[0] += more[0];
                row[1] += more[1];
            }
        }
        if give[0][0] <= 0.0 {
            return;
        }
        let sliding = self.tangents.map(|tangent| tangent.dot(sliding));
        // How fast it would slide had this contact not rubbed yet.
        let unheld = [
            sliding[0] - give[0][0] * self.rubbed[0] - give[0][1] * self.rubbed[1],
            sliding[1] - give[1][0] * self.rubbed[0] - give[1][1] * self.rubbed[1],
        ];
        let rub = friction(give, 0.0, unheld, self.grip * self.pressed);
        let more = self.tangents[0] * (rub[0] - self.rubbed[0])
            + self.tangents[1] * (rub[1] - self.rubbed[1]);
        body.push(more, self.at);
        if let Some(other) = other {
            other.push(-more, self.at);
        }
        self.rubbed = rub;
    }

    /// How much a push of 1 along each of the tangents speeds the body's place here up along each.
    fn gives(&self, body: &Body) -> [[f64; 2]; 2] {
        if body.mass == f64::INFINITY {
            return [[0.0; 2]; 2];
        }
        let arm = self.at - body.pos;
        let levers = self.tangents.map(|tangent| arm.cross(tangent));
        let turned = levers.map(|lever| body.spin_of(lever));
        let mass = 1.0 / body.mass;
        [
            [mass + levers[0].dot(turned[0]), levers[0].dot(turned[1])],
            [levers[0].dot(turned[1]), mass + levers[1].dot(turned[1])],
        ]
    }
}

/// [`Body::give`], which is 0 for one that nothing pushes.
fn give(body: &Body, along: DVec3, at: DVec3) -> f64 {
    if body.mass == f64::INFINITY {
        0.0
    } else {
        body.give(along, at)
    }
}

/// The push that friction holds a place by, along two directions on a surface.
///
/// - `give`: how much a push of 1 along each direction speeds the place up along each. It is
///   symmetric, and a push speeds the place up along itself, whichever way.
/// - `soft`: how much what holds it gives, as rubber does: it slides this fast for each
///   unit of push, and not at all at 0.
/// - `sliding`: how fast the place would slide along each with no push.
/// - `most`: the most it can push by, whichever way: its grip on what presses it down.
///
/// If the grip allows, the push stops the sliding, but for what the softness lets through.
/// Otherwise the place slides, and the push is all that the grip allows, against the way it
/// ends up sliding: Coulomb's law, by which friction takes as much speed as it can.
pub fn friction(give: [[f64; 2]; 2], soft: f64, sliding: [f64; 2], most: f64) -> [f64; 2] {
    debug_assert!(
        (give[0][1] - give[1][0]).abs() <= 1e-9 * (give[0][0] + give[1][1])
            && give[0][0] * give[1][1] > give[0][1] * give[1][0],
        "what a push gives is symmetric, and more than 0 along itself: {give:?}"
    );
    if most <= 0.0 {
        return [0.0; 2];
    }
    // Along the two directions in which a push speeds the place up along itself alone, the
    // two don't mix: `give`'s own axes, by how much each gives.
    let (mean, half) = (
        0.5 * (give[0][0] + give[1][1]),
        0.5 * (give[0][0] - give[1][1]),
    );
    let spread = (half * half + give[0][1] * give[0][1]).sqrt();
    let gives = [mean + spread, mean - spread];
    let axis = if spread <= 0.0 {
        [1.0, 0.0]
    } else if half >= 0.0 {
        [half + spread, give[0][1]]
    } else {
        [give[0][1], spread - half]
    };
    let length = (axis[0] * axis[0] + axis[1] * axis[1]).sqrt();
    let axis = [axis[0] / length, axis[1] / length];
    let slides = [
        axis[0] * sliding[0] + axis[1] * sliding[1],
        axis[0] * sliding[1] - axis[1] * sliding[0],
    ];
    // The push that leaves the place sliding against it, `softer` as fast for each unit of
    // push: with the softness of what holds it, what stops it.
    let push = |softer: f64| {
        [
            -slides[0] / (gives[0] + softer),
            -slides[1] / (gives[1] + softer),
        ]
    };
    let size = |push: [f64; 2]| (push[0] * push[0] + push[1] * push[1]).sqrt();
    let mut softer = soft;
    let mut held = push(softer);
    if size(held) > most {
        // It slides. Against the way it ends up sliding is the same as softer still, by as
        // much as brings the push down to what the grip allows: one unknown, which Newton's
        // method finds from below, on 1 / push, which is nearly a line in it.
        for _ in 0..8 {
            let all = size(held);
            let steeper = (held[0] * held[0] / (gives[0] + softer)
                + held[1] * held[1] / (gives[1] + softer))
                / (all * all * all);
            softer += (1.0 / most - 1.0 / all) / steeper;
            held = push(softer);
        }
        let all = size(held);
        held = [held[0] * most / all, held[1] * most / all];
    }
    [
        axis[0] * held[0] - axis[1] * held[1],
        axis[1] * held[0] + axis[0] * held[1],
    ]
}

/// Moves a body out of what it has sunk into at its contacts, most of the way, without changing its
/// velocity: so sinking in gives it no speed. The contacts' depths are of where the body was when
/// they were found, so this goes before [`Body::advance`], which moves it on from there.
pub fn unsink(body: &mut Body, contacts: &[Contact]) {
    if body.mass == f64::INFINITY {
        return;
    }
    let (mut moved, mut turned) = (DVec3::ZERO, DVec3::ZERO);
    for _ in 0..4 {
        for contact in contacts {
            let arm = contact.at - body.pos;
            let risen = contact.normal.dot(moved + turned.cross(arm));
            let left = contact.depth - SLOP - risen;
            if left <= 0.0 {
                continue;
            }
            let lever = arm.cross(contact.normal);
            let push = SHARE * left / body.give(contact.normal, contact.at);
            moved += contact.normal * (push / body.mass);
            turned += body.spin_of(lever * push);
        }
    }
    body.pos += moved;
    body.turn = (turn_by(turned) * body.turn).normalize();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DQuat;

    #[test]
    fn a_contact_stops_what_comes_at_it_and_no_more() {
        let mut body = Body::block(10.0, DVec3::splat(0.5));
        body.vel = DVec3::new(0.0, -3.0, 0.0);
        let mut contact = Contact::new(DVec3::new(0.0, -0.5, 0.0), DVec3::Y, 0.0, 0.0);
        contact.solve(&mut body);
        assert!(body.vel.length() < 1e-12);
        // Leaving, it isn't held.
        body.vel = DVec3::new(0.0, 2.0, 0.0);
        let mut contact = Contact::new(DVec3::new(0.0, -0.5, 0.0), DVec3::Y, 0.0, 0.0);
        contact.solve(&mut body);
        assert_eq!(body.vel, DVec3::new(0.0, 2.0, 0.0));
    }

    #[test]
    fn a_hold_that_can_stops_the_sliding_and_one_that_cant_pushes_against_it() {
        // A push along the first direction gives far more than one along the second, as one
        // that turns a light wheel does, and they mix.
        let give = [[0.09, 0.002], [0.002, 0.003]];
        let sliding = [0.3, -2.0];
        let after = |push: [f64; 2]| {
            [
                sliding[0] + give[0][0] * push[0] + give[0][1] * push[1],
                sliding[1] + give[1][0] * push[0] + give[1][1] * push[1],
            ]
        };
        // With grip to spare, it is stopped.
        let push = friction(give, 0.0, sliding, 1e6);
        assert!(
            after(push).iter().all(|slides| slides.abs() < 1e-9),
            "{:?}",
            after(push)
        );
        // Softly, it slides on by the softness times the push.
        let push = friction(give, 0.01, sliding, 1e6);
        let slides = after(push);
        assert!((slides[0] + 0.01 * push[0]).abs() < 1e-9);
        assert!((slides[1] + 0.01 * push[1]).abs() < 1e-9);
        // With too little grip, the push is all of it, and against the way it slides on.
        for soft in [0.0, 0.01] {
            let push = friction(give, soft, sliding, 50.0);
            let slides = after(push);
            let size = |v: [f64; 2]| (v[0] * v[0] + v[1] * v[1]).sqrt();
            assert!((size(push) - 50.0).abs() < 1e-9);
            let against = -(push[0] * slides[0] + push[1] * slides[1]) / (50.0 * size(slides));
            assert!(against > 1.0 - 1e-9, "{against}");
        }
        assert_eq!(friction(give, 0.0, sliding, 0.0), [0.0; 2]);
        assert_eq!(friction(give, 0.0, [0.0; 2], 5.0), [0.0; 2]);
    }

    #[test]
    fn a_contact_with_room_lets_the_body_close_in_that_fast() {
        let mut body = Body::block(10.0, DVec3::splat(0.5));
        body.vel = DVec3::new(0.0, -3.0, 0.0);
        let mut contact =
            Contact::new(DVec3::new(0.0, -0.6, 0.0), DVec3::Y, 0.0, 0.0).with_room(1.0);
        contact.solve(&mut body);
        assert!((body.vel.y + 1.0).abs() < 1e-12);
        // Slower than that, it is left alone.
        body.vel = DVec3::new(0.0, -0.5, 0.0);
        let mut contact =
            Contact::new(DVec3::new(0.0, -0.6, 0.0), DVec3::Y, 0.0, 0.0).with_room(1.0);
        contact.solve(&mut body);
        assert_eq!(body.vel, DVec3::new(0.0, -0.5, 0.0));
    }

    #[test]
    fn friction_is_against_the_way_it_slides() {
        // A corner of a block slides along x. A push there along x turns the block too, and so
        // moves the corner along z: what stops the one would start the other. With more to
        // stop than its grip allows, it rubs against the way the corner ends up sliding.
        let mut body = Body::block(10.0, DVec3::new(0.5, 0.5, 2.0));
        body.vel = DVec3::new(20.0, -1.0, 0.0);
        let at = DVec3::new(0.5, -0.5, 2.0);
        let mut contact = Contact::new(at, DVec3::Y, 0.0, 0.3);
        for _ in 0..8 {
            contact.solve(&mut body);
        }
        let [first, second] = contact.rubbed;
        let rub = contact.tangents[0] * first + contact.tangents[1] * second;
        assert!((rub.length() - 0.3 * contact.pressed).abs() < 1e-9);
        let sliding = body.vel_at(at) * DVec3::new(1.0, 0.0, 1.0);
        let against = -rub.normalize().dot(sliding.normalize());
        assert!(against > 0.9999, "{against}");
    }

    #[test]
    fn friction_takes_no_more_than_its_grip_on_the_push() {
        let mut body = Body::block(10.0, DVec3::splat(0.5));
        body.vel = DVec3::new(4.0, -3.0, 0.0);
        // Under its middle, so the ground's push spins nothing.
        let mut contact = Contact::new(DVec3::new(0.0, -0.5, 0.0), DVec3::Y, 0.0, 0.5);
        contact.solve(&mut body);
        // The ground pushed up by 30 N s, so it rubbed by 15 at most: less than would stop it.
        assert!((contact.pressed - 30.0).abs() < 1e-9);
        let [first, second] = contact.rubbed;
        let rubbed = (first * first + second * second).sqrt();
        assert!((rubbed - 15.0).abs() < 1e-9, "{rubbed}");
        assert!((body.vel.x - 2.5).abs() < 1e-9);
    }

    #[test]
    fn what_pushes_one_body_pushes_the_other_back() {
        // A block slides over another and presses into it, off its middle, with friction.
        let mut upper = Body::block(4.0, DVec3::splat(0.5));
        upper.pos = DVec3::new(0.3, 1.0, 0.1);
        upper.vel = DVec3::new(3.0, -2.0, 0.5);
        let mut lower = Body::block(10.0, DVec3::splat(0.5));
        let at = DVec3::new(0.2, 0.5, -0.1);
        let momentum = |upper: &Body, lower: &Body| {
            [upper, lower]
                .into_iter()
                .fold([DVec3::ZERO; 2], |[p, l], body| {
                    let straight = body.vel * body.mass;
                    let turning = body.pos.cross(straight) + body.angular_momentum();
                    [p + straight, l + turning]
                })
        };
        let start = momentum(&upper, &lower);
        let energy = upper.energy() + lower.energy();
        let mut contact = Contact::new(at, DVec3::Y, 0.0, 0.5);
        for _ in 0..20 {
            contact.solve_between(&mut upper, &mut lower);
        }
        let end = momentum(&upper, &lower);
        assert!((end[0] - start[0]).length() < 1e-12);
        assert!((end[1] - start[1]).length() < 1e-12);
        assert!(upper.energy() + lower.energy() < energy);
        // They no longer close in, and the lower one is dragged along.
        let closing = upper.vel_at(at) - lower.vel_at(at);
        assert!(closing.y.abs() < 1e-9, "{closing}");
        assert!(lower.vel.x > 0.1);
    }

    #[test]
    fn against_an_unmoved_body_it_is_as_against_the_ground() {
        let mut body = Body::block(4.0, DVec3::splat(0.5));
        body.vel = DVec3::new(3.0, -2.0, 0.5);
        let mut same = body;
        let mut ground = Body::unmoved(DVec3::NEG_Y, DQuat::IDENTITY);
        let at = DVec3::new(0.2, -0.5, -0.1);
        let mut contact = Contact::new(at, DVec3::Y, 0.0, 0.5);
        let mut other = contact;
        for _ in 0..4 {
            contact.solve(&mut body);
            other.solve_between(&mut same, &mut ground);
        }
        assert_eq!(body, same);
        assert_eq!(ground, Body::unmoved(DVec3::NEG_Y, DQuat::IDENTITY));
    }

    #[test]
    fn easing_out_brings_it_out_slowly_and_doesnt_throw_it() {
        // Half a meter deep.
        let dt = 1.0 / 240.0;
        let mut body = Body::ball(1.0, 0.5);
        for _ in 0..2400 {
            let depth = 0.5 - body.pos.y;
            if depth > 0.0 {
                Contact::new(DVec3::ZERO, DVec3::Y, depth, 0.0)
                    .easing_out(dt)
                    .solve(&mut body);
            }
            assert!(body.vel.y <= RISES + 1e-12);
            body.vel.y -= 9.81 * dt;
            body.advance(dt);
        }
        // It lies on the ground, no deeper than a body at rest may be and a step's fall.
        assert!((body.pos.y - 0.5).abs() < 0.01, "at {}", body.pos.y);
        assert!(body.vel.y.abs() < 0.05);
    }

    #[test]
    fn easing_out_and_room_are_the_same_in_either_order() {
        let contact = Contact::new(DVec3::ZERO, DVec3::Y, 0.3, 0.0);
        let dt = 1.0 / 240.0;
        let one = contact.with_room(0.2).easing_out(dt);
        assert_eq!(one, contact.easing_out(dt).with_room(0.2));
        assert_eq!(one, one.easing_out(dt));
        // Between two alike, each takes half of it, and an unmoved one takes none, on either side.
        let ball = Body::ball(1.0, 0.5);
        let still = Body::unmoved(DVec3::ZERO, DQuat::IDENTITY);
        for (mut a, mut b, up, down) in [
            (ball, ball, 0.25, -0.25),
            (ball, still, 0.5, 0.0),
            (still, ball, 0.0, -0.5),
        ] {
            contact.easing_out(dt).solve_between(&mut a, &mut b);
            assert!((a.vel.y - up).abs() < 1e-12 && (b.vel.y - down).abs() < 1e-12);
        }
    }

    #[test]
    fn unsinking_moves_it_out_and_gives_it_no_speed() {
        let mut body = Body::block(10.0, DVec3::splat(0.5));
        body.pos.y = 0.4;
        let contact = Contact::new(DVec3::ZERO, DVec3::Y, 0.1, 0.0);
        unsink(&mut body, &[contact]);
        assert!(
            body.pos.y > 0.49 && body.pos.y <= 0.5 - SLOP + 1e-12,
            "{}",
            body.pos.y
        );
        assert_eq!(body.vel, DVec3::ZERO);
        assert_eq!(body.spin, DVec3::ZERO);
    }
}
