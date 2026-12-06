//! A polyhedron against a ball and a capsule, worked out by hand, and a box as a polyhedron against
//! the box.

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

#[test]
fn a_ball_falls_onto_the_slope_and_through_the_floor() {
    let ramp = ramp();
    let ramp = ramp.at(&Vec3::ZERO);
    // From 1 above the slope's middle, straight down at 1 a second: it touches the slope once its
    // center is 0.25 from its plane, along the normal, which is 2 / √5 of the way down.
    let on = Vec3::new(0.0, 0.5, 0.0);
    let at = on + Vec3::Y;
    let ball = BALL.at(&at);
    let time = 1.0 - 0.25 * 5f32.sqrt() / 2.0;
    let hit = ball.cast(&ramp, Vec3::NEG_Y).unwrap();
    assert!((hit.time - time).abs() < 1e-6, "{hit:?}");
    assert_near(hit.normal, slope());
    assert_near(hit.point, at - time * Vec3::Y - 0.25 * slope());
    assert_eq!(ball.toi(&ramp, Vec3::NEG_Y), Some(hit.time));
    // It comes out under the floor once its center is 0.25 below it.
    let (entry, exit) = ball.toi_and_exit(&ramp, Vec3::NEG_Y).unwrap();
    assert_eq!(entry, hit.time);
    assert!((exit - 1.75).abs() < 1e-6, "{exit}");
    // Moving up and away, it never touches it.
    assert_eq!(ball.cast(&ramp, Vec3::Y), None);
}

#[test]
fn a_ball_falls_onto_the_top_edge_beside_the_back() {
    let ramp = ramp();
    let ramp = ramp.at(&Vec3::ZERO);
    // 0.1 beyond the back, falling: it is in the slab over the ramp's floor once its center is
    // 0.25 above the top edge, but touches the edge only once that is 0.25 from its center, which
    // is then √(0.25² - 0.1²) above it.
    let at = Vec3::new(1.1, 2.0, 0.0);
    let ball = BALL.at(&at);
    let above = (0.25f32 * 0.25 - 0.1 * 0.1).sqrt();
    let hit = ball.cast(&ramp, Vec3::NEG_Y).unwrap();
    assert!((hit.time - (1.0 - above)).abs() < 1e-6, "{hit:?}");
    assert_near(hit.normal, Vec3::new(0.1, above, 0.0) / 0.25);
    assert_near(hit.point, Vec3::new(1.0, 1.0, 0.0));
    // Down the back, it leaves the edge where it reached it on the way in, and touches the back
    // all the way down: it comes out under the floor.
    let (_, exit) = ball.toi_and_exit(&ramp, Vec3::NEG_Y).unwrap();
    assert!((exit - (2.0 + above)).abs() < 1e-5, "{exit}");
    // 0.3 beyond the back, it falls past.
    let at = Vec3::new(1.3, 2.0, 0.0);
    assert_eq!(BALL.at(&at).toi(&ramp, Vec3::NEG_Y), None);
}

#[test]
fn a_capsule_falls_onto_the_top_edge_along_it_and_across_it() {
    let ramp = ramp();
    let ramp = ramp.at(&Vec3::ZERO);
    // Lying along the edge, over it: it touches it all along once its segment is 0.25 above it.
    let at = Vec3::new(1.0, 2.0, 0.0);
    let capsule = ALONG_Z.at(&at);
    let hit = capsule.cast(&ramp, Vec3::NEG_Y).unwrap();
    assert!((hit.time - 0.75).abs() < 1e-6, "{hit:?}");
    assert_near(hit.normal, Vec3::Y);
    assert!(
        (hit.point - Vec3::new(1.0, 1.0, hit.point.z)).length() < 1e-5 && hit.point.z.abs() <= 0.5,
        "{hit:?}"
    );
    // Across it, its side meets the edge's where they cross, square on to both.
    let across = Transform3d::from_translation(at).with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let capsule = ALONG_Z.at(&across);
    let hit = capsule.cast(&ramp, Vec3::NEG_Y).unwrap();
    assert!((hit.time - 0.75).abs() < 1e-6, "{hit:?}");
    assert_near(hit.normal, Vec3::Y);
    assert_near(hit.point, Vec3::new(1.0, 1.0, 0.0));
    // Across it and turned with the slope, half of it over the slope: it lands on it along that
    // half, as the ball lands on it, once its segment is 0.25 from the slope's plane.
    let tilt = Quat::from_rotation_z(0.5f32.atan());
    let with_the_slope = across.with_rotation(tilt * Quat::from_rotation_y(FRAC_PI_2));
    let capsule = ALONG_Z.at(&with_the_slope);
    let hit = capsule.cast(&ramp, Vec3::NEG_Y).unwrap();
    assert!(
        (hit.time - (1.0 - 0.25 * 5f32.sqrt() / 2.0)).abs() < 1e-6,
        "{hit:?}"
    );
    assert_near(hit.normal, slope());
    assert!(
        hit.point.x >= 1.0 - 0.5 / 1.25f32.sqrt() - 1e-5 && hit.point.x <= 1.0 + 1e-5,
        "{hit:?}"
    );
    assert!(
        (hit.point.y - (hit.point.x + 1.0) / 2.0).abs() < 1e-5,
        "{hit:?}"
    );
}

/// A box as a polyhedron, its corners, against the box: a ball's casts are the formula's, and a
/// capsule's those of its exact pair with the box, turned or not, over many paths.
#[test]
fn a_ball_and_a_capsule_cast_against_a_box_as_a_polyhedron_as_against_the_box() {
    let cube = Box3d::new(Vec3::new(1.0, 0.5, 0.75));
    let poly = Poly3d::from(cube);
    let capsule = Capsule::new(Vec3::new(-0.3, -0.4, 0.1), Vec3::new(0.2, 0.5, -0.2), 0.3);
    let mut seed = 0x2545f4914f6cdd1du64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    };
    let mut v = move |scale: f32| Vec3::new(next(), next(), next()) * scale;
    let close = |got: Option<f32>, want: Option<f32>| match (got, want) {
        (Some(got), Some(want)) => (got - want).abs() <= 1e-4 * (1.0 + want),
        (None, None) => true,
        _ => false,
    };
    for i in 0..2000 {
        let turn = if i % 2 == 0 {
            Quat::IDENTITY
        } else {
            Quat::from_axis_angle(v(1.0).normalize_or(Vec3::X), 3.0 * v(1.0).x)
        };
        let box_at = Transform3d::from_translation(v(3.0)).with_rotation(turn);
        let at = Transform3d::from_translation(box_at.translation + v(3.0)).with_rotation(
            Quat::from_axis_angle(v(1.0).normalize_or(Vec3::Y), 3.0 * v(1.0).x),
        );
        let vel = v(4.0);
        let (by_box, by_poly) = (cube.at(&box_at), poly.at(&box_at));
        for (name, shape) in [
            ("ball", Shape3d::Ball(BALL)),
            ("capsule", Shape3d::Capsule(capsule)),
        ] {
            let moving = shape.at(&at);
            let (want, got) = (moving.toi(&by_box, vel), moving.toi(&by_poly, vel));
            assert!(close(got, want), "{name} {i} toi: {got:?}, want {want:?}");
            let want = moving.toi_and_exit(&by_box, vel);
            let got = moving.toi_and_exit(&by_poly, vel);
            assert!(
                close(got.map(|s| s.0), want.map(|s| s.0))
                    && close(got.map(|s| s.1), want.map(|s| s.1)),
                "{name} {i} toi_and_exit: {got:?}, want {want:?}"
            );
            let (want, got) = (moving.cast(&by_box, vel), moving.cast(&by_poly, vel));
            if let (Some(want), Some(got)) = (want, got)
                && want.time > 0.0
            {
                assert!(
                    (got.normal - want.normal).length() < 1e-3,
                    "{name} {i} cast: {got:?}, want {want:?}"
                );
            }
        }
    }
}
