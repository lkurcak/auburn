//! Capsules against the other shapes, and a ball against a segment, worked out by hand.

use auburn3d::prelude::*;
use std::f32::consts::{FRAC_PI_4, SQRT_2};

/// A capsule 3 long and 1 wide, lying along x, its ends' centers at x = ±1.
const LYING: Capsule = Capsule::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.5);

/// A character 0.8 wide and 2 tall, its feet 1 below its center.
const UPRIGHT: Capsule = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.4);

#[track_caller]
fn assert_near(got: Vec3, want: Vec3) {
    assert!((got - want).length() < 1e-4, "got {got:?}, want {want:?}");
}

#[track_caller]
fn assert_close(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-4, "got {got}, want {want}");
}

#[test]
fn a_ray_hits_a_capsule_on_its_side_and_on_its_end() {
    let capsule = LYING.at(&Vec3::ZERO);
    // From below, onto its side.
    let below_at = Vec3::new(0.0, -3.0, 0.0);
    let below = Point.at(&below_at);
    let hit = below.cast(&capsule, Vec3::Y).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.5, Vec3::NEG_Y, Vec3::new(0.0, -0.5, 0.0))
    );
    assert_eq!(below.toi_and_exit(&capsule, Vec3::Y), Some((2.5, 3.5)));
    // From the right, onto the tip of its end.
    let right_at = Vec3::new(3.0, 0.0, 0.0);
    let right = Point.at(&right_at);
    let hit = right.cast(&capsule, Vec3::NEG_X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.5, Vec3::X, Vec3::new(1.5, 0.0, 0.0))
    );
    // From below, 0.3 off its axis along z: onto its round side, 0.4 below the axis.
    let hit = Point
        .at(&Vec3::new(0.0, -3.0, 0.3))
        .cast(&capsule, Vec3::Y)
        .unwrap();
    assert_close(hit.time, 2.6);
    assert_near(hit.normal, Vec3::new(0.0, -0.8, 0.6));
    assert_near(hit.point, Vec3::new(0.0, -0.4, 0.3));
    // From below, 0.3 past the end's center: onto its rounding, 0.4 below that center.
    let hit = Point
        .at(&Vec3::new(1.3, -3.0, 0.0))
        .cast(&capsule, Vec3::Y)
        .unwrap();
    assert_close(hit.time, 2.6);
    assert_near(hit.normal, Vec3::new(0.6, -0.8, 0.0));
    assert_near(hit.point, Vec3::new(1.3, -0.4, 0.0));
    // Past its end by more than its radius, it misses.
    let past_at = Vec3::new(1.6, -3.0, 0.0);
    let past = Point.at(&past_at);
    assert_eq!(past.toi(&capsule, Vec3::Y), None);
}

#[test]
fn a_ray_hits_a_wire_of_no_radius_against_its_path() {
    let wire = Capsule::new(Vec3::NEG_Y, Vec3::Y, 0.0);
    let from = Vec3::new(-2.0, 0.25, 0.0);
    let (ray, wire) = (Point.at(&from), wire.at(&Vec3::ZERO));
    let hit = ray.cast(&wire, Vec3::X * 2.0).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.0, Vec3::NEG_X, Vec3::new(0.0, 0.25, 0.0))
    );
    let hit = wire.cast(&ray, Vec3::NEG_X * 2.0).unwrap();
    assert_eq!((hit.time, hit.normal, hit.point), (1.0, Vec3::X, from));
}

#[test]
fn a_point_moves_along_a_capsule() {
    let capsule = LYING.at(&Vec3::ZERO);
    // Along its axis, from past its end: in at the tip of one end, out at the other's.
    let on_axis_at = Vec3::new(3.0, 0.0, 0.0);
    let on_axis = Point.at(&on_axis_at);
    assert_eq!(
        on_axis.toi_and_exit(&capsule, Vec3::NEG_X),
        Some((1.5, 4.5))
    );
    // 0.3 off its axis: through the balls at its ends, 0.4 out from their centers along it.
    let off_axis_at = Vec3::new(3.0, 0.3, 0.0);
    let off_axis = Point.at(&off_axis_at);
    let (entry, exit) = off_axis.toi_and_exit(&capsule, Vec3::NEG_X).unwrap();
    assert_close(entry, 1.6);
    assert_close(exit, 4.4);
    let hit = off_axis.cast(&capsule, Vec3::NEG_X).unwrap();
    assert_close(hit.time, 1.6);
    assert_near(hit.normal, Vec3::new(0.8, 0.6, 0.0));
    assert_near(hit.point, Vec3::new(1.4, 0.3, 0.0));
    // In it already, beside its segment: out through the far end's ball.
    let inside_at = Vec3::new(0.0, 0.3, 0.0);
    let inside = Point.at(&inside_at);
    let (entry, exit) = inside.toi_and_exit(&capsule, Vec3::X).unwrap();
    assert_eq!(entry, 0.0);
    assert_close(exit, 1.4);
    // At rest, in it and beside it.
    assert_eq!(
        inside.toi_and_exit(&capsule, Vec3::ZERO),
        Some((0.0, f32::INFINITY))
    );
    assert_eq!(off_axis.toi_and_exit(&capsule, Vec3::ZERO), None);
    assert_eq!(off_axis.toi(&capsule, Vec3::ZERO), None);
    // One character falling onto another's head, and on through it, as a capsule of both.
    let below = UPRIGHT.at(&Vec3::ZERO);
    let above_at = Vec3::new(0.0, 5.0, 0.0);
    let above = UPRIGHT.at(&above_at);
    let hit = above.cast(&below, Vec3::NEG_Y).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (3.0, Vec3::Y, Vec3::new(0.0, 1.0, 0.0))
    );
    assert_eq!(above.toi_and_exit(&below, Vec3::NEG_Y), Some((3.0, 7.0)));
    // Against a segment of one point, a ball is against that point.
    let dot = Segment::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 2.0, 3.0));
    let ball = Ball::new(0.5);
    let ball = ball.at(&Vec3::ZERO);
    let dot_at = Vec3::new(1.0, 2.0, 3.0);
    let point = Point.at(&dot_at);
    for vel in [Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 2.2, 2.9), Vec3::X] {
        let (got, want) = (ball.cast(&dot.at(&Vec3::ZERO), vel), ball.cast(&point, vel));
        assert_eq!(got.map(|hit| hit.time), want.map(|hit| hit.time));
        if let (Some(got), Some(want)) = (got, want) {
            assert_near(got.normal, want.normal);
            assert_near(got.point, want.point);
        }
        assert_eq!(
            ball.toi_and_exit(&dot.at(&Vec3::ZERO), vel),
            ball.toi_and_exit(&point, vel)
        );
    }
}

#[test]
fn a_point_in_a_capsule_goes_out_across_its_segment() {
    let capsule = LYING.at(&Vec3::ZERO);
    let point = Vec3::new(0.5, 0.1, 0.0);
    assert!(Point.at(&point).collides(&capsule));
    let out = Point.at(&point).penetrates(&capsule).unwrap();
    assert_near(out, Vec3::new(0.0, 0.4, 0.0));
    let back = capsule.penetrates(&Point.at(&point)).unwrap();
    assert_near(back, Vec3::new(0.0, -0.4, 0.0));
    // 0.3 from its axis along -z: 0.2 more to go that way.
    let point = Vec3::new(-0.5, 0.0, -0.3);
    let out = Point.at(&point).penetrates(&capsule).unwrap();
    assert_near(out, Vec3::new(0.0, 0.0, -0.2));
    // Beyond the end, out from the end's center: 0.25 from it, and 0.25 more to go.
    let point = Vec3::new(1.15, 0.2, 0.0);
    let out = Point.at(&point).penetrates(&capsule).unwrap();
    assert_near(out, Vec3::new(0.15, 0.2, 0.0));
}

#[test]
fn a_ball_falls_onto_a_capsule() {
    let ball = Ball::new(0.5);
    let ball_at = Vec3::new(0.0, 3.0, 0.0);
    let hit = ball
        .at(&ball_at)
        .cast(&LYING.at(&Vec3::ZERO), Vec3::NEG_Y)
        .unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec3::Y, Vec3::new(0.0, 0.5, 0.0))
    );
    // The capsule rising into the ball, the other way round.
    let hit = LYING
        .at(&Vec3::ZERO)
        .cast(&ball.at(&ball_at), Vec3::Y)
        .unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec3::NEG_Y, Vec3::new(0.0, 2.5, 0.0))
    );
}

#[test]
fn a_ball_hits_a_pole_by_its_formula() {
    let pole = Segment::new(Vec3::new(2.0, -1.0, 0.0), Vec3::new(2.0, 1.0, 0.0));
    let pole = pole.at(&Vec3::ZERO);
    let ball = Ball::new(0.5);
    let hit = ball.at(&Vec3::ZERO).cast(&pole, Vec3::X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.5, Vec3::NEG_X, Vec3::new(2.0, 0.0, 0.0))
    );
    // Level with a point 0.3 above the pole's end: onto the end.
    let hit = ball
        .at(&Vec3::new(0.0, 1.3, 0.0))
        .cast(&pole, Vec3::X)
        .unwrap();
    assert_close(hit.time, 1.6);
    assert_near(hit.normal, Vec3::new(-0.8, 0.6, 0.0));
    assert_near(hit.point, Vec3::new(2.0, 1.0, 0.0));
    // Past the pole, it is out the other side once it has moved by 2.5.
    let span = ball.at(&Vec3::ZERO).toi_and_exit(&pole, Vec3::X);
    assert_eq!(span, Some((1.5, 2.5)));
    // The pole moving into the ball.
    let hit = pole.cast(&ball.at(&Vec3::ZERO), Vec3::NEG_X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.5, Vec3::X, Vec3::new(0.5, 0.0, 0.0))
    );
    // A ball through the pole goes out across it, against its velocity.
    let at = Vec3::new(2.0, 0.5, 0.2);
    assert_near(
        ball.at(&at).penetrates(&pole).unwrap(),
        Vec3::new(0.0, 0.0, 0.3),
    );
}

#[test]
fn a_character_lands_on_a_floor() {
    // A floor whose top is at y = 0, 10 wide each way.
    let floor = Box3d::new(Vec3::new(5.0, 1.0, 5.0));
    let floor_at = Vec3::new(0.0, -1.0, 0.0);
    let floor = floor.at(&floor_at);
    let fall = Vec3::new(0.0, -5.0, 0.0);
    let body_at = Vec3::new(0.0, 2.0, 0.0);
    let hit = UPRIGHT.at(&body_at).cast(&floor, fall).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (0.2, Vec3::Y, Vec3::ZERO)
    );
    // Over the floor's edge, 0.2 past it: on its rounded bottom, from the edge.
    let body_at = Vec3::new(5.2, 2.0, 1.0);
    let hit = UPRIGHT.at(&body_at).cast(&floor, fall).unwrap();
    let rise = (0.4f32 * 0.4 - 0.2 * 0.2).sqrt();
    assert_close(hit.time, (1.4 - rise) / 5.0);
    assert_near(hit.normal, Vec3::new(0.2, rise, 0.0) / 0.4);
    assert_near(hit.point, Vec3::new(5.0, 0.0, 1.0));
    // Over its corner, 0.2 past it along x and z: from the corner.
    let body_at = Vec3::new(5.2, 2.0, 5.2);
    let hit = UPRIGHT.at(&body_at).cast(&floor, fall).unwrap();
    let rise = (0.4f32 * 0.4 - 2.0 * 0.2 * 0.2).sqrt();
    assert_close(hit.time, (1.4 - rise) / 5.0);
    assert_near(hit.normal, Vec3::new(0.2, rise, 0.2) / 0.4);
    assert_near(hit.point, Vec3::new(5.0, 0.0, 5.0));
    // Standing on it, sunk in by 0.1, it goes up by 0.1.
    let standing_at = Vec3::new(0.0, 0.9, 0.0);
    let standing = UPRIGHT.at(&standing_at);
    assert_near(
        standing.penetrates(&floor).unwrap(),
        Vec3::new(0.0, 0.1, 0.0),
    );
}

#[test]
fn two_characters_run_into_each_other() {
    let (a, b) = (Vec3::ZERO, Vec3::new(3.0, 0.5, 0.0));
    let hit = UPRIGHT.at(&a).cast(&UPRIGHT.at(&b), Vec3::X).unwrap();
    // Their sides meet once they are 0.8 apart, along where both are straight: from y = -0.1 to
    // 0.6.
    assert_eq!(hit.time, 2.2);
    assert_eq!(hit.normal, Vec3::NEG_X);
    assert_near(hit.point, Vec3::new(2.6, 0.25, 0.0));
    let span = UPRIGHT.at(&a).toi_and_exit(&UPRIGHT.at(&b), Vec3::X);
    assert_eq!(span, Some((2.2, 3.8)));
    // Lying, as one falls asleep across the other's path, they meet side by side all the same.
    let lying = Capsule::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0), 0.4);
    let hit = UPRIGHT.at(&a).cast(&lying.at(&b), Vec3::X).unwrap();
    assert_eq!((hit.time, hit.normal), (2.2, Vec3::NEG_X));
    assert_near(hit.point, Vec3::new(2.6, 0.5, 0.0));
}

#[test]
fn a_character_lands_on_a_beam_and_on_a_slope() {
    // Along x, as the character is upright: by the formula.
    let beam = Segment::new(Vec3::new(-5.0, 0.0, 0.0), Vec3::new(5.0, 0.0, 0.0));
    let body_at = Vec3::new(1.0, 3.0, 0.25);
    let body = UPRIGHT.at(&body_at);
    let hit = body.cast(&beam.at(&Vec3::ZERO), Vec3::NEG_Y).unwrap();
    // Its bottom end's ball meets the beam 0.25 off its center.
    let rise = (0.4f32 * 0.4 - 0.25 * 0.25).sqrt();
    assert_close(hit.time, 2.4 - rise);
    assert_near(hit.normal, Vec3::new(0.0, rise, 0.25) / 0.4);
    assert_near(hit.point, Vec3::new(1.0, 0.0, 0.0));
    // A slope at 45°, turned another way, by the sweep of the character's segment: its rounded
    // bottom meets it 0.4 out from the point of the slope at x = 0, which its bottom end's center
    // falls onto.
    let slope = Segment::new(Vec3::new(-5.0, -5.0, 0.0), Vec3::new(5.0, 5.0, 0.0));
    let body_at = Vec3::new(0.0, 3.0, 0.0);
    let body = UPRIGHT.at(&body_at);
    let hit = body.cast(&slope.at(&Vec3::ZERO), Vec3::NEG_Y).unwrap();
    let normal = Vec3::new(-1.0, 1.0, 0.0) / SQRT_2;
    assert_close(hit.time, 2.4 - 0.4 * SQRT_2);
    assert_near(hit.normal, normal);
    let end = Vec3::new(0.0, 3.0 - 0.6 - hit.time, 0.0);
    assert_near(hit.point, end - normal * 0.4);
}

#[test]
fn a_turned_capsule_falls_onto_a_floor() {
    // At 45°, its lower end's center at (-1, 4, 0): its bottom is 3.75 above the floor.
    let capsule = Capsule::new(Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 0.0), 0.25);
    let floor = Box3d::new(Vec3::new(5.0, 1.0, 5.0));
    let floor_at = Vec3::new(0.0, -1.0, 0.0);
    let floor = floor.at(&floor_at);
    let hit = capsule
        .at(&Vec3::new(0.0, 5.0, 0.0))
        .cast(&floor, Vec3::NEG_Y)
        .unwrap();
    assert_close(hit.time, 3.75);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(-1.0, 0.0, 0.0));
    // The same capsule, upright and turned by `Transform3d`.
    let upright = Capsule::new(
        Vec3::new(0.0, -SQRT_2, 0.0),
        Vec3::new(0.0, SQRT_2, 0.0),
        0.25,
    );
    let turned = Transform3d::from_translation(Vec3::new(0.0, 5.0, 0.0))
        .with_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let toi = upright.at(&turned).toi(&floor, Vec3::NEG_Y);
    assert_close(toi.unwrap(), 3.75);
}

#[test]
fn a_capsule_against_a_turned_crate() {
    // A cube 2 wide, turned by 45° about z: its top edge, along z, is at y = √2.
    let turned =
        Transform3d::from_translation(Vec3::ZERO).with_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let crate_box = Box3d::cube(1.0);
    let crate_box = crate_box.at(&turned);
    // Upright above it, its bottom end's center 0.3 above the edge: 0.1 in.
    let body_at = Vec3::new(0.0, SQRT_2 + 0.9, 0.0);
    let body = UPRIGHT.at(&body_at);
    assert!(body.collides(&crate_box));
    assert_near(
        body.penetrates(&crate_box).unwrap(),
        Vec3::new(0.0, 0.1, 0.0),
    );
    assert_near(
        crate_box.penetrates(&body).unwrap(),
        Vec3::new(0.0, -0.1, 0.0),
    );
    // 0.5 above the edge, 0.1 apart.
    let body_at = Vec3::new(0.0, SQRT_2 + 1.1, 0.0);
    let body = UPRIGHT.at(&body_at);
    assert!(!body.collides(&crate_box));
    assert_eq!(body.penetrates(&crate_box), None);
    // Falling from y = 5, it reaches the edge once its bottom end's center is 0.4 above it.
    let body_at = Vec3::new(0.0, 5.0, 0.0);
    let body = UPRIGHT.at(&body_at);
    let hit = body.cast(&crate_box, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 4.0 - SQRT_2);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.0, SQRT_2, 0.0));
    // Lying along x, its segment 0.2 into the crate, below its edge: up by 0.2 and its radius.
    let lying_at = Vec3::new(0.0, SQRT_2 - 0.2, 0.0);
    let lying = LYING.at(&lying_at);
    assert_near(
        lying.penetrates(&crate_box).unwrap(),
        Vec3::new(0.0, 0.7, 0.0),
    );
    // At rest, a cast takes `collides`' answer, and parts them by the shortest move.
    let hit = lying.cast(&crate_box, Vec3::ZERO).unwrap();
    assert_eq!(hit.time, 0.0);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.0, SQRT_2, 0.0));
}

/// A cube 2 wide at the origin, turned by 45° about z: its top edge, along z, is at y = √2, and
/// the face to the right of it is across `(1, 1, 0) / √2`, 1 from the origin.
fn turned_crate() -> Transform3d {
    Transform3d::from_translation(Vec3::ZERO).with_rotation(Quat::from_rotation_z(FRAC_PI_4))
}

#[test]
fn a_character_lands_on_a_turned_crates_face() {
    let (crate_box, turned) = (Box3d::cube(1.0), turned_crate());
    let crate_box = crate_box.at(&turned);
    // Falling from y = 5, 0.5 to the right of the top edge: its bottom end's center, at
    // (0.5, y), is 0.4 from the face once 0.5 + y = 1.4 √2.
    let body_at = Vec3::new(0.5, 5.0, 0.0);
    let body = UPRIGHT.at(&body_at);
    let out = Vec3::new(0.5, 0.5, 0.0) * SQRT_2;
    let hit = body.cast(&crate_box, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 4.9 - 1.4 * SQRT_2);
    assert_near(hit.normal, out);
    assert_near(
        hit.point,
        Vec3::new(0.5, 1.4 * SQRT_2 - 0.5, 0.0) - 0.4 * out,
    );
    assert_close(
        body.toi(&crate_box, Vec3::NEG_Y).unwrap(),
        4.9 - 1.4 * SQRT_2,
    );
    // It leaves the crate by the face below that one, as its top end's center, at (0.5, y), is
    // 0.4 from it: 0.5 - y = 1.4 √2.
    let (entry, exit) = body.toi_and_exit(&crate_box, Vec3::NEG_Y).unwrap();
    assert_close(entry, 4.9 - 1.4 * SQRT_2);
    assert_close(exit, 5.1 + 1.4 * SQRT_2);
    // From a thousand up, as from nearby.
    let far_at = Vec3::new(0.5, 1000.0, 0.0);
    let hit = UPRIGHT.at(&far_at).cast(&crate_box, Vec3::NEG_Y).unwrap();
    assert!((hit.time - (999.9 - 1.4 * SQRT_2)).abs() < 1e-3);
    assert_near(hit.normal, out);
    // The crate, moving up at it, hits it as soon, with the normal out of the character.
    let hit = crate_box.cast(&body, Vec3::Y).unwrap();
    assert_close(hit.time, 4.9 - 1.4 * SQRT_2);
    assert_near(hit.normal, -out);
    assert_near(hit.point, Vec3::new(0.5, 4.4, 0.0) - 0.4 * out);
}

#[test]
fn a_capsule_lands_on_a_turned_crates_edge() {
    let (crate_box, turned) = (Box3d::cube(1.0), turned_crate());
    let crate_box = crate_box.at(&turned);
    // Lying along x, across the top edge: its side reaches the edge with its segment 0.5 above
    // it, where the two cross.
    let lying_at = Vec3::new(0.3, 5.0, 0.2);
    let lying = LYING.at(&lying_at);
    let hit = lying.cast(&crate_box, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 4.5 - SQRT_2);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.0, SQRT_2, 0.2));
    // It leaves by the bottom edge, as far below it.
    let (entry, exit) = lying.toi_and_exit(&crate_box, Vec3::NEG_Y).unwrap();
    assert_close(entry, 4.5 - SQRT_2);
    assert_close(exit, 5.5 + SQRT_2);
    // Upright, 0.2 to the right of the edge: its bottom end's center is 0.4 from the edge once
    // it is √0.12 above it, and the normal is from the edge to that center.
    let body_at = Vec3::new(0.2, 5.0, 0.0);
    let body = UPRIGHT.at(&body_at);
    let up = 0.12f32.sqrt();
    let hit = body.cast(&crate_box, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 4.4 - SQRT_2 - up);
    assert_near(hit.normal, Vec3::new(0.2, up, 0.0) / 0.4);
    assert_near(hit.point, Vec3::new(0.0, SQRT_2, 0.0));
    // The crate, falling onto the character from 5 up and 0.2 to the right, by its bottom edge:
    // √0.12 above the top end's center, with the normal out of the character.
    let above = Transform3d::from_translation(Vec3::new(0.2, 5.0, 0.0))
        .with_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let falling = Box3d::cube(1.0);
    let falling = falling.at(&above);
    let standing = UPRIGHT.at(&Vec3::ZERO);
    let hit = falling.cast(&standing, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 5.0 - SQRT_2 - 0.6 - up);
    assert_near(hit.normal, Vec3::new(0.2, up, 0.0) / 0.4);
    assert_near(hit.point, Vec3::new(0.2, 0.6 + up, 0.0));
    assert_close(
        falling.toi(&standing, Vec3::NEG_Y).unwrap(),
        4.4 - SQRT_2 - up,
    );
}

#[test]
fn a_capsule_passes_a_turned_crates_corner() {
    let (crate_box, turned) = (Box3d::cube(1.0), turned_crate());
    let crate_box = crate_box.at(&turned);
    // Upright, moving along z, 1.8 to the right: the crate's edge on that side, at x = √2,
    // ends in a corner at z = -1, which its side reaches at the height of its middle.
    let body_at = Vec3::new(1.8, 0.0, -5.0);
    let body = UPRIGHT.at(&body_at);
    let across = 1.8 - SQRT_2;
    let back = (0.16 - across * across).sqrt();
    let hit = body.cast(&crate_box, Vec3::Z).unwrap();
    assert_close(hit.time, 4.0 - back);
    assert_near(hit.normal, Vec3::new(across, 0.0, -back) / 0.4);
    assert_near(hit.point, Vec3::new(SQRT_2, 0.0, -1.0));
    // And leaves the corner at the edge's other end as far past it.
    let (entry, exit) = body.toi_and_exit(&crate_box, Vec3::Z).unwrap();
    assert_close(entry, 4.0 - back);
    assert_close(exit, 6.0 + back);
    // 1.9 to the right, it is more than its radius from the edge all the way.
    let past_at = Vec3::new(1.9, 0.0, -5.0);
    let past = UPRIGHT.at(&past_at);
    assert_eq!(past.cast(&crate_box, Vec3::Z), None);
    assert_eq!(past.toi(&crate_box, Vec3::Z), None);
    assert_eq!(past.toi_and_exit(&crate_box, Vec3::Z), None);
    // A capsule across a cube's corner, coming at it along the cube's diagonal: the corner
    // reaches the middle of its side.
    let across = Capsule::new(Vec3::new(-1.0, 1.0, 0.0), Vec3::new(1.0, -1.0, 0.0), 0.5);
    let cube = Box3d::cube(1.0);
    let cube = cube.at(&Vec3::ZERO);
    let diagonal = Vec3::ONE / 3.0f32.sqrt();
    let across_at = Vec3::splat(3.0);
    let hit = across.at(&across_at).cast(&cube, -Vec3::ONE).unwrap();
    assert_close(hit.time, 2.0 - 0.5 / 3.0f32.sqrt());
    assert_near(hit.normal, diagonal);
    assert_near(hit.point, Vec3::ONE);
}

#[test]
fn a_long_capsule_lands_flat_on_a_crate() {
    // A capsule at 45° between x and z, longer than the crate is wide, falls flat onto its top:
    // it is past the top's edges at both ends, so it touches them by its side, and the top all
    // along between them, from (-0.5, 1, -1) to (1, 1, 0.5).
    let long = Capsule::new(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(2.0, 0.0, 2.0), 0.5);
    let crate_box = Box3d::cube(1.0);
    let crate_box = crate_box.at(&Vec3::ZERO);
    let long_at = Vec3::new(0.5, 5.0, 0.0);
    let long = long.at(&long_at);
    let hit = long.cast(&crate_box, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 3.5);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.25, 1.0, -0.25));
    assert_eq!(long.toi_and_exit(&crate_box, Vec3::NEG_Y), Some((3.5, 6.5)));
    // A short one, over the top at both ends, touches it all along.
    let short = Capsule::new(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 0.0, 0.5), 0.5);
    let short_at = Vec3::new(0.2, 5.0, 0.0);
    let hit = short.at(&short_at).cast(&crate_box, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 3.5);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.2, 1.0, 0.0));
}

#[test]
fn a_capsule_in_a_turned_crate_parts_from_it_as_it_moves() {
    let (crate_box, turned) = (Box3d::cube(1.0), turned_crate());
    let crate_box = crate_box.at(&turned);
    // Upright above the top edge, its bottom end's center 0.3 above it: 0.1 in.
    let body_at = Vec3::new(0.0, SQRT_2 + 0.9, 0.0);
    let body = UPRIGHT.at(&body_at);
    for vel in [Vec3::NEG_Y, Vec3::Y, Vec3::X] {
        let hit = body.cast(&crate_box, vel).unwrap();
        assert_eq!(hit.time, 0.0);
        assert_near(hit.normal, Vec3::Y);
        assert_near(hit.point, Vec3::new(0.0, SQRT_2, 0.0));
        assert_eq!(body.toi(&crate_box, vel), Some(0.0));
    }
    // Moving up, it is out of it after 0.1.
    let (entry, exit) = body.toi_and_exit(&crate_box, Vec3::Y).unwrap();
    assert_eq!(entry, 0.0);
    assert_close(exit, 0.1);
    // Lying through the crate, its ends outside it and more than its radius from every edge
    // and corner, it is in it still.
    let through = Capsule::new(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(3.0, 0.0, 0.0), 0.1);
    let through_at = Vec3::new(0.0, 0.2, 0.3);
    let through = through.at(&through_at);
    assert_eq!(through.toi(&crate_box, Vec3::Z), Some(0.0));
    assert_eq!(through.cast(&crate_box, Vec3::Z).unwrap().time, 0.0);
    // 0.5 above the edge, 0.1 apart, and moving away, it never touches it.
    let apart_at = Vec3::new(0.0, SQRT_2 + 1.1, 0.0);
    let apart = UPRIGHT.at(&apart_at);
    assert_eq!(apart.toi(&crate_box, Vec3::Y), None);
    assert_close(apart.toi(&crate_box, Vec3::NEG_Y).unwrap(), 0.1);
}

#[test]
fn a_capsule_too_slow_for_a_number_to_say_when_never_leaves_a_turned_crate() {
    let crate_box = Box3d::new(Vec3::splat(50.0));
    let (at, crate_at) = (Vec3::new(3.0, 50.0, 0.0), turned_crate());
    let (pill, crate_box) = (UPRIGHT.at(&at), crate_box.at(&crate_at));
    // Out of it in 10³⁹ s or so, which an `f32` has no number for.
    for vel in [Vec3::Y * 1e-38, Vec3::NEG_Y * 1e-38] {
        let (entry, exit) = pill.toi_and_exit(&crate_box, vel).unwrap();
        assert_eq!((entry, exit), (0.0, f32::INFINITY));
    }
}

#[test]
fn a_capsule_beyond_a_turned_crates_face_is_apart_from_it() {
    let (crate_box, turned) = (Box3d::cube(1.0), turned_crate());
    let crate_box = crate_box.at(&turned);
    // Upright over the middle of the face to the right of the top edge, its bottom end's center
    // `gap` from the face.
    let out = Vec3::new(0.5, 0.5, 0.0) * SQRT_2;
    let over = |gap: f32| out * (1.0 + gap) + Vec3::new(0.0, 0.6, 0.0);
    // 0.41 from it, 0.01 more than its radius: the face parts them.
    let apart_at = over(0.41);
    let apart = UPRIGHT.at(&apart_at);
    assert!(!apart.collides(&crate_box));
    assert_eq!(apart.penetrates(&crate_box), None);
    assert_eq!(crate_box.penetrates(&apart), None);
    assert_eq!(apart.cast(&crate_box, Vec3::ZERO), None);
    // 0.3 from it, 0.1 in: out along the face's normal.
    let within_at = over(0.3);
    let within = UPRIGHT.at(&within_at);
    assert!(within.collides(&crate_box));
    assert_near(within.penetrates(&crate_box).unwrap(), 0.1 * out);
    assert_near(crate_box.penetrates(&within).unwrap(), -0.1 * out);
    let hit = within.cast(&crate_box, Vec3::ZERO).unwrap();
    assert_eq!(hit.time, 0.0);
    assert_near(hit.normal, out);
    assert_near(hit.point, out);
}

#[test]
fn a_capsule_near_a_turned_crate_parts_from_its_nearest_point() {
    let (crate_box, turned) = (Box3d::cube(1.0), turned_crate());
    let crate_box = crate_box.at(&turned);
    // Lying along x across the top edge, its segment 0.4 above it, and its ends 0.99 from the
    // faces below them: up, by 0.1, from the edge.
    let lying_at = Vec3::new(0.0, SQRT_2 + 0.4, 0.2);
    let lying = LYING.at(&lying_at);
    assert!(lying.collides(&crate_box));
    assert_near(
        lying.penetrates(&crate_box).unwrap(),
        Vec3::new(0.0, 0.1, 0.0),
    );
    assert_near(
        crate_box.penetrates(&lying).unwrap(),
        Vec3::new(0.0, -0.1, 0.0),
    );
    let hit = lying.cast(&crate_box, Vec3::ZERO).unwrap();
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.0, SQRT_2, 0.2));
    // Upright beside the right edge, at x = √2, and past its corner at z = -1, 0.3 out along x
    // and 0.2 along z: out from the corner, by 0.4 less √0.13.
    let beside_at = Vec3::new(SQRT_2 + 0.3, 0.0, -1.2);
    let beside = UPRIGHT.at(&beside_at);
    let away = Vec3::new(0.3, 0.0, -0.2);
    let out = away / away.length();
    let depth = 0.4 - away.length();
    assert!(beside.collides(&crate_box));
    assert_near(beside.penetrates(&crate_box).unwrap(), out * depth);
    assert_near(crate_box.penetrates(&beside).unwrap(), -out * depth);
    let hit = beside.cast(&crate_box, Vec3::ZERO).unwrap();
    assert_near(hit.normal, out);
    assert_near(hit.point, Vec3::new(SQRT_2, 0.0, -1.0));
    // 0.5 out along x, 0.3 apart: the face beside the corner doesn't part them, the corner does.
    let past_at = Vec3::new(SQRT_2 + 0.5, 0.0, -1.2);
    let past = UPRIGHT.at(&past_at);
    assert!(!past.collides(&crate_box));
    assert_eq!(past.penetrates(&crate_box), None);
    // Lying along the face to the right of the top edge, 0.3 out from it, at 30° to its edges,
    // and over them at both ends: out along the face's normal, by 0.2, where an end is over
    // nothing of the face, and the segment crosses its edges.
    let face = Vec3::new(0.5, 0.5, 0.0) * SQRT_2;
    let along = Vec3::new(0.5, -0.5, 0.0) * SQRT_2 * 0.75f32.sqrt() + Vec3::Z * 0.5;
    let long = Capsule::new(-2.0 * along, 2.0 * along, 0.5);
    let long_at = face * 1.3;
    let long = long.at(&long_at);
    assert!(long.collides(&crate_box));
    assert_near(long.penetrates(&crate_box).unwrap(), 0.2 * face);
    assert_near(crate_box.penetrates(&long).unwrap(), -0.2 * face);
    let hit = long.cast(&crate_box, Vec3::ZERO).unwrap();
    assert_near(hit.normal, face);
    // On the face, under the segment.
    assert_close(hit.point.dot(face), 1.0);
    let under = hit.point - face;
    assert_near(under, along * under.dot(along));
    assert!(under.dot(along).abs() <= 2.0);
}

#[test]
fn two_crossed_capsules_part_across_both() {
    // Two segments 2√2 long, crossed at right angles, 0.05 apart along z, each rounded by 0.1:
    // `a` goes 0.15 down.
    let a = Capsule::new(Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 0.0), 0.1);
    let b = Capsule::new(Vec3::new(-1.0, 1.0, 0.05), Vec3::new(1.0, -1.0, 0.05), 0.1);
    let (a_at, b) = (Vec3::ZERO, b.at(&Vec3::ZERO));
    assert!(a.at(&a_at).collides(&b));
    let out = a.at(&a_at).penetrates(&b).unwrap();
    assert_near(out, Vec3::new(0.0, 0.0, -0.15));
    // Moved by it, they only touch, within rounding: a little less, they still overlap, and a
    // little more, they don't.
    let (less, more) = (out * 0.99, out * 1.01);
    assert!(a.at(&less).collides(&b));
    assert!(!a.at(&more).collides(&b));
    // Along axes, crossed through each other, by the formula: up or down by both radii.
    let along_x = Capsule::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.1);
    let along_y = Capsule::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.1);
    let out = along_x
        .at(&Vec3::ZERO)
        .penetrates(&along_y.at(&Vec3::ZERO))
        .unwrap();
    assert_near(out.abs(), Vec3::new(0.0, 0.0, 0.2));
}

/// A beam 10 long along x, at the origin.
fn beam() -> Segment {
    Segment::new(Vec3::new(-5.0, 0.0, 0.0), Vec3::new(5.0, 0.0, 0.0))
}

/// A rod at 45° between x and z, 0.5 wide: turned another way than a beam along x.
const ROD: Capsule = Capsule::new(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 1.0), 0.25);

#[test]
fn a_rod_falls_across_a_beam_side_on() {
    let beam = beam();
    let beam = beam.at(&Vec3::ZERO);
    // Its segment is over the beam's at x = 0.1, where it is at z = 0: their sides meet there,
    // once it is 0.25 above.
    let rod_at = Vec3::new(0.2, 3.0, 0.1);
    let rod = ROD.at(&rod_at);
    let hit = rod.cast(&beam, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 2.75);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.1, 0.0, 0.0));
    assert_close(rod.toi(&beam, Vec3::NEG_Y).unwrap(), 2.75);
    // It leaves the beam as far below it.
    let (entry, exit) = rod.toi_and_exit(&beam, Vec3::NEG_Y).unwrap();
    assert_close(entry, 2.75);
    assert_close(exit, 3.25);
    // From a thousand up, as from nearby.
    let far_at = Vec3::new(0.2, 1000.0, 0.1);
    let hit = ROD.at(&far_at).cast(&beam, Vec3::NEG_Y).unwrap();
    assert!((hit.time - 999.75).abs() < 1e-3);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.1, 0.0, 0.0));
    // The beam, rising at it, hits it as soon, with the normal out of the rod, on its side.
    let hit = beam.cast(&rod, Vec3::Y).unwrap();
    assert_close(hit.time, 2.75);
    assert_near(hit.normal, Vec3::NEG_Y);
    assert_near(hit.point, Vec3::new(0.1, 2.75, 0.0));
    // Past the beam's end, it misses.
    let past_at = Vec3::new(6.5, 3.0, 0.0);
    assert_eq!(ROD.at(&past_at).toi(&beam, Vec3::NEG_Y), None);
}

#[test]
fn a_character_lands_on_a_turned_beam_by_its_end() {
    // A beam at 45° between x and z, through (0.5, 0, 0.5).
    let beam = Segment::new(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(2.0, 0.0, 2.0));
    let beam = beam.at(&Vec3::ZERO);
    // Over it, its bottom end's center is 2.4 above it, and comes within 0.4 of it.
    let body_at = Vec3::new(0.5, 3.0, 0.5);
    let body = UPRIGHT.at(&body_at);
    let hit = body.cast(&beam, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 2.0);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.5, 0.0, 0.5));
    // 0.3 to the side of it, it comes within 0.4 of it √0.07 above it.
    let side = Vec3::new(1.0, 0.0, -1.0) / SQRT_2;
    let body_at = Vec3::new(0.5, 3.0, 0.5) + 0.3 * side;
    let body = UPRIGHT.at(&body_at);
    let up = 0.07f32.sqrt();
    let hit = body.cast(&beam, Vec3::NEG_Y).unwrap();
    assert_close(hit.time, 2.4 - up);
    assert_near(hit.normal, (0.3 * side + Vec3::new(0.0, up, 0.0)) / 0.4);
    assert_near(hit.point, Vec3::new(0.5, 0.0, 0.5));
    // Walking into the beam's end, which a post holds up 1.4 above the floor, its side meets it.
    let held = Segment::new(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 0.0));
    let held_at = Vec3::new(0.0, 1.4, 0.0);
    let held = held.at(&held_at);
    let body_at = Vec3::new(3.0, 1.0, 0.0);
    let hit = UPRIGHT.at(&body_at).cast(&held, Vec3::NEG_X).unwrap();
    assert_close(hit.time, 2.6);
    assert_near(hit.normal, Vec3::X);
    assert_near(hit.point, Vec3::new(0.0, 1.4, 0.0));
}

#[test]
fn two_capsules_meet_end_to_end() {
    // One at 45° in the xy plane, moving along its own line, and one along z from the point it
    // moves at: their ends' balls meet, 0.2 apart, as the end meets the other's side.
    let a = Capsule::new(Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 0.0), 0.1);
    let b = Capsule::new(Vec3::new(1.0, 1.0, 0.0), Vec3::new(1.0, 1.0, 2.0), 0.1);
    let a_at = Vec3::new(-5.0, -5.0, 0.0);
    let (a, b) = (a.at(&a_at), b.at(&Vec3::ZERO));
    let hit = a.cast(&b, Vec3::new(1.0, 1.0, 0.0)).unwrap();
    let back = Vec3::new(-1.0, -1.0, 0.0) / SQRT_2;
    assert_close(hit.time, 5.0 - 0.2 / SQRT_2);
    assert_near(hit.normal, back);
    assert_near(hit.point, Vec3::new(1.0, 1.0, 0.0) + 0.1 * back);
    // Crossing under `b`'s end, 0.1 below it, its side meets the end's ball, as `b`'s line is
    // √0.03 across from its own, out of the cylinder around `b`'s segment.
    let across = 0.03f32.sqrt();
    let under_at = Vec3::new(1.0, 1.0, -0.1) - (1.0 + across) * Vec3::new(1.0, 1.0, 0.0) / SQRT_2;
    let under = Capsule::new(Vec3::new(-1.0, 1.0, 0.0), Vec3::new(1.0, -1.0, 0.0), 0.1);
    let under = under.at(&under_at);
    let hit = under.cast(&b, Vec3::new(1.0, 1.0, 0.0)).unwrap();
    let normal = Vec3::new(-across / SQRT_2, -across / SQRT_2, -0.1) / 0.2;
    assert_close(hit.time, 1.0 / SQRT_2);
    assert_near(hit.normal, normal);
    assert_near(hit.point, Vec3::new(1.0, 1.0, 0.0) + 0.1 * normal);
}

#[test]
fn two_characters_facing_different_ways_run_into_each_other() {
    // As in `two_characters_run_into_each_other`, but each turned about its own axis: their
    // segments are parallel, and their sides meet along where both are straight, from y = -0.1
    // to 0.6.
    let a = Transform3d::from_translation(Vec3::ZERO).with_rotation(Quat::from_rotation_y(0.3));
    let b = Transform3d::from_translation(Vec3::new(3.0, 0.5, 0.0))
        .with_rotation(Quat::from_rotation_y(-1.1));
    let (a, b) = (UPRIGHT.at(&a), UPRIGHT.at(&b));
    let hit = a.cast(&b, Vec3::X).unwrap();
    assert_close(hit.time, 2.2);
    assert_near(hit.normal, Vec3::NEG_X);
    assert_near(hit.point, Vec3::new(2.6, 0.25, 0.0));
    let (entry, exit) = a.toi_and_exit(&b, Vec3::X).unwrap();
    assert_close(entry, 2.2);
    assert_close(exit, 3.8);
    // The same against a post, its top 0.6 up, and the rod lying parallel on a beam along it.
    let post = Segment::new(Vec3::new(3.0, -0.6, 0.0), Vec3::new(3.0, 0.6, 0.0));
    let hit = a.cast(&post.at(&Vec3::ZERO), Vec3::X).unwrap();
    assert_close(hit.time, 2.6);
    assert_near(hit.normal, Vec3::NEG_X);
    assert_near(hit.point, Vec3::new(3.0, 0.0, 0.0));
    let beam = Segment::new(Vec3::new(1.0, 0.0, 1.0), Vec3::new(4.0, 0.0, 4.0));
    let rod_at = Vec3::new(0.0, 2.0, 0.0);
    let hit = ROD
        .at(&rod_at)
        .cast(&beam.at(&Vec3::ZERO), Vec3::NEG_Y)
        .unwrap();
    assert_close(hit.time, 1.75);
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(1.0, 0.0, 1.0));
}

#[test]
fn a_rod_across_a_beam_parts_from_it_as_it_moves() {
    let beam = beam();
    let beam = beam.at(&Vec3::ZERO);
    // Over the beam's segment by 0.1, 0.15 in: out by the shortest move, up, whichever way it
    // moves, as `penetrates` has it.
    let rod_at = Vec3::new(0.2, 0.1, 0.1);
    let rod = ROD.at(&rod_at);
    assert_near(rod.penetrates(&beam).unwrap(), Vec3::new(0.0, 0.15, 0.0));
    for vel in [Vec3::NEG_Y, Vec3::Y, Vec3::X, Vec3::new(0.3, -1.0, 2.0)] {
        let hit = rod.cast(&beam, vel).unwrap();
        assert_eq!(hit.time, 0.0);
        assert_near(hit.normal, Vec3::Y);
        assert_near(hit.point, Vec3::new(0.1, 0.0, 0.0));
        assert_eq!(rod.toi(&beam, vel), Some(0.0));
    }
    // Moving up, it is out of it after 0.15.
    let (entry, exit) = rod.toi_and_exit(&beam, Vec3::Y).unwrap();
    assert_eq!(entry, 0.0);
    assert_close(exit, 0.15);
    // 0.3 above it, and moving away, it never touches it.
    let apart_at = Vec3::new(0.2, 0.3, 0.1);
    let apart = ROD.at(&apart_at);
    assert_eq!(apart.toi(&beam, Vec3::Y), None);
    assert_close(apart.toi(&beam, Vec3::NEG_Y).unwrap(), 0.05);
}

#[test]
fn a_capsule_of_one_point_is_a_ball() {
    let pill = Capsule::new(Vec3::ZERO, Vec3::ZERO, 0.5);
    let ball = Ball::new(0.5);
    let wall = Box3d::new(Vec3::new(0.5, 3.0, 3.0));
    let at = Transform3d::from_translation(Vec3::new(3.0, 1.0, 0.0))
        .with_rotation(Quat::from_rotation_y(0.3));
    for vel in [Vec3::X, Vec3::new(2.0, 1.0, 0.5), Vec3::new(1.0, -3.0, 2.0)] {
        let from = Vec3::new(0.0, 0.5, 0.0);
        assert_eq!(
            pill.at(&from).cast(&wall.at(&at), vel),
            ball.at(&from).cast(&wall.at(&at), vel)
        );
        assert_eq!(
            pill.at(&from).toi_and_exit(&wall.at(&at), vel),
            ball.at(&from).toi_and_exit(&wall.at(&at), vel)
        );
    }
}

#[test]
fn scaled_and_mirrored() {
    // Scaled by 2, it is 6 long and 2 wide.
    let twice = ScaleTranslate3d::new(Vec3::ZERO, 2.0);
    let from_at = Vec3::new(0.0, -3.0, 0.0);
    let from = Point.at(&from_at);
    assert_eq!(from.toi(&LYING.at(&twice), Vec3::Y), Some(2.0));
    // Its ends from x = 1 to 2, mirrored: from x = -1 to -2.
    let capsule = Capsule::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0), 0.5);
    let mirrored = ScaleTranslate3d::new(Vec3::ZERO, -1.0);
    let toi = Point
        .at(&Vec3::ZERO)
        .toi(&capsule.at(&mirrored), Vec3::NEG_X);
    assert_eq!(toi, Some(0.5));
    // A cylinder of radius 0.5 and length 2, and a ball of the same radius.
    let volume = std::f32::consts::PI * (0.25 * 2.0 + 0.5f32.powi(3) * 4.0 / 3.0);
    assert_close(LYING.volume(), volume);
}
