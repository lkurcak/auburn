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
    // A slope at 45°, through support functions: its rounded bottom meets it 0.4 out from the
    // point of the slope at x = 0, which its bottom end's center falls onto.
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
