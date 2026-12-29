//! Bodies that come to rest on each other by `each_touch` and `dynamics`: what one point for each pair
//! can't hold up.

use auburn3d::dynamics::{Body, Contact};
use auburn3d::prelude::*;
use auburn3d::{DQuat, DVec3};

const DT: f64 = 1.0 / 240.0;
/// More than any of them moves in a step.
const NEAR: f32 = 0.01;
/// The side of the floor, whose top is at y = 0.
const FLOOR: Vec3 = Vec3::new(10.0, 1.0, 10.0);

/// Bodies with their shapes, of which those of no finite mass stand still.
struct World {
    bodies: Vec<(Shape3d, Body)>,
    rounds: usize,
    grip: f64,
    /// The least `y` of a normal whose place holds a body: less than -1, all of them do.
    stands_on: f32,
    /// Where each contact of the last step was, between which two, and what it pushed: `None` if none is
    /// to start from that.
    last: Option<Vec<(usize, usize, DVec3, DVec3)>>,
}

impl World {
    /// Nothing but the floor.
    fn new() -> Self {
        let mut world = Self::empty();
        world.stand(FLOOR, DVec3::NEG_Y);
        world
    }

    fn empty() -> Self {
        Self {
            bodies: Vec::new(),
            rounds: 16,
            grip: 0.6,
            stands_on: -2.0,
            last: None,
        }
    }

    /// A block that stands still.
    fn stand(&mut self, half: Vec3, at: DVec3) {
        let body = Body::unmoved(at, DQuat::IDENTITY);
        self.bodies.push((Shape3d::box3d(half), body));
    }

    fn block(&mut self, mass: f64, half: Vec3, at: DVec3) -> usize {
        self.add(Shape3d::box3d(half), Body::block(mass, half.as_dvec3()), at)
    }

    /// A capsule along its own y.
    fn limb(&mut self, mass: f64, half: f32, radius: f32, at: DVec3, turn: DQuat) -> usize {
        let end = Vec3::Y * half;
        let body = Body::capsule(mass, f64::from(half), f64::from(radius));
        let which = self.add(Shape3d::capsule(-end, end, radius), body, at);
        self.bodies[which].1.turn = turn;
        which
    }

    fn add(&mut self, shape: Shape3d, body: Body, at: DVec3) -> usize {
        let mut body = body;
        body.pos = at;
        self.bodies.push((shape, body));
        self.bodies.len() - 1
    }

    fn step(&mut self) {
        let bodies = &mut self.bodies;
        for (_, body) in bodies.iter_mut().filter(|(_, body)| body.mass.is_finite()) {
            body.vel.y -= 9.81 * DT;
        }
        // From the ground up, as the bodies were added.
        let mut contacts = Vec::new();
        for low in 0..bodies.len() {
            for high in low + 1..bodies.len() {
                // Placed from the upper one, so that a pair far out is as precise as one near 0.
                let origin = bodies[high].1.pos;
                let place = |which: usize| {
                    let body = &bodies[which].1;
                    Transform3d::from_translation((body.pos - origin).as_vec3())
                        .with_rotation(body.turn.as_quat())
                };
                let (upper_at, lower_at) = (place(high), place(low));
                let (upper, lower) = (&bodies[high].0, &bodies[low].0);
                upper
                    .at(&upper_at)
                    .each_touch(&lower.at(&lower_at), NEAR, |touch| {
                        if touch.normal.y >= self.stands_on {
                            let contact = Contact::from_touch(touch, origin, self.grip, DT);
                            contacts.push((high, low, contact.easing_out(DT)));
                        }
                    });
            }
        }
        let mut both = |high: usize, low: usize, act: &mut dyn FnMut(&mut Body, &mut Body)| {
            let [upper, lower] = bodies.get_disjoint_mut([high, low]).expect("two bodies");
            act(&mut upper.1, &mut lower.1);
        };
        if let Some(last) = &self.last {
            for (high, low, contact) in &mut contacts {
                let far = |place: &&(usize, usize, DVec3, DVec3)| (place.2 - contact.at()).length();
                let nearest = (last.iter())
                    .filter(|place| (place.0, place.1) == (*high, *low))
                    .min_by(|p, q| far(p).total_cmp(&far(q)));
                if let Some(&(.., pushed)) = nearest {
                    both(*high, *low, &mut |a, b| contact.start_between(pushed, a, b));
                }
            }
        }
        for _ in 0..self.rounds {
            for (high, low, contact) in &mut contacts {
                both(*high, *low, &mut |a, b| contact.solve_between(a, b));
            }
        }
        if let Some(last) = &mut self.last {
            let pushed = (contacts.iter())
                .map(|(high, low, contact)| (*high, *low, contact.at(), contact.pushed()));
            *last = pushed.collect();
        }
        for (_, body) in bodies.iter_mut() {
            body.advance(DT);
        }
    }

    /// Steps it so many seconds.
    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds / DT) as usize {
            self.step();
        }
    }

    fn body(&self, which: usize) -> &Body {
        &self.bodies[which].1
    }

    /// That it lies still, within 1 cm of where it was put, but as much lower as what is below it can give:
    /// 2 mm for each of the `on` places on top of each other.
    #[track_caller]
    fn assert_rests(&self, which: usize, at: DVec3, on: usize) {
        let body = self.body(which);
        let sunk = (at.y - body.pos.y).clamp(0.0, 0.002 * on as f64);
        let at = at - DVec3::Y * sunk;
        assert!(
            (body.pos - at).length() < 0.01,
            "{which} is at {}, not {at}",
            body.pos
        );
        let fast = body.vel.length() + body.spin.length();
        assert!(
            fast < 0.01,
            "{which} moves, at {} and {}",
            body.vel,
            body.spin
        );
    }
}

/// Steps so many crates, stacked on a floor whose top is at `far`, and asks whether they stand.
#[track_caller]
fn assert_stack_stands(mut world: World, count: usize, far: DVec3) {
    world.stand(FLOOR, far + DVec3::NEG_Y);
    let half = Vec3::splat(0.25);
    let places: Vec<DVec3> = (0..count)
        .map(|k| {
            // Each a little off the one below, so that no corner is on another's.
            let off = 0.03 * (k % 2) as f64;
            far + DVec3::new(off, 0.25 + 0.5 * k as f64, -off)
        })
        .collect();
    let crates: Vec<usize> = places
        .iter()
        .map(|&at| world.block(5.0, half, at))
        .collect();
    world.run(5.0);
    for (k, (which, at)) in crates.into_iter().zip(places).enumerate() {
        world.assert_rests(which, at, k + 1);
    }
}

#[test]
fn a_stack_of_crates_stands() {
    assert_stack_stands(World::empty(), 6, DVec3::ZERO);
}

#[test]
fn a_stack_of_crates_stands_far_from_the_worlds_origin() {
    assert_stack_stands(World::empty(), 6, DVec3::new(5e3, 200.0, -8e3));
}

#[test]
fn a_tall_stack_stands_in_few_rounds_started_from_the_last_step() {
    // By the nearest place of the last step's. Without a start, it falls.
    let world = World {
        rounds: 4,
        last: Some(Vec::new()),
        ..World::empty()
    };
    assert_stack_stands(world, 10, DVec3::ZERO);
}

#[test]
fn a_crate_slides_on_from_tile_to_tile() {
    // By the places whose normal is up. The others are out of the tiles' sides, which the tiles beside
    // them hide, and stop it at the seams.
    let slides = |stands_on: f32| {
        let mut world = World {
            stands_on,
            ..World::empty()
        };
        for k in 0..6 {
            world.stand(
                Vec3::new(0.5, 0.5, 2.0),
                DVec3::new(f64::from(k), -0.5, 0.0),
            );
        }
        let thing = world.block(5.0, Vec3::splat(0.25), DVec3::new(0.0, 0.25, 0.0));
        world.grip = 0.0;
        world.bodies[thing].1.vel.x = 2.0;
        world.run(2.0);
        world.body(thing).vel.x
    };
    assert!((slides(0.7) - 2.0).abs() < 1e-6, "{}", slides(0.7));
    assert!(slides(-2.0) < 1.0, "{}", slides(-2.0));
}

#[test]
fn a_plank_lies_across_two_beams_with_no_corner_on_either() {
    let mut world = World::new();
    for x in [-0.5, 0.5] {
        world.stand(Vec3::new(0.1, 0.5, 2.0), DVec3::new(x, 0.5, 0.0));
    }
    // Its ends are past the beams, and theirs past its sides: they touch where edges cross alone.
    let at = DVec3::new(0.05, 1.03, 0.2);
    let plank = world.block(8.0, Vec3::new(1.0, 0.03, 0.15), at);
    world.run(4.0);
    world.assert_rests(plank, at, 1);
}

#[test]
fn a_log_lies_in_the_groove_between_two_others() {
    // Two stand still, side by side, and the third is a little longer and lies along both.
    let mut world = World::new();
    let along_x = DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2);
    for z in [-0.1, 0.1] {
        let still = Body::unmoved(DVec3::new(0.0, 0.1, z), along_x);
        let end = Vec3::Y * 0.5;
        world.bodies.push((Shape3d::capsule(-end, end, 0.1), still));
    }
    let at = DVec3::new(0.02, 0.1 + 0.2 * 0.75f64.sqrt(), 0.0);
    let log = world.limb(3.0, 0.55, 0.1, at, along_x);
    world.run(4.0);
    world.assert_rests(log, at, 1);
    let along = (world.body(log).turn * DVec3::Y).x.abs();
    assert!(along > 0.9999, "{along}");
}

#[test]
fn a_limb_lies_along_a_beam_and_doesnt_roll_off_its_ends() {
    // It is as long as the beam is, on its top, and by one point, it would rock from end to end.
    let mut world = World::new();
    world.stand(Vec3::new(0.6, 0.5, 0.2), DVec3::new(0.0, 0.5, 0.0));
    let along_x = DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2);
    let at = DVec3::new(0.0, 1.1, 0.0);
    let limb = world.limb(3.0, 0.6, 0.1, at, along_x);
    world.run(4.0);
    world.assert_rests(limb, at, 1);
    let turned = (world.body(limb).turn * DVec3::Y).x.abs();
    assert!(turned > 0.9999, "{turned}");
}
