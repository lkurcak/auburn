//! `cast` hits worked out by hand: when the shapes first touch, the contact's normal, and a
//! point where they touch.

use auburn3d::prelude::*;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_4, SQRT_2};

#[track_caller]
fn assert_near(got: Vec3, want: Vec3) {
    assert!((got - want).length() < 1e-4, "got {got}, want {want}");
}

#[track_caller]
fn assert_hit(hit: Option<CastHit>, time: f32, normal: Vec3, point: Vec3) {
    let hit = hit.expect("a hit");
    assert!((hit.time - time).abs() < 1e-4, "{hit:?}: want time {time}");
    assert_near(hit.normal, normal);
    assert_near(hit.point, point);
}

fn floor() -> Box3d {
    // Its top is at y = 0, when it is at (0, -1, 0).
    Box3d::new(Vec3::new(10.0, 1.0, 10.0))
}

const FLOOR_AT: Vec3 = Vec3::new(0.0, -1.0, 0.0);

/// Turned by `angle` about `axis`, at `at`.
fn turned(at: Vec3, axis: Vec3, angle: f32) -> Transform3d {
    Transform3d::from_translation(at).with_rotation(Quat::from_axis_angle(axis, angle))
}

/// A box of half size `half` with only a support function, so that its casts go through the
/// support functions.
struct Crate(Vec3);

impl Shape for Crate {
    fn support(&self, dir: Vec3) -> Vec3 {
        self.0.copysign(dir)
    }
}

/// Balls against boxes, which have exact formulas.
mod balls_and_boxes {
    use super::*;

    #[test]
    fn ball_meets_a_face() {
        let (ball, wall) = (Ball::new(1.0), Box3d::new(Vec3::new(1.0, 5.0, 5.0)));
        let hit = ball.at(&Vec3::ZERO).cast(
            &wall.at(&Vec3::new(4.0, 0.0, 0.0)),
            Vec3::new(2.0, 1.0, 0.0),
        );
        assert_eq!(
            hit,
            Some(CastHit {
                time: 1.0,
                normal: Vec3::NEG_X,
                point: Vec3::new(3.0, 1.0, 0.0),
            })
        );
    }

    #[test]
    fn ball_meets_an_edge() {
        // The cube's edge at x = 2, y = 0.5 is half a unit off the ball's path, which meets it
        // after 2 - √0.75, centered at (2 - √0.75, 0, 0).
        let (ball, cube) = (Ball::new(1.0), Box3d::cube(1.0));
        let hit = ball.at(&Vec3::ZERO).cast(
            &cube.at(&Vec3::new(3.0, 1.5, 0.0)),
            Vec3::new(2.0, 0.0, 0.0),
        );
        let s = 0.75f32.sqrt();
        assert_hit(
            hit,
            (2.0 - s) / 2.0,
            Vec3::new(-s, -0.5, 0.0),
            Vec3::new(2.0, 0.5, 0.0),
        );
    }

    #[test]
    fn ball_meets_a_corner() {
        // The cube's corner (2, 0.5, 0.5) is √0.5 off the ball's path, which meets it after
        // 2 - √0.5.
        let (ball, cube) = (Ball::new(1.0), Box3d::cube(1.0));
        let hit = ball.at(&Vec3::ZERO).cast(
            &cube.at(&Vec3::new(3.0, 1.5, 1.5)),
            Vec3::new(2.0, 0.0, 0.0),
        );
        let s = 0.5f32.sqrt();
        assert_hit(
            hit,
            (2.0 - s) / 2.0,
            Vec3::new(-s, -0.5, -0.5),
            Vec3::new(2.0, 0.5, 0.5),
        );
    }

    #[test]
    fn box_meets_a_ball() {
        // The cube's edge at x = 1, y = 1 meets the ball after traveling 3 - √0.75. The
        // normal is out of the ball, the shape that doesn't move.
        let (cube, ball) = (Box3d::cube(1.0), Ball::new(1.0));
        let hit = cube
            .at(&Vec3::ZERO)
            .cast(&ball.at(&Vec3::new(4.0, 1.5, 0.0)), Vec3::X);
        let s = 0.75f32.sqrt();
        assert_hit(
            hit,
            3.0 - s,
            Vec3::new(-s, -0.5, 0.0),
            Vec3::new(4.0 - s, 1.0, 0.0),
        );
    }

    #[test]
    fn ball_meets_a_turned_face() {
        // Turned an eighth about z, the cube's face with normal (1, 1, 0) / √2 is on the plane
        // x + y = √2. The ball's center reaches the plane one unit out, x + y = 2√2, after
        // falling 3 - (2√2 - 1.5), and touches the face 0.12 below the cube's top edge.
        let (ball, cube) = (Ball::new(1.0), Box3d::cube(1.0));
        let at = turned(Vec3::ZERO, Vec3::Z, FRAC_PI_4);
        let hit = ball
            .at(&Vec3::new(1.5, 3.0, 0.0))
            .cast(&cube.at(&at), Vec3::new(0.0, -2.0, 0.0));
        let normal = Vec3::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0);
        let center = Vec3::new(1.5, 2.0 * SQRT_2 - 1.5, 0.0);
        assert_hit(hit, (4.5 - 2.0 * SQRT_2) / 2.0, normal, center - normal);
    }

    #[test]
    fn ball_in_a_box_leaves_through_its_nearest_face() {
        let (ball, cube) = (Ball::new(0.5), Box3d::cube(1.0));
        let hit = ball
            .at(&Vec3::new(0.8, 0.0, 0.1))
            .cast(&cube.at(&Vec3::ZERO), Vec3::new(-1.0, 3.0, 0.0));
        assert_hit(hit, 0.0, Vec3::X, Vec3::new(1.0, 0.0, 0.1));
    }

    #[test]
    fn ball_that_overlaps_a_corner() {
        // Its center is 0.5 from the corner (1, 1, 1), along the diagonal.
        let (ball, cube) = (Ball::new(1.0), Box3d::cube(1.0));
        let diagonal = Vec3::ONE.normalize();
        let hit = ball
            .at(&(Vec3::ONE + diagonal * 0.5))
            .cast(&cube.at(&Vec3::ZERO), Vec3::NEG_X);
        assert_hit(hit, 0.0, diagonal, Vec3::ONE);
    }
}

/// Boxes, by slabs if they are turned the same way, and through their support functions if not.
mod boxes {
    use super::*;

    #[test]
    fn box_lands_on_the_floor() {
        // Where the box's bottom face meets the floor, the middle of that face is the point.
        let crate_ = Box3d::new(Vec3::new(1.0, 0.5, 1.0));
        let hit = crate_
            .at(&Vec3::new(2.0, 3.0, -1.0))
            .cast(&floor().at(&FLOOR_AT), Vec3::new(0.0, -5.0, 0.0));
        assert_eq!(
            hit,
            Some(CastHit {
                time: 0.5,
                normal: Vec3::Y,
                point: Vec3::new(2.0, 0.0, -1.0),
            })
        );
    }

    #[test]
    fn box_on_the_floor_touches_it_whichever_way_it_moves() {
        // Touching counts as overlapping, so the hit is now, out of the floor, whether the box
        // slides along it, pushes into it or lifts off.
        let crate_ = Box3d::new(Vec3::new(1.0, 0.5, 1.0));
        let (at, floor) = (Vec3::new(9.5, 0.5, 0.0), floor());
        for vel in [
            Vec3::X,
            Vec3::new(3.0, -1.0, 2.0),
            Vec3::new(-3.0, 1.0, 0.0),
            Vec3::ZERO,
        ] {
            let hit = crate_.at(&at).cast(&floor.at(&FLOOR_AT), vel);
            // The box sticks out past the floor's end at x = 10.
            let want = CastHit {
                time: 0.0,
                normal: Vec3::Y,
                point: Vec3::new(9.25, 0.0, 0.0),
            };
            assert_eq!(hit, Some(want), "{vel}");
        }
    }

    #[test]
    fn point_meets_a_turned_face() {
        // Turned an eighth about z, the cube's face with normal (1, 1, 0) / √2 is on the plane
        // x + y = √2.
        let at = turned(Vec3::ZERO, Vec3::Z, FRAC_PI_4);
        let hit = Point
            .at(&Vec3::new(0.5, 3.0, 0.25))
            .cast(&Box3d::cube(1.0).at(&at), Vec3::new(0.0, -2.0, 0.0));
        let normal = Vec3::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0);
        let point = Vec3::new(0.5, SQRT_2 - 0.5, 0.25);
        assert_hit(hit, (3.5 - SQRT_2) / 2.0, normal, point);
    }

    #[test]
    fn point_in_a_box_leaves_through_its_nearest_face() {
        let hit = Point
            .at(&Vec3::new(0.25, -0.75, 0.1))
            .cast(&Box3d::cube(1.0).at(&Vec3::ZERO), Vec3::X);
        assert_hit(hit, 0.0, Vec3::NEG_Y, Vec3::new(0.25, -1.0, 0.1));
    }

    #[test]
    fn turned_box_lands_on_an_edge() {
        // Turned an eighth about z, the cube's lowest edge runs along z at x = 0, √2 below its
        // center. Any point of it is where they touch.
        let at = turned(Vec3::new(0.0, 3.0, 0.0), Vec3::Z, FRAC_PI_4);
        let hit = Box3d::cube(1.0)
            .at(&at)
            .cast(&floor().at(&FLOOR_AT), Vec3::new(0.0, -2.0, 0.0));
        let hit = hit.expect("a hit");
        assert!((hit.time - (3.0 - SQRT_2) / 2.0).abs() < 1e-4, "{hit:?}");
        assert_near(hit.normal, Vec3::Y);
        let p = hit.point;
        assert!(
            p.x.abs() < 1e-4 && p.y.abs() < 1e-4 && p.z.abs() <= 1.0,
            "{hit:?}"
        );
    }

    #[test]
    fn turned_box_lands_on_a_face() {
        // Turned an eighth about y, the cube's bottom face stays level, as a diamond reaching
        // √2 along x and z. Any point of it is where they touch.
        let at = turned(Vec3::new(0.0, 3.0, 0.0), Vec3::Y, FRAC_PI_4);
        let hit = Box3d::cube(1.0)
            .at(&at)
            .cast(&floor().at(&FLOOR_AT), Vec3::new(0.5, -2.0, 0.0));
        let hit = hit.expect("a hit");
        assert!((hit.time - 1.0).abs() < 1e-4, "{hit:?}");
        assert_near(hit.normal, Vec3::Y);
        let p = hit.point;
        let in_face = (p.x - 0.5).abs() + p.z.abs() <= SQRT_2 + 1e-4;
        assert!(p.y.abs() < 1e-4 && in_face, "{hit:?}");
    }

    #[test]
    fn turned_box_on_the_floor_leaves_through_its_nearest_face() {
        // Turned about y, it is half a unit into the floor.
        let at = turned(Vec3::new(0.0, 0.5, 0.0), Vec3::Y, 0.3);
        let hit = Box3d::cube(1.0)
            .at(&at)
            .cast(&floor().at(&FLOOR_AT), Vec3::X);
        let hit = hit.expect("a hit");
        assert_eq!(hit.time, 0.0);
        assert_near(hit.normal, Vec3::Y);
        assert!(hit.point.y.abs() < 1e-4, "{hit:?}");
    }
}

/// A ball against a shape with only a support function goes through the support functions.
mod through_support_functions {
    use super::*;

    fn cube() -> Crate {
        Crate(Vec3::ONE)
    }

    #[test]
    fn ball_lands_on_a_face() {
        let hit = Ball::new(1.0)
            .at(&Vec3::new(0.25, 3.0, -0.5))
            .cast(&cube().at(&Vec3::ZERO), Vec3::NEG_Y);
        assert_hit(hit, 1.0, Vec3::Y, Vec3::new(0.25, 1.0, -0.5));
    }

    #[test]
    fn ball_meets_an_edge() {
        let hit = Ball::new(1.0).at(&Vec3::ZERO).cast(
            &cube().at(&Vec3::new(3.0, 1.5, 0.0)),
            Vec3::new(2.0, 0.0, 0.0),
        );
        let s = 0.75f32.sqrt();
        assert_hit(
            hit,
            (2.0 - s) / 2.0,
            Vec3::new(-s, -0.5, 0.0),
            Vec3::new(2.0, 0.5, 0.0),
        );
    }

    #[test]
    fn ball_meets_a_corner() {
        let hit = Ball::new(1.0).at(&Vec3::ZERO).cast(
            &cube().at(&Vec3::new(3.0, 1.5, 1.5)),
            Vec3::new(2.0, 0.0, 0.0),
        );
        let s = 0.5f32.sqrt();
        assert_hit(
            hit,
            (2.0 - s) / 2.0,
            Vec3::new(-s, -0.5, -0.5),
            Vec3::new(2.0, 0.5, 0.5),
        );
    }

    #[test]
    fn ball_on_a_face_touches_it_while_it_slides_or_pushes() {
        // Moving away, rounding could put the touch just in the past.
        let (ball, cube) = (Ball::new(1.0), cube());
        for vel in [Vec3::X, Vec3::new(1.0, -1.0, 0.5)] {
            let hit = ball
                .at(&Vec3::new(0.5, 2.0, 0.0))
                .cast(&cube.at(&Vec3::ZERO), vel);
            assert_hit(hit, 0.0, Vec3::Y, Vec3::new(0.5, 1.0, 0.0));
        }
    }

    #[test]
    fn ball_in_a_face_at_rest() {
        let hit = Ball::new(1.0)
            .at(&Vec3::new(0.5, 1.75, 0.0))
            .cast(&cube().at(&Vec3::ZERO), Vec3::ZERO);
        assert_hit(hit, 0.0, Vec3::Y, Vec3::new(0.5, 1.0, 0.0));
    }

    #[test]
    fn ball_over_a_corner_at_rest() {
        // The ball's center is 0.5 from the cube's corner (1, 1, 1), along the diagonal.
        let diagonal = Vec3::ONE.normalize();
        let hit = Ball::new(1.0)
            .at(&(Vec3::ONE + diagonal * 0.5))
            .cast(&cube().at(&Vec3::ZERO), Vec3::ZERO);
        assert_hit(hit, 0.0, diagonal, Vec3::ONE);
    }

    #[test]
    fn shape_moves_out_of_a_ball() {
        // The normal is out of the ball, the shape that doesn't move.
        let hit = cube()
            .at(&Vec3::new(0.0, -1.5, 0.0))
            .cast(&Ball::new(1.0).at(&Vec3::ZERO), Vec3::NEG_Y);
        assert_hit(hit, 0.0, Vec3::NEG_Y, Vec3::new(0.0, -1.0, 0.0));
    }

    #[test]
    fn shape_lands_on_a_box() {
        // Neither is rounded. The face it lands on is from x = 0 to 1 and z = -1 to 1.
        let hit = Crate(Vec3::new(1.0, 0.5, 1.0))
            .at(&Vec3::new(1.0, 2.5, 0.0))
            .cast(&Box3d::cube(1.0).at(&Vec3::ZERO), Vec3::NEG_Y);
        let hit = hit.expect("a hit");
        assert!((hit.time - 1.0).abs() < 1e-4, "{hit:?}");
        assert_near(hit.normal, Vec3::Y);
        let p = hit.point;
        let on_face = (-1e-4..=1.0 + 1e-4).contains(&p.x) && p.z.abs() <= 1.0 + 1e-4;
        assert!((p.y - 1.0).abs() < 1e-4 && on_face, "{hit:?}");
    }
}

/// Points, and balls about the same center, touch in every direction.
mod every_direction {
    use super::*;

    #[test]
    fn point_through_a_point_meets_it_head_on() {
        let (from, at, vel) = (
            Vec3::new(-2.0, 0.0, 0.0),
            Vec3::ZERO,
            Vec3::new(4.0, 0.0, 0.0),
        );
        let hit = Point.at(&from).cast(&Point.at(&at), vel);
        assert_hit(hit, 0.5, Vec3::NEG_X, at);
        // A ball of no radius is one too.
        let hit = Point.at(&from).cast(&Ball::new(0.0).at(&at), vel);
        assert_hit(hit, 0.5, Vec3::NEG_X, at);
    }

    #[test]
    fn point_at_rest_on_a_point() {
        let hit = Point.at(&Vec3::ONE).cast(&Point.at(&Vec3::ONE), Vec3::ZERO);
        assert_hit(hit, 0.0, Vec3::X, Vec3::ONE);
    }

    #[test]
    fn ball_about_the_same_center_backs_out() {
        let hit = Ball::new(1.0)
            .at(&Vec3::ZERO)
            .cast(&Ball::new(2.0).at(&Vec3::ZERO), Vec3::new(0.0, 3.0, 0.0));
        assert_hit(hit, 0.0, Vec3::NEG_Y, Vec3::new(0.0, -2.0, 0.0));
    }
}

#[test]
fn no_hit() {
    let (ball, cube) = (Ball::new(1.0), Box3d::cube(1.0));
    let (at, cube_at) = (Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0));
    // It misses, it moves away, or it doesn't move.
    for vel in [Vec3::Y, Vec3::NEG_X, Vec3::ZERO] {
        let hit = ball.at(&at).cast(&cube.at(&cube_at), vel);
        assert_eq!(hit, None, "{vel}");
    }
}
