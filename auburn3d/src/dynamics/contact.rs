//! Where a body touches what stands still, and the impulses that keep it out and hold it back.

use super::{Body, turn_by};
use crate::DVec3;

/// How deep a body may stay in what it touches: [`unsink`] leaves that much, so that a body at rest
/// keeps touching, rather than touch one step and not the next.
const SLOP: f64 = 0.002;

/// How much of what is left of a sinking each pass of [`unsink`] takes out.
const SHARE: f64 = 0.5;

/// A place where a body touches what stands still. It is of one step: the next makes its own.
///
/// [`solve`](Self::solve) stops the body going further in there, and rubs against its sliding, by
/// impulses that only ever take energy away: what sank in is moved back out by [`unsink`], which
/// moves the body and leaves its velocity alone. So a contact can't throw a body, however deep it
/// finds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    at: DVec3,
    normal: DVec3,
    depth: f64,
    grip: f64,
    /// How fast the body may still close in here: see [`with_room`](Self::with_room).
    room: f64,
    pressed: f64,
    tangents: [DVec3; 2],
    rubbed: [f64; 2],
}

impl Contact {
    /// A contact that has pushed nothing yet.
    ///
    /// - `at`: where, on the surface of what the body touches.
    /// - `normal`: out of that, of unit length.
    /// - `depth`: how far in the body is, in meters.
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
            pressed: 0.0,
            tangents: [first, normal.cross(first)],
            rubbed: [0.0; 2],
        }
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

    /// One round of both: [`press`](Self::press), then [`rub`](Self::rub).
    pub fn solve(&mut self, body: &mut Body) {
        self.press(body);
        self.rub(body);
    }

    /// Stops the body going further in here. It only pushes, and a round may take back
    /// some of what an earlier one pushed.
    pub fn press(&mut self, body: &mut Body) {
        if body.mass == f64::INFINITY {
            return;
        }
        let closing = self.normal.dot(body.vel_at(self.at)) + self.room;
        let push = (self.pressed - closing / body.give(self.normal, self.at)).max(0.0);
        body.push(self.normal * (push - self.pressed), self.at);
        self.pressed = push;
    }

    /// Holds the body back from sliding along the surface here, by no more than its grip on
    /// what presses them together, and then against the way it slides.
    pub fn rub(&mut self, body: &mut Body) {
        if self.grip <= 0.0 || body.mass == f64::INFINITY {
            return;
        }
        let arm = self.at - body.pos;
        let levers = self.tangents.map(|tangent| arm.cross(tangent));
        let turned = levers.map(|lever| body.spin_of(lever));
        let mass = 1.0 / body.mass;
        let give = [
            [mass + levers[0].dot(turned[0]), levers[0].dot(turned[1])],
            [levers[0].dot(turned[1]), mass + levers[1].dot(turned[1])],
        ];
        let sliding = body.vel_at(self.at);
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
        self.rubbed = rub;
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
