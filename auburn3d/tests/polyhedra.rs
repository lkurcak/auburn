//! A polyhedron against a ball and a capsule, worked out by hand, a box as a polyhedron against
//! the box, the randomized suite's casts whose contact point was off the shapes, and casts from
//! far away.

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

/// Where `a`, moving at `vel`, first touches `b`, as `cast` has it: at a point within 1e-4 of both,
/// by a ball of that radius there, which overlaps each.
#[track_caller]
fn touches_on_both<S1: Shape, S2: Shape>(
    a: &S1,
    at: Transform3d,
    b: &S2,
    b_at: Transform3d,
    vel: Vec3,
    time: f32,
) {
    let hit = a.at(&at).cast(&b.at(&b_at), vel).unwrap();
    assert!((hit.time - time).abs() < 1e-6, "{hit:?}");
    let moved = at.with_translation(at.translation + vel * hit.time);
    let ball = Ball::new(1e-4);
    let near = ball.at(&hit.point);
    assert!(near.collides(&a.at(&moved)), "off a: {hit:?}");
    assert!(near.collides(&b.at(&b_at)), "off b: {hit:?}");
}

/// The slab across the cross product of the box's edge along z and the polyhedron's edge is the last
/// the box enters, by a rounding, where the box's edge along x meets the polyhedron's, beside the
/// corner of the two. That edge runs at 8.8e-4 rad to the plane across the slab's normal, so the
/// edges cross 1.4e-4 past the corner, and the point was the middle of the two, 0.81 outside the
/// box.
#[test]
fn a_box_whose_corner_meets_an_edge_nearly_along_its_face() {
    let a = Box3d::new(Vec3::new(1.3061653, 0.94949937, 1.0309426));
    let at = Transform3d::from_translation(Vec3::new(0.9114251, -2.624297, 0.0033640862))
        .with_scale(1.3423436);
    let b = Poly3d::new([
        Vec3::new(-0.39990526, -0.60893565, 0.16287035),
        Vec3::new(-0.23013222, -0.95342636, -0.4998062),
        Vec3::new(1.5592408, -0.95499873, -1.5914519),
        Vec3::new(-1.1442654, 0.81360227, 1.0557585),
    ]);
    let b_at = Transform3d::from_translation(Vec3::new(2.594296, 1.3395877, 0.43551564))
        .with_scale(2.6344318);
    let vel = Vec3::new(1.2753928, 4.1514945, 1.2540207);
    touches_on_both(&a, at, &b, b_at, vel, 0.042_623_5);
}

/// The slab across the face is the last the thin prism enters, by a rounding, where the prism's long
/// edge meets the face's edge. The long edge runs nearly along the face, so its corner, all of the
/// prism that faces the face, is 3.4e-2 past it, and the point was the corner.
#[test]
fn a_prism_whose_long_edge_meets_a_face_s_edge() {
    let a = Poly3d::new([
        Vec3::new(1.5812123, -0.7725292, -2.269607),
        Vec3::new(1.5812123, -0.7725292, 3.329926),
        Vec3::new(2.131936, -0.08781397, -2.269607),
        Vec3::new(2.131936, -0.08781397, 3.329926),
        Vec3::new(2.1384013, -0.07057524, -2.269607),
        Vec3::new(2.1384013, -0.07057524, 3.329926),
        Vec3::new(1.520016, -0.8159068, -2.269607),
        Vec3::new(1.520016, -0.8159068, 3.329926),
    ]);
    let at =
        Transform3d::from_translation(Vec3::new(1.337637, 1.8210378, -2.0902114)).with_rotation(
            Quat::from_xyzw(-0.7610861, 0.33416766, -0.30308878, -0.46606538),
        );
    let b = Poly3d::new([
        Vec3::new(-0.6358032, -0.782934, -2.544802),
        Vec3::new(-0.6358032, -0.782934, 2.2974603),
        Vec3::new(-2.3722696, -0.37214184, -2.544802),
        Vec3::new(-2.3722696, -0.37214184, 2.2974603),
        Vec3::new(2.718038, 0.5865247, -2.544802),
        Vec3::new(2.718038, 0.5865247, 2.2974603),
        Vec3::new(2.730525, -0.0072319806, -2.544802),
        Vec3::new(2.730525, -0.0072319806, 2.2974603),
        Vec3::new(-2.5273714, 0.8495596, -2.544802),
        Vec3::new(-2.5273714, 0.8495596, 2.2974603),
    ]);
    let b_at =
        Transform3d::from_translation(Vec3::new(-0.15884757, -2.902079, 2.7929673)).with_rotation(
            Quat::from_xyzw(0.6888889, -0.46926415, -0.5518497, 0.02617137),
        );
    let vel = Vec3::new(-2.0837212, -6.1491995, 5.8632946);
    touches_on_both(&a, at, &b, b_at, vel, 0.64565856);
}

/// As above, the other way round: the corner of `b` that faces `a`'s face is 3.2e-3 past it.
#[test]
fn a_wedge_s_face_meets_an_edge_whose_corner_is_past_it() {
    let a = Poly3d::new([
        Vec3::new(-1.1584378, -2.3061228, -0.956859),
        Vec3::new(-1.1584378, -2.3061228, 0.9836861),
        Vec3::new(1.3100122, -2.3061228, -0.956859),
        Vec3::new(1.3100122, -2.3061228, 0.9836861),
        Vec3::new(1.3100122, 2.5375257, -0.956859),
        Vec3::new(1.3100122, 2.5375257, 0.9836861),
    ]);
    let at = Transform3d::from_translation(Vec3::new(-0.06699014, -2.126071, 1.1801567))
        .with_rotation(Quat::from_xyzw(
            0.71555763, 0.12297065, 0.33073556, 0.6028844,
        ))
        .with_scale(1.9995427);
    let b = Poly3d::new([
        Vec3::new(0.45157993, 0.4865765, -0.50706095),
        Vec3::new(1.6327195, 1.0997688, 0.3634461),
        Vec3::new(0.018098027, -0.5324534, -0.16313073),
        Vec3::new(-0.0049474835, -0.8967358, -0.9211916),
        Vec3::new(1.7832274, 2.5023513, 0.6116063),
        Vec3::new(0.81597656, -0.37651742, -0.26425725),
    ]);
    let b_at = Transform3d::from_translation(Vec3::new(0.8426328, 2.4138184, -2.1736414))
        .with_rotation(Quat::from_xyzw(
            0.6319144,
            -0.30282128,
            0.47577155,
            0.5316248,
        ))
        .with_scale(1.150674);
    let vel = Vec3::new(0.0, 8.5432205, 0.0);
    touches_on_both(&a, at, &b, b_at, vel, 0.12397754);
}

/// As [`touches_on_both`], and across its normal: once `a` has moved to where they touch, they are
/// apart along it by no less than -1e-5, as no plane across it keeps them apart otherwise.
#[track_caller]
fn touches_across_its_normal<S1: Shape, S2: Shape>(
    a: &S1,
    at: Transform3d,
    b: &S2,
    b_at: Transform3d,
    vel: Vec3,
    time: f32,
) {
    touches_on_both(a, at, b, b_at, vel, time);
    let hit = a.at(&at).cast(&b.at(&b_at), vel).unwrap();
    let moved = at.with_translation(at.translation + vel * hit.time);
    let n = hit.normal;
    let apart = a.at(&moved).support(-n).dot(n) - b.at(&b_at).support(n).dot(n);
    assert!(apart > -1e-5, "apart by {apart:e}: {hit:?}");
}

/// The capsule's side touches the polyhedron's edge, which it lies nearly along, beside its end.
/// Its end touches it a rounding later, with a normal turned by about the square root of that,
/// and rounding put it first: the plane across its normal, 7e-4 rad off, cut 2.4e-3 into them.
#[test]
fn a_capsule_s_side_touches_an_edge_it_lies_nearly_along() {
    let a = Capsule::new(
        Vec3::new(-0.30123574, -2.0396812, 0.46512204),
        Vec3::new(1.0174091, 1.0910861, 0.7065448),
        0.40064844,
    );
    let at = Transform3d::from_translation(Vec3::new(-2.2888331, -1.8101209, 2.2762775));
    let b = Poly3d::new([
        Vec3::new(-0.5956774, -0.174429, 2.303681),
        Vec3::new(-0.9375595, 0.45568958, 3.193246),
        Vec3::new(0.89215326, -1.5361912, -2.6246629),
        Vec3::new(2.293621, -0.4245802, -2.253165),
        Vec3::new(-0.5580956, 0.5789838, 3.4027033),
    ]);
    let b_at = Transform3d::from_translation(Vec3::new(-0.9996958, 1.061029, -0.39354753));
    let vel = Vec3::new(2.6549864, 5.5166626, -4.445352);
    touches_across_its_normal(&a, at, &b, b_at, vel, 0.3444202);
}

/// As above, with the polyhedron moving, and its corner touching the capsule's side a rounding
/// before its edge does: the plane across the normal, 1e-3 rad off, cut 3.7e-3 into them.
#[test]
fn a_capsule_s_side_touches_an_edge_beside_its_corner() {
    let a = Poly3d::new([
        Vec3::new(-2.7708418, -0.8424357, -1.4465971),
        Vec3::new(-2.6264095, 0.3656883, 2.4333153),
        Vec3::new(2.2739227, -2.8611453, 1.9940535),
        Vec3::new(3.274231, -2.688458, 0.19820458),
    ]);
    let at = Transform3d::from_translation(Vec3::new(-2.436528, -0.24554539, 1.7973671))
        .with_scale(0.7974647);
    let b = Capsule::new(
        Vec3::new(1.4087344, -0.0903953, 1.1086886),
        Vec3::new(-0.5125679, -1.0224192, -0.5459567),
        0.27159882,
    );
    let b_at = Transform3d::from_translation(Vec3::new(0.6408241, -0.7504406, 1.012949))
        .with_scale(1.613378);
    let vel = Vec3::new(0.0, 0.0, -3.3179939);
    touches_across_its_normal(&a, at, &b, b_at, vel, 0.3154108);
}

/// The polyhedron is a sliver, two of whose faces meet at an edge at 0.047 rad, and the capsule
/// comes down onto that edge across one of them. Moved back across that face's slab, widened by a
/// rounding, its segment met it past the edge, by the rounding over the angle, and the point was
/// 3.3e-3 outside the polyhedron.
#[test]
fn a_capsule_comes_down_onto_a_sliver_s_sharp_edge() {
    let a = Poly3d::new([
        Vec3::new(2.611186, -1.4636726, -2.0194142),
        Vec3::new(2.7057157, -1.322917, -2.0577917),
        Vec3::new(2.0424733, -2.7920566, 0.6245706),
        Vec3::new(-2.6266146, 1.9849639, -1.6361951),
    ]);
    let at = Transform3d::from_translation(Vec3::new(-2.059448, -2.352017, 2.18498))
        .with_rotation(Quat::from_xyzw(
            0.23051892, -0.6375029, 0.20702833, -0.7054009,
        ))
        .with_scale(2.3331256);
    let b = Capsule::new(
        Vec3::new(1.2445601, 0.55718505, 0.060408056),
        Vec3::new(-1.7777094, 0.55718505, 0.060408056),
        1.4420624,
    );
    let b_at = Transform3d::from_translation(Vec3::new(-0.8406706, 0.48997307, -2.0875626))
        .with_rotation(Quat::from_xyzw(
            0.46380195, -0.5455541, 0.09703892, -0.6912611,
        ))
        .with_scale(2.6367881);
    let vel = Vec3::new(3.3886368, 7.445967, -9.869115);
    touches_across_its_normal(&a, at, &b, b_at, vel, 0.09787343);
}

/// A cube 2 wide, as a polyhedron.
fn cube() -> Poly3d {
    let corners: Vec<Vec3> = (0..8)
        .map(|i| {
            let side = |bit: usize| if i & bit == 0 { -1.0 } else { 1.0 };
            Vec3::new(side(1), side(2), side(4))
        })
        .collect();
    Poly3d::new(corners)
}

/// A ball's and a capsule's casts straight at a face hit it however far away they start: the
/// path enters that face's slab last, where the center, moved back by the radius, is in the
/// face's plane, within a rounding of how far it came. Within one of the cube's size alone, a
/// ball from 1000 away never hit it.
#[test]
fn a_ball_and_a_capsule_hit_a_face_from_far_away() {
    let turn = Quat::from_rotation_z(0.3);
    let (cube, turned) = (cube(), Transform3d::from_rotation(turn));
    let cube = cube.at(&turned);
    let normal = turn * Vec3::Y;
    // Over the face, off its middle.
    let over = turn * Vec3::new(0.3, 0.0, 0.2);
    // Upright, so that its lower end reaches the face first, 0.5 cos 0.3 below its center.
    let upright = Capsule::new(Vec3::new(0.0, -0.5, 0.0), Vec3::new(0.0, 0.5, 0.0), 0.25);
    let lower = 0.5 * 0.3f32.cos();
    for far in [10.0f32, 100.0, 1e3, 1e4, 1e5] {
        let from = normal * far + over;
        // A rounding of where it starts.
        let slack = 1e-5 + 8.0 * f32::EPSILON * far;
        let ball = BALL.at(&from);
        let hit = ball.cast(&cube, -normal).expect("the ball hits the face");
        assert!((hit.time - (far - 1.25)).abs() <= slack, "{far}: {hit:?}");
        assert!((hit.normal - normal).length() < 1e-5, "{far}: {hit:?}");
        assert!(
            (hit.point - (normal + over)).length() <= slack,
            "{far}: {hit:?}"
        );
        assert_eq!(ball.toi(&cube, -normal), Some(hit.time));
        // And leaves it by the face across from that one.
        let (entry, exit) = ball.toi_and_exit(&cube, -normal).unwrap();
        assert_eq!(entry, hit.time);
        assert!((exit - (far + 1.25)).abs() <= slack, "{far}: {exit}");
        // A capsule along the face touches it all along, about its middle.
        let hit = ALONG_Z.at(&from).cast(&cube, -normal);
        let hit = hit.expect("the capsule hits the face");
        assert!((hit.time - (far - 1.25)).abs() <= slack, "{far}: {hit:?}");
        assert!((hit.normal - normal).length() < 1e-5, "{far}: {hit:?}");
        assert!(
            (hit.point - (normal + over)).length() <= slack,
            "{far}: {hit:?}"
        );
        // An upright one, by its lower end.
        let body = upright.at(&from);
        let hit = body.cast(&cube, -normal);
        let hit = hit.expect("the upright capsule hits the face");
        assert!(
            (hit.time - (far - 1.25 - lower)).abs() <= slack,
            "{far}: {hit:?}"
        );
        assert!((hit.normal - normal).length() < 1e-5, "{far}: {hit:?}");
        let (entry, exit) = body.toi_and_exit(&cube, -normal).unwrap();
        assert_eq!(entry, hit.time);
        assert!(
            (exit - (far + 1.25 + lower)).abs() <= slack,
            "{far}: {exit}"
        );
    }
}

/// From so far that a rounding of where they are is longer than the two, a ball and a capsule are in the cube
/// wherever their way brings them near it: they hit it then, not now.
#[test]
fn a_ball_and_a_capsule_from_past_a_rounding_hit_a_cube_when_they_get_there() {
    let (cube, turned) = (
        cube(),
        Transform3d::from_rotation(Quat::from_rotation_z(0.3)),
    );
    for far in [1e8f32, 1e9] {
        let from = Vec3::X * far;
        let b = cube.at(&turned);
        let [ball, capsule] = [
            BALL.at(&from).cast(&b, -Vec3::X),
            ALONG_Z.at(&from).cast(&b, -Vec3::X),
        ];
        for hit in [ball, capsule] {
            let hit = hit.expect("it goes straight at the cube");
            assert!(
                (hit.time - far).abs() <= 2.0 * f32::EPSILON * far,
                "{far}: {hit:?}"
            );
            assert!(
                hit.normal.is_normalized() && hit.point.length() < 2.0,
                "{far}: {hit:?}"
            );
        }
    }
}

/// Where `a`, at `at`, moving at `vel`, first touches `b`, as `cast` has it, and when: as from
/// nearby, `ahead` later, on the same line, worked out in `f64`, within 8 roundings of how far it
/// came, and along the same normal.
#[track_caller]
fn hits_as_from_nearby<S1: Shape, S2: Shape>(
    a: &S1,
    at: Transform3d,
    b: &S2,
    b_at: Transform3d,
    vel: Vec3,
    ahead: f64,
) {
    let wide = |v: Vec3| [v.x, v.y, v.z].map(f64::from);
    let (from, v) = (wide(at.translation), wide(vel));
    let near = Vec3::new(
        (from[0] + v[0] * ahead) as f32,
        (from[1] + v[1] * ahead) as f32,
        (from[2] + v[2] * ahead) as f32,
    );
    let b = b.at(&b_at);
    let far = a.at(&at).cast(&b, vel).expect("it hits from far away");
    let near = (a.at(&at.with_translation(near)).cast(&b, vel)).expect("it hits from nearby");
    let speed = f64::from(vel.length());
    let off = (f64::from(far.time) - (ahead + f64::from(near.time))) * speed;
    let came = f64::from(far.time) * speed;
    let roundings = off / (came * f64::from(f32::EPSILON));
    assert!(
        roundings.abs() <= 8.0,
        "{roundings:.1} roundings: {far:?}, {near:?}"
    );
    assert!(
        (far.normal - near.normal).length() < 1e-2,
        "{far:?}, {near:?}"
    );
}

/// From 1e4 away, rounding has the ball's center enter last the slab of a face nearly in the plane
/// of the one it is over, 1.2e-3 rad apart, and the center, moved back across that face by the
/// radius, is past their edge, outside the other face's slab. So the cast went on to the edges and
/// corners, and reached an edge 0.21 late, where the polyhedron was 0.17 deep in the ball.
#[test]
fn a_ball_hits_a_face_nearly_in_the_plane_of_another_from_far_away() {
    let poly = Poly3d::new(vec![
        Vec3::new(-0.021961411, 0.7342115, -0.7646482),
        Vec3::new(0.839857, 0.18181959, 0.5519074),
        Vec3::new(0.547395, 1.3249367, 0.03236945),
        Vec3::new(-0.0029695302, -0.1385497, -0.8216438),
        Vec3::new(-0.5193162, 0.95136595, -0.31434923),
        Vec3::new(0.5225443, 0.39061874, 1.1304575),
        Vec3::new(0.25844112, -1.001353, -0.3641922),
        Vec3::new(-0.3, -0.0, -0.0),
        Vec3::new(0.0, 0.0, 0.3),
    ]);
    let ball = Ball::new(0.33088297);
    let ball_at = Transform3d::from_translation(Vec3::new(0.52339554, -1.8716097, 4.172843));
    let from = Transform3d::from_translation(Vec3::new(-9875.501, -1571.3522, -25.488182));
    let vel = Vec3::new(0.9876025, 0.15694806, 0.0029661027);
    hits_as_from_nearby(&poly, from, &ball, ball_at, vel, 9996.0);
}

/// From 1e5 away, the core counted as on the face whose slab it enters last where, moved back by
/// the radius, it was within 16 roundings of how far it came of the face's plane, 0.18: part of
/// the capsule's tilted segment was that near the plane, and over the face, where the part in the
/// plane is past the face's edge. The cast hit 0.26 early, before the capsule touches the edge.
#[test]
fn a_capsule_hits_an_edge_beside_a_face_from_far_away() {
    let capsule = Capsule::new(
        Vec3::new(-0.66467804, -1.173705, 0.3101484),
        Vec3::new(0.66467804, 1.173705, -0.3101484),
        0.11713828,
    );
    let capsule_at = Transform3d::from_rotation(Quat::from_xyzw(
        0.036463637,
        0.2714384,
        -0.265838,
        -0.9242953,
    ))
    .with_translation(Vec3::new(41425.18, -67754.92, 60763.664));
    let poly = Poly3d::new(vec![
        Vec3::new(0.40729913, -1.1366475, -0.43563965),
        Vec3::new(0.32497782, -1.1500322, 0.7328317),
        Vec3::new(-0.20805469, -0.6027753, 0.109635636),
        Vec3::new(-0.37347046, -0.34807557, 0.49950862),
        Vec3::new(0.7218006, 0.25010145, 0.56646466),
        Vec3::new(0.6382551, -0.034009084, 0.15741235),
        Vec3::new(-0.3, -0.0, -0.0),
        Vec3::new(0.0, 0.3, 0.0),
        Vec3::new(-0.0, -0.0, -0.3),
    ]);
    let poly_at = Transform3d::from_rotation(Quat::from_xyzw(
        0.9355671, 0.13147952, 0.2237102, 0.23954374,
    ))
    .with_translation(Vec3::new(-3.7295735, 2.4390545, -2.9914384));
    let vel = Vec3::new(-0.41428912, 0.67757356, -0.60766655);
    hits_as_from_nearby(&capsule, capsule_at, &poly, poly_at, vel, 99996.0);
}

/// A prism whose two long sides are parallel within 1e-6 rad: each one's slab's far side is the
/// other's face but for that, and there it is no face, only a corner. Leaving the slab of the side
/// it came in by first, by rounding, a capsule's segment was 1.6e-6 past the face it leaves by, and
/// left while still 0.049 into the prism, from 100 away. From nearby, rounding had it leave the
/// face's slab first.
#[test]
fn a_capsule_leaves_a_prism_whose_sides_are_nearly_parallel() {
    let prism = Poly3d::new(vec![
        Vec3::new(-0.2021293, 1.8374608, -0.98165023),
        Vec3::new(-0.2021293, 1.8374608, 1.0931269),
        Vec3::new(1.0909659, 1.0440252, -0.98165023),
        Vec3::new(1.0909659, 1.0440252, 1.0931269),
        Vec3::new(-0.19540077, -2.312269, -0.98165023),
        Vec3::new(-0.19540077, -2.312269, 1.0931269),
        Vec3::new(1.0950629, -1.4842675, -0.98165023),
        Vec3::new(1.0950629, -1.4842675, 1.0931269),
    ]);
    let capsule = Capsule::new(
        Vec3::new(-2.0867016, -0.3821833, -0.49887374),
        Vec3::new(1.6632905, 0.5111213, 0.24922189),
        1.486185,
    );
    let capsule_at = Vec3::new(2.5132995, 0.70687914, -0.69997716);
    let capsule = capsule.at(&capsule_at);
    let vel = Vec3::new(-8.258198, -0.30015913, -2.153315);
    let from = Vec3::new(98.55926, 4.515021, 24.335115);
    // From nearby, it enters at 0.3248726 and leaves at 1.2954415.
    let ahead = 10.9;
    for (at, later) in [(from, 0.0), (from + vel * ahead, ahead)] {
        let prism = prism.at(&at);
        let (entry, exit) = prism.toi_and_exit(&capsule, vel).expect("it gets through");
        let (back_entry, back_exit) = capsule.toi_and_exit(&prism, -vel).expect("it gets through");
        for (got, want) in [(entry, 11.224873), (exit, 12.195441)] {
            assert!(
                (got + later - want).abs() < 1e-5,
                "{got} + {later}, not {want}"
            );
        }
        assert_eq!((entry, exit), (back_entry, back_exit));
    }
}

/// An upright walker, 1.8 tall, runs level into a tent's side that leans over it, whose corners
/// were rounded once counted from its middle, so that it is two faces 6e-5 rad apart: moved onto
/// either one's plane, the walker was past the other's by a rounding, touched neither, and went
/// 0.038 into it with no hit. From the city's `FRICTION.md`.
#[test]
fn a_walker_stops_at_a_side_of_two_faces_nearly_in_one_plane() {
    let half = 1.8_f32 / 2.0 - 0.3;
    let walker = Capsule::new(Vec3::NEG_Y * half, Vec3::Y * half, 0.3);
    let side = [
        (-0.43335903, 0.32496154),
        (0.46664095, -0.27503848),
        (-0.46664107, 0.27503848),
        (0.4333589, -0.32496148),
    ];
    let ends = |(y, z)| [Vec3::new(-1.8, y, z), Vec3::new(1.8, y, z)];
    let side = Poly3d::new(side.into_iter().flat_map(ends).collect::<Vec<_>>());
    let at = Vec3::new(-1.8000488, 0.9354248, 0.32523382);
    let start = Vec3::new(-0.17163098, 0.2532959, -0.08524752);
    let vel = Vec3::new(-3.146783, 0.0, 6.871265);

    let slide = walker
        .at(&start)
        .move_and_slide([side.at(&at)], vel, 1.0 / 60.0);
    assert_eq!(slide.hits().len(), 1);
    let end = start + slide.moved;
    assert!(!walker.at(&end).collides(&side.at(&at)));
}

/// A body goes up into a slab, turned, whose corners were rounded far from its middle: its cast
/// went past the two faces of the slab's side, 9e-5 rad apart, to where it leaves the slab, 0.0461
/// on. From the city's `FRICTION.md`.
#[test]
fn a_capsule_hits_a_side_of_two_faces_nearly_in_one_plane() {
    let end = Vec3::new(0.07457134, 0.34196362, -2.0861623e-7);
    let body = Capsule::new(-end, end, 0.3);
    let slab = [
        (-1.8570557, 0.7059097),
        (1.9864645, -0.21683502),
        (-1.9864635, 0.22294617),
        (1.8825083, -0.7059097),
    ];
    let ends = |(x, y)| [Vec3::new(x, y, -3.6999998), Vec3::new(x, y, 3.7000003)];
    let slab = Poly3d::new(slab.into_iter().flat_map(ends).collect::<Vec<_>>());
    let at = Vec3::new(-17.683767, -73.633316, -5.3);
    let start = Vec3::new(-16.228838, -74.91294, -8.4987545);
    let vel = Vec3::new(1.6477016, 2.5310564, 0.0);

    let hit = body.at(&start).cast(&slab.at(&at), vel).unwrap();
    assert!((hit.time - 0.0027255).abs() < 1e-5, "{hit:?}");
    assert!(
        (hit.normal - Vec3::new(-0.23344, -0.97237, 0.0)).length() < 1e-3,
        "{hit:?}"
    );
}
