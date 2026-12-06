//! A polyhedron against a ball and a capsule, worked out by hand.

use auburn3d::prelude::*;
use std::f32::consts::{FRAC_PI_2, SQRT_2};

/// A ramp 2 long, 2 wide and 1 high, rising along +x: its floor at y = 0, its slope from x = -1 at
/// its foot to x = 1 at its top edge, along z at y = 1, and its back at x = 1.
fn ramp() -> Poly3d {
    Poly3d::new([
        Vec3::new(-1.0, 0.0, -1.0),
        Vec3::new(1.0, 0.0, -1.0),
        Vec3::new(1.0, 1.0, -1.0),
        Vec3::new(-1.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(1.0, 1.0, 1.0),
    ])
}

/// The normal out of the ramp's slope.
fn slope() -> Vec3 {
    Vec3::new(-1.0, 2.0, 0.0) / 5f32.sqrt()
}

/// A ball of radius 0.25.
const BALL: Ball = Ball::new(0.25);

/// A capsule lying along z, 1 long between its ends' centers, of radius 0.25.
const ALONG_Z: Capsule = Capsule::new(Vec3::new(0.0, 0.0, -0.5), Vec3::new(0.0, 0.0, 0.5), 0.25);

/// Halfway between the normals out of the ramp's slope and its back, as near as it can be to its
/// top edge.
const OVER_THE_EDGE: Vec3 = Vec3::new(1.0 / SQRT_2, 1.0 / SQRT_2, 0.0);

#[track_caller]
fn assert_near(got: Vec3, want: Vec3) {
    assert!((got - want).length() < 1e-5, "got {got:?}, want {want:?}");
}

#[test]
fn a_ball_on_the_slope_goes_out_along_its_normal() {
    let ramp = ramp();
    let ramp = ramp.at(&Vec3::ZERO);
    // 0.2 above the slope's middle, by a radius of 0.25: 0.05 in.
    let on = Vec3::new(0.0, 0.5, 0.0);
    let at = on + 0.2 * slope();
    let ball = BALL.at(&at);
    assert!(ball.collides(&ramp) && ramp.collides(&ball));
    assert_near(ball.penetrates(&ramp).unwrap(), 0.05 * slope());
    assert_near(ramp.penetrates(&ball).unwrap(), -0.05 * slope());
    // At rest, a cast takes `collides`' answer, and parts them by the shortest move, where the
    // ball's center is over.
    assert_eq!(ball.toi(&ramp, Vec3::ZERO), Some(0.0));
    let hit = ball.cast(&ramp, Vec3::ZERO).unwrap();
    assert_eq!(hit.time, 0.0);
    assert_near(hit.normal, slope());
    assert_near(hit.point, on);
    // 0.3 above it, 0.05 apart.
    let at = on + 0.3 * slope();
    let ball = BALL.at(&at);
    assert!(!ball.collides(&ramp) && !ramp.collides(&ball));
    assert_eq!(ball.penetrates(&ramp), None);
    assert_eq!(ball.toi(&ramp, Vec3::ZERO), None);
    assert_eq!(ball.cast(&ramp, Vec3::ZERO), None);
}

#[test]
fn a_ball_over_the_top_edge_goes_out_from_it() {
    let ramp = ramp();
    let ramp = ramp.at(&Vec3::ZERO);
    let edge = Vec3::new(1.0, 1.0, 0.0);
    // 0.2 from the edge: 0.05 in, straight out from it.
    let at = edge + 0.2 * OVER_THE_EDGE;
    let ball = BALL.at(&at);
    assert!(ball.collides(&ramp));
    assert_near(ball.penetrates(&ramp).unwrap(), 0.05 * OVER_THE_EDGE);
    assert_near(ramp.penetrates(&ball).unwrap(), -0.05 * OVER_THE_EDGE);
    let hit = ball.cast(&ramp, Vec3::ZERO).unwrap();
    assert_near(hit.normal, OVER_THE_EDGE);
    assert_near(hit.point, edge);
    // 0.3 from it, apart, though no face's plane parts them by the radius: the ball's center is
    // 0.21 beyond the back's, and 0.09 beyond the slope's.
    let at = edge + 0.3 * OVER_THE_EDGE;
    let ball = BALL.at(&at);
    assert!(!ball.collides(&ramp) && !ramp.collides(&ball));
    assert_eq!(ball.penetrates(&ramp), None);
    assert_eq!(ball.toi_and_exit(&ramp, Vec3::ZERO), None);
}

#[test]
fn a_ball_whose_center_is_in_the_ramp_goes_out_through_the_nearest_face() {
    let ramp = ramp();
    let ramp = ramp.at(&Vec3::ZERO);
    // 0.1 above the floor, 0.5 from the back and 0.58 from the slope: down, by 0.1 and its
    // radius.
    let at = Vec3::new(0.5, 0.1, 0.0);
    let ball = BALL.at(&at);
    assert_near(ball.penetrates(&ramp).unwrap(), Vec3::new(0.0, -0.35, 0.0));
    assert_near(ramp.penetrates(&ball).unwrap(), Vec3::new(0.0, 0.35, 0.0));
    let hit = ball.cast(&ramp, Vec3::ZERO).unwrap();
    assert_near(hit.normal, Vec3::NEG_Y);
    assert_near(hit.point, Vec3::new(0.5, 0.0, 0.0));
    // The ramp at rest against the ball: the ball's side of where they touch, moved by the way
    // out.
    let hit = ramp.cast(&ball, Vec3::ZERO).unwrap();
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(0.5, 0.35, 0.0));
}

#[test]
fn a_capsule_across_the_top_edge() {
    let ramp = ramp();
    let ramp = ramp.at(&Vec3::ZERO);
    let edge = Vec3::new(1.0, 1.0, 0.0);
    // Lying along z, along the edge, 0.2 above it: up by 0.05.
    let at = Vec3::new(1.0, 1.2, 0.0);
    let capsule = ALONG_Z.at(&at);
    assert!(capsule.collides(&ramp));
    assert_near(
        capsule.penetrates(&ramp).unwrap(),
        Vec3::new(0.0, 0.05, 0.0),
    );
    assert_near(
        ramp.penetrates(&capsule).unwrap(),
        Vec3::new(0.0, -0.05, 0.0),
    );
    let hit = capsule.cast(&ramp, Vec3::ZERO).unwrap();
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, edge);
    // Turned a quarter turn about y, lying along x, across the edge: its segment is nearest the
    // ramp where it crosses the edge, 0.2 above it, as the slope is at least 0.22 from it.
    let across = Transform3d::from_translation(at).with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let capsule = ALONG_Z.at(&across);
    assert_near(
        capsule.penetrates(&ramp).unwrap(),
        Vec3::new(0.0, 0.05, 0.0),
    );
    let hit = capsule.cast(&ramp, Vec3::ZERO).unwrap();
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, edge);
    // 0.3 above it, apart.
    let at = Vec3::new(1.0, 1.3, 0.0);
    let capsule = ALONG_Z.at(&at);
    assert!(!capsule.collides(&ramp));
    assert_eq!(capsule.penetrates(&ramp), None);
    assert_eq!(capsule.toi(&ramp, Vec3::ZERO), None);
}

#[test]
fn a_capsule_whose_segment_is_in_the_ramp_goes_out_through_the_nearest_face() {
    let ramp = ramp();
    let ramp = ramp.at(&Vec3::ZERO);
    let at = Vec3::new(0.5, 0.1, 0.0);
    let capsule = ALONG_Z.at(&at);
    assert_near(
        capsule.penetrates(&ramp).unwrap(),
        Vec3::new(0.0, -0.35, 0.0),
    );
    assert_near(
        ramp.penetrates(&capsule).unwrap(),
        Vec3::new(0.0, 0.35, 0.0),
    );
    // Its segment's ends are on the floor once it has moved out by that and back by its radius,
    // so they touch in the middle of them.
    let hit = capsule.cast(&ramp, Vec3::ZERO).unwrap();
    assert_near(hit.normal, Vec3::NEG_Y);
    assert_near(hit.point, Vec3::new(0.5, 0.0, 0.0));
}

#[test]
fn turned_and_scaled_with_the_ramp() {
    // The ball over the top edge, and the ramp, both turned about the origin and scaled by 2, or
    // by -2, which also mirrors: the way out turns with them, and is twice as long.
    let ramp = ramp();
    let at = Vec3::new(1.0, 1.0, 0.0) + 0.2 * OVER_THE_EDGE;
    let turn = Quat::from_axis_angle(Vec3::new(1.0, 2.0, 3.0).normalize(), 0.9);
    for scale in [2.0, -2.0] {
        let by = |p: Vec3| {
            Transform3d::from_translation(scale * (turn * p))
                .with_rotation(turn)
                .with_scale(scale)
        };
        let (ball_at, ramp_at) = (by(at), by(Vec3::ZERO));
        let out = BALL.at(&ball_at).penetrates(&ramp.at(&ramp_at)).unwrap();
        assert_near(out, scale * (turn * (0.05 * OVER_THE_EDGE)));
    }
}
