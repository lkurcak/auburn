//! Segments against the other shapes, and rays against segments, worked out by hand.

use auburn3d::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2};

/// A pole from (2, -1, 0) to (2, 1, 0), where it is in the world.
const POLE: Segment = Segment::new(Vec3::new(2.0, -1.0, 0.0), Vec3::new(2.0, 1.0, 0.0));

#[track_caller]
fn assert_near(got: Vec3, want: Vec3) {
    assert!((got - want).length() < 1e-4, "got {got:?}, want {want:?}");
}

#[test]
fn a_ray_hits_a_pole_only_through_it() {
    let pole = POLE.at(&Vec3::ZERO);
    let hit = Point.at(&Vec3::ZERO).cast(&pole, Vec3::X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec3::NEG_X, Vec3::new(2.0, 0.0, 0.0))
    );
    // It crosses it at once.
    let from = Vec3::new(5.0, 0.5, 0.0);
    let toi_and_exit = Point
        .at(&from)
        .toi_and_exit(&pole, Vec3::new(-2.0, 0.0, 0.0));
    assert_eq!(toi_and_exit, Some((1.5, 1.5)));
    // Past it, above or below its end, or behind it, it misses.
    let ray = Point.at(&Vec3::ZERO);
    assert_eq!(
        Point.at(&Vec3::new(0.0, 0.0, 0.01)).toi(&pole, Vec3::X),
        None
    );
    assert_eq!(ray.toi(&pole, Vec3::new(1.0, 0.6, 0.0)), None);
    assert_eq!(ray.toi(&pole, Vec3::NEG_X), None);
    // Level with its end, it touches that.
    let level_with_the_end = Vec3::new(0.0, 1.0, 0.0);
    assert_eq!(Point.at(&level_with_the_end).toi(&pole, Vec3::X), Some(2.0));
}

#[test]
fn a_ray_hits_a_pole_however_fast_it_moves() {
    // The path crossed with the pole would underflow at the slow speed, and overflow at the fast
    // one: the cast goes along the path's direction, and divides by the speed last.
    let from = Vec3::new(0.0, 0.5, 0.0);
    let (pole, ray) = (POLE.at(&Vec3::ZERO), Point.at(&from));
    for speed in [1e-20, 1e20] {
        let toi = ray.toi(&pole, Vec3::new(speed, 0.0, 0.0)).unwrap();
        assert!((toi * speed - 2.0).abs() < 1e-5, "{toi} at {speed}");
    }
}

#[test]
fn a_ray_hits_a_turned_pole_within_rounding() {
    // Along y, turned by a quarter turn about x, it is along z, which rounding leaves a little
    // off: the ray still goes through it.
    let pole = Segment::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let turned = Transform3d::from_translation(Vec3::new(3.0, 0.0, 0.0))
        .with_rotation(Quat::from_rotation_x(FRAC_PI_2));
    let hit = Point
        .at(&Vec3::ZERO)
        .cast(&pole.at(&turned), Vec3::X)
        .unwrap();
    assert!((hit.time - 3.0).abs() < 1e-6, "{hit:?}");
    assert_near(hit.normal, Vec3::NEG_X);
}

#[test]
fn a_point_that_moves_along_a_pole_touches_it_while_it_is_beside_it() {
    let pole = POLE.at(&Vec3::ZERO);
    let below = Vec3::new(2.0, -3.0, 0.0);
    assert_eq!(
        Point.at(&below).toi_and_exit(&pole, Vec3::Y),
        Some((2.0, 4.0))
    );
    let hit = Point.at(&below).cast(&pole, Vec3::Y).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec3::NEG_Y, Vec3::new(2.0, -1.0, 0.0))
    );
    // On it already.
    let on = Vec3::new(2.0, 0.0, 0.0);
    assert!(Point.at(&on).collides(&pole) && pole.collides(&Point.at(&on)));
    assert_eq!(Point.at(&on).penetrates(&pole), Some(Vec3::ZERO));
    assert_eq!(Point.at(&on).toi_and_exit(&pole, Vec3::Y), Some((0.0, 1.0)));
    // Beside it, it isn't on it.
    let beside = Vec3::new(2.0, 0.0, 1e-3);
    assert!(!Point.at(&beside).collides(&pole));
    assert_eq!(Point.at(&beside).toi(&pole, Vec3::Y), None);
}

#[test]
fn a_pole_that_moves_onto_a_point_touches_it_from_its_side() {
    let pole = Segment::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let hit = pole
        .at(&Vec3::new(2.0, 0.0, 0.0))
        .cast(&Point.at(&Vec3::ZERO), Vec3::NEG_X)
        .unwrap();
    // Out of the point, towards the pole.
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec3::X, Vec3::ZERO)
    );
}

#[test]
fn a_rod_sweeps_across_a_pole() {
    let pole = POLE.at(&Vec3::ZERO);
    let rod = Segment::new(Vec3::new(0.0, 0.5, -1.0), Vec3::new(0.0, 0.5, 1.0));
    let rod_at = Vec3::new(5.0, 0.0, 0.0);
    let hit = rod.at(&rod_at).cast(&pole, Vec3::NEG_X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (3.0, Vec3::X, Vec3::new(2.0, 0.5, 0.0))
    );
    assert_eq!(
        rod.at(&rod_at).toi_and_exit(&pole, Vec3::NEG_X),
        Some((3.0, 3.0))
    );
    // Moving the pole the other way instead.
    let toi = pole.toi(&rod.at(&rod_at), Vec3::X);
    assert_eq!(toi, Some(3.0));
    // Above its end, or past the rod's, it misses.
    let above = Vec3::new(5.0, 1.5, 0.0);
    assert_eq!(rod.at(&above).toi(&pole, Vec3::NEG_X), None);
    let past = Vec3::new(5.0, 0.0, 1.5);
    assert_eq!(rod.at(&past).toi(&pole, Vec3::NEG_X), None);
}

#[test]
fn two_poles_that_cross_touch() {
    let a = Segment::new(Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 0.0));
    let b = Segment::new(Vec3::new(-1.0, 1.0, 0.0), Vec3::new(1.0, -1.0, 0.0));
    let b_at = Vec3::new(0.5, 0.0, 0.0);
    let (a, b) = (a.at(&Vec3::ZERO), b.at(&b_at));
    assert!(a.collides(&b) && b.collides(&a));
    // They only touch: no move is needed to part them, and moving `a` along the normal of a
    // cast at rest does.
    assert_eq!(a.penetrates(&b), Some(Vec3::ZERO));
    let hit = a.cast(&b, Vec3::ZERO).unwrap();
    assert_eq!(hit.time, 0.0);
    assert_near(hit.normal.abs(), Vec3::Z);
    assert_near(hit.point, Vec3::new(0.25, 0.25, 0.0));
    let parted = Vec3::new(0.0, 0.0, 1e-3);
    assert!(!a.shape.at(&parted).collides(&b));
}

#[test]
fn a_plank_falls_flat_onto_a_floor() {
    // Parallel, they go through support functions.
    let floor = Segment::new(Vec3::new(-2.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0));
    let plank = Segment::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let plank_at = Vec3::new(0.5, 3.0, 0.0);
    let vel = Vec3::new(0.0, -2.0, 0.0);
    let hit = plank
        .at(&plank_at)
        .cast(&floor.at(&Vec3::ZERO), vel)
        .unwrap();
    assert!((hit.time - 1.5).abs() < 1e-5, "{hit:?}");
    assert_near(hit.normal, Vec3::Y);
    // Where they touch.
    assert!(hit.point.y.abs() < 1e-5 && (-0.5..=1.5).contains(&hit.point.x));
}

#[test]
fn a_rod_hits_another_end_to_end() {
    let floor = Segment::new(Vec3::new(-2.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0));
    let rod = Segment::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let rod_at = Vec3::new(-5.0, 0.0, 0.0);
    let vel = Vec3::new(2.0, 0.0, 0.0);
    let (rod, floor) = (rod.at(&rod_at), floor.at(&Vec3::ZERO));
    let (entry, exit) = rod.toi_and_exit(&floor, vel).unwrap();
    assert!(
        (entry - 1.0).abs() < 1e-5 && (exit - 4.0).abs() < 1e-5,
        "{entry}, {exit}"
    );
    let hit = rod.cast(&floor, vel).unwrap();
    assert_near(hit.normal, Vec3::NEG_X);
    assert_near(hit.point, Vec3::new(-2.0, 0.0, 0.0));
}

#[test]
fn a_crate_slides_into_a_pole() {
    let crate_box = Box3d::cube(1.0);
    let crate_at = Vec3::new(-1.0, 0.0, 0.0);
    let pole = POLE.at(&Vec3::ZERO);
    let hit = crate_box.at(&crate_at).cast(&pole, Vec3::X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec3::NEG_X, Vec3::new(2.0, 0.0, 0.0))
    );
    // The pole, moving the other way, hits the crate's face, in the middle of where they touch.
    let hit = pole.cast(&crate_box.at(&crate_at), Vec3::NEG_X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec3::X, Vec3::new(0.0, 0.0, 0.0))
    );
    // A pole longer than the crate is wide touches it along its face's width.
    let long = Segment::new(Vec3::new(2.0, -3.0, 0.5), Vec3::new(2.0, 2.0, 0.5));
    let hit = long
        .at(&Vec3::ZERO)
        .cast(&crate_box.at(&crate_at), Vec3::NEG_X)
        .unwrap();
    assert_eq!(hit.time, 2.0);
    assert_near(hit.point, Vec3::new(0.0, 0.0, 0.5));
    assert_eq!(
        crate_box.at(&crate_at).toi_and_exit(&pole, Vec3::X),
        Some((2.0, 4.0))
    );
}

#[test]
fn a_crate_touches_a_beam_along_its_edge() {
    // A beam along z, a box of no width, against a crate's edge along z.
    let beam = Segment::new(Vec3::new(1.0, 1.0, -3.0), Vec3::new(1.0, 1.0, 3.0));
    let beam = beam.at(&Vec3::ZERO);
    let cube = Box3d::cube(1.0);
    assert!(cube.at(&Vec3::ZERO).collides(&beam) && beam.collides(&cube.at(&Vec3::ZERO)));
    assert!(!cube.at(&Vec3::new(-0.01, 0.0, 0.0)).collides(&beam));
    // Falling onto it from above, the crate meets it along the crate's width, at its middle.
    let hit = cube
        .at(&Vec3::new(0.5, 3.0, 0.5))
        .cast(&beam, Vec3::NEG_Y)
        .unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.0, Vec3::Y, Vec3::new(1.0, 1.0, 0.5))
    );
    assert_eq!(
        cube.at(&Vec3::new(0.5, 3.0, 0.5)).toi(&beam, Vec3::NEG_Y),
        Some(1.0)
    );
}

#[test]
fn a_pole_through_a_crate_comes_out_the_nearest_way() {
    let cube = Box3d::cube(1.0);
    let crate_box = cube.at(&Vec3::ZERO);
    let pole = Segment::new(Vec3::new(0.5, 0.0, 0.0), Vec3::new(3.0, 0.0, 0.0));
    let pole = pole.at(&Vec3::ZERO);
    assert!(pole.collides(&crate_box) && crate_box.collides(&pole));
    assert_eq!(pole.penetrates(&crate_box), Some(Vec3::new(0.5, 0.0, 0.0)));
    assert_eq!(crate_box.penetrates(&pole), Some(Vec3::new(-0.5, 0.0, 0.0)));
    // Past its corner, it misses it, though it is within the crate along x, y and z: only the
    // cross product of the pole with the crate's edge along z keeps them apart.
    let past = Segment::new(Vec3::new(1.5, 0.0, 0.0), Vec3::new(0.0, 1.5, 0.0));
    let past_at = Vec3::new(0.4, 0.4, 0.0);
    let past = past.at(&past_at);
    assert!(!past.collides(&crate_box));
    assert_eq!(past.penetrates(&crate_box), None);
}

#[test]
fn a_pole_meets_a_turned_crate_on_its_edge() {
    // A cube turned by 45° about z, its vertical edges out to ±√2 along x.
    let turned = Transform3d::from_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let cube = Box3d::cube(1.0);
    let crate_box = cube.at(&turned);
    let pole = Segment::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let near = Vec3::new(-1.4, 0.0, 0.0);
    assert!(pole.at(&near).collides(&crate_box));
    assert!(!pole.at(&Vec3::new(-1.42, 0.0, 0.0)).collides(&crate_box));
    // From x = -3, moving along +x, it meets the edge at x = -√2, where the edge crosses it.
    let hit = pole
        .at(&Vec3::new(-3.0, 0.0, 0.0))
        .cast(&crate_box, Vec3::X)
        .unwrap();
    assert!((hit.time - (3.0 - SQRT_2)).abs() < 1e-5, "{hit:?}");
    assert_near(hit.point, Vec3::new(-SQRT_2, 0.0, 0.0));
    assert!(hit.normal.x < 0.0 && hit.normal.z.abs() < 1e-5, "{hit:?}");
}

#[test]
fn a_ball_against_a_pole() {
    let pole = POLE.at(&Vec3::ZERO);
    let ball = Ball::new(0.5);
    // By its top end, and beside its middle.
    assert!(ball.at(&Vec3::new(1.75, 1.25, 0.0)).collides(&pole));
    assert!(!ball.at(&Vec3::new(2.0, 1.6, 0.0)).collides(&pole));
    let out = ball
        .at(&Vec3::new(1.75, 0.0, 0.0))
        .penetrates(&pole)
        .unwrap();
    assert_near(out, Vec3::new(-0.25, 0.0, 0.0));
    let out = pole
        .penetrates(&ball.at(&Vec3::new(1.75, 0.0, 0.0)))
        .unwrap();
    assert_near(out, Vec3::new(0.25, 0.0, 0.0));
    // Its centre on the pole, it goes out across it.
    let out = ball
        .at(&Vec3::new(2.0, 0.0, 0.0))
        .penetrates(&pole)
        .unwrap();
    assert!((out.length() - 0.5).abs() < 1e-6 && out.y == 0.0, "{out:?}");
    // From the origin, moving along +x, it touches the pole once its centre is at x = 1.5,
    // through support functions.
    let hit = ball.at(&Vec3::ZERO).cast(&pole, Vec3::X).unwrap();
    assert!((hit.time - 1.5).abs() < 1e-4, "{hit:?}");
    assert_near(hit.normal, Vec3::NEG_X);
    assert_near(hit.point, Vec3::new(2.0, 0.0, 0.0));
    // At rest, as `collides` has it.
    let touching_at = Vec3::new(1.5, 0.0, 0.0);
    let touching = ball.at(&touching_at);
    assert!(touching.collides(&pole));
    assert_eq!(touching.toi(&pole, Vec3::ZERO), Some(0.0));
}

#[test]
fn a_segment_is_where_its_transformation_puts_it() {
    let rod = Segment::new(Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0));
    // Turned by a quarter turn about z, it runs along y, from (3, 0, 0) to (3, 2, 0).
    let turned = Transform3d::from_translation(Vec3::new(3.0, 0.0, 0.0))
        .with_rotation(Quat::from_rotation_z(FRAC_PI_2));
    let from = Vec3::new(0.0, 1.5, 0.0);
    let ray = Point.at(&from);
    let toi = ray.toi(&rod.at(&turned), Vec3::X).unwrap();
    assert!((toi - 3.0).abs() < 1e-5, "{toi}");
    // Mirrored, it runs from (3, 0, 0) to (1, 0, 0).
    let mirrored = ScaleTranslate3d::new(Vec3::new(3.0, 0.0, 0.0), -1.0);
    let from = Vec3::new(0.5, 0.0, 0.0);
    let ray = Point.at(&from);
    assert_eq!(
        ray.toi_and_exit(&rod.at(&mirrored), Vec3::X),
        Some((0.5, 2.5))
    );
}

#[test]
fn a_segment_of_one_point_is_that_point() {
    let dot = Segment::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 2.0, 3.0));
    let dot = dot.at(&Vec3::ZERO);
    let at = Vec3::new(1.0, 2.0, 0.0);
    assert_eq!(Point.at(&at).toi(&dot, Vec3::Z), Some(3.0));
    assert!(Point.at(&Vec3::new(1.0, 2.0, 3.0)).collides(&dot));
    assert!(!Point.at(&at).collides(&dot));
    assert!(Ball::new(1.0).at(&Vec3::new(1.0, 2.0, 2.5)).collides(&dot));
}
