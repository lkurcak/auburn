//! Segments against the other shapes, and rays against segments, worked out by hand.

use auburn2d::prelude::*;

/// A wall from (2, -1) to (2, 1), where it is in the world.
const WALL: Segment = Segment::new(Vec2::new(2.0, -1.0), Vec2::new(2.0, 1.0));

fn assert_near(got: Vec2, want: Vec2) {
    assert!((got - want).length() < 1e-4, "got {got:?}, want {want:?}");
}

#[test]
fn a_ray_hits_a_wall_from_either_side() {
    let wall = WALL.at(&Vec2::ZERO);
    let hit = Point.at(&Vec2::ZERO).cast(&wall, Vec2::X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::NEG_X, Vec2::new(2.0, 0.0))
    );
    let from = Vec2::new(5.0, 0.5);
    let hit = Point.at(&from).cast(&wall, Vec2::new(-2.0, 0.0)).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.5, Vec2::X, Vec2::new(2.0, 0.5))
    );
    // It crosses it at once.
    let toi_and_exit = Point.at(&from).toi_and_exit(&wall, Vec2::new(-2.0, 0.0));
    assert_eq!(toi_and_exit, Some((1.5, 1.5)));
}

#[test]
fn a_ray_touches_a_wall_at_its_end_and_misses_it_past_that() {
    let wall = WALL.at(&Vec2::ZERO);
    let ray = Point.at(&Vec2::ZERO);
    let level_with_the_end = Vec2::new(0.0, 1.0);
    assert_eq!(Point.at(&level_with_the_end).toi(&wall, Vec2::X), Some(2.0));
    assert_eq!(ray.toi(&wall, Vec2::new(1.0, 1.0)), None);
    // Away from it.
    assert_eq!(ray.toi(&wall, Vec2::NEG_X), None);
}

#[test]
fn a_point_that_moves_along_a_wall_touches_it_while_it_is_beside_it() {
    let wall = WALL.at(&Vec2::ZERO);
    // From below its end, up along it.
    let below = Vec2::new(2.0, -3.0);
    assert_eq!(
        Point.at(&below).toi_and_exit(&wall, Vec2::Y),
        Some((2.0, 4.0))
    );
    let hit = Point.at(&below).cast(&wall, Vec2::Y).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::NEG_Y, Vec2::new(2.0, -1.0))
    );
    // On it already.
    let on = Vec2::new(2.0, 0.0);
    assert!(Point.at(&on).collides(&wall));
    assert_eq!(Point.at(&on).toi_and_exit(&wall, Vec2::Y), Some((0.0, 1.0)));
}

#[test]
fn a_point_on_a_slope_touches_it_where_it_is_on_it() {
    // A slope from (0, 0) to (3, 1), and points on it, past its end along its line, and off it.
    let slope = Segment::new(Vec2::ZERO, Vec2::new(3.0, 1.0));
    let slope = slope.at(&Vec2::ZERO);
    let left = Vec2::new(-1.0, 3.0).normalize();
    for (at, on) in [
        (Vec2::new(1.5, 0.5), true),
        (Vec2::new(3.0, 1.0), true),
        (Vec2::new(4.5, 1.5), false),
        (Vec2::new(1.5, 0.6), false),
    ] {
        let point = Point.at(&at);
        assert_eq!(point.collides(&slope), on, "{at}");
        assert_eq!(slope.collides(&point), on, "{at}");
        // On it, it parts from it by no move at all.
        assert_eq!(point.penetrates(&slope), on.then_some(Vec2::ZERO), "{at}");
        assert_eq!(slope.penetrates(&point), on.then_some(Vec2::ZERO), "{at}");
        // At rest, the casts find it on it as `collides` does.
        assert_eq!(point.toi(&slope, Vec2::ZERO), on.then_some(0.0), "{at}");
        let forever = on.then_some((0.0, f32::INFINITY));
        assert_eq!(point.toi_and_exit(&slope, Vec2::ZERO), forever, "{at}");
        let hit = point.cast(&slope, Vec2::ZERO);
        assert_eq!(hit.is_some(), on, "{at}");
        if let Some(hit) = hit {
            // Out across the slope, to its left, as nothing else picks a side.
            assert_eq!((hit.time, hit.point), (0.0, at));
            assert_near(hit.normal, left);
        }
    }
}

#[test]
fn a_point_that_moves_along_a_slope_touches_it_from_end_to_end() {
    let slope = Segment::new(Vec2::ZERO, Vec2::new(3.0, 1.0));
    let slope = slope.at(&Vec2::ZERO);
    let (below, beside) = (Vec2::new(-3.0, -1.0), Vec2::new(-3.0, 0.0));
    let along = Vec2::new(3.0, 1.0);
    assert_eq!(
        Point.at(&below).toi_and_exit(&slope, along),
        Some((1.0, 2.0))
    );
    assert_eq!(Point.at(&below).toi(&slope, along), Some(1.0));
    // Beside its line, it misses it.
    assert_eq!(Point.at(&beside).toi(&slope, along), None);
}

#[test]
fn a_point_touches_a_segment_whose_ends_are_the_same_only_there() {
    let dot = Segment::new(Vec2::ONE, Vec2::ONE);
    let dot = dot.at(&Vec2::ZERO);
    assert!(Point.at(&Vec2::ONE).collides(&dot));
    assert_eq!(Point.at(&Vec2::ONE).penetrates(&dot), Some(Vec2::ZERO));
    let (beside, level) = (Vec2::new(1.0, 1.5), Vec2::new(0.0, 1.0));
    let beside = Point.at(&beside);
    assert!(!beside.collides(&dot));
    assert_eq!(beside.penetrates(&dot), None);
    assert_eq!(beside.toi(&dot, Vec2::ZERO), None);
    // A ray through it touches it as it passes, and one beside it misses it.
    let ray = Point.at(&level);
    assert_eq!(ray.toi_and_exit(&dot, Vec2::X), Some((1.0, 1.0)));
    assert_eq!(beside.toi(&dot, Vec2::X), None);
}

#[test]
fn a_wall_that_moves_onto_a_point_touches_it_from_its_side() {
    let wall = Segment::new(Vec2::new(0.0, -1.0), Vec2::new(0.0, 1.0));
    let hit = wall
        .at(&Vec2::new(2.0, 0.0))
        .cast(&Point.at(&Vec2::ZERO), Vec2::NEG_X)
        .unwrap();
    // Out of the point, towards the wall.
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::X, Vec2::ZERO)
    );
}

#[test]
fn a_plank_falls_flat_onto_a_floor() {
    let floor = Segment::new(Vec2::new(-2.0, 0.0), Vec2::new(2.0, 0.0));
    let plank = Segment::new(Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0));
    let plank_at = Vec2::new(0.5, 3.0);
    let vel = Vec2::new(0.0, -2.0);
    let hit = plank
        .at(&plank_at)
        .cast(&floor.at(&Vec2::ZERO), vel)
        .unwrap();
    assert_eq!(hit.time, 1.5);
    assert_eq!(hit.normal, Vec2::Y);
    // The middle of where they touch.
    assert_eq!(hit.point, Vec2::new(0.5, 0.0));
    // It crosses it at once.
    let toi_and_exit = plank
        .at(&plank_at)
        .toi_and_exit(&floor.at(&Vec2::ZERO), vel);
    assert_eq!(toi_and_exit, Some((1.5, 1.5)));
}

#[test]
fn a_rod_hits_another_end_to_end() {
    let floor = Segment::new(Vec2::new(-2.0, 0.0), Vec2::new(2.0, 0.0));
    let rod = Segment::new(Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0));
    let rod_at = Vec2::new(-5.0, 0.0);
    let vel = Vec2::new(2.0, 0.0);
    let (rod, floor) = (rod.at(&rod_at), floor.at(&Vec2::ZERO));
    assert_eq!(rod.toi_and_exit(&floor, vel), Some((1.0, 4.0)));
    let hit = rod.cast(&floor, vel).unwrap();
    assert_eq!((hit.normal, hit.point), (Vec2::NEG_X, Vec2::new(-2.0, 0.0)));
}

#[test]
fn two_segments_cross() {
    let a = Segment::new(Vec2::new(-1.0, -1.0), Vec2::new(1.0, 1.0));
    let b = Segment::new(Vec2::new(-1.0, 1.0), Vec2::new(1.0, -1.0));
    let b_at = Vec2::new(0.5, 0.0);
    let (a, b) = (a.at(&Vec2::ZERO), b.at(&b_at));
    assert!(a.collides(&b) && b.collides(&a));
    // Moving `a` by the shortest move parts them, as moving `b` the other way does.
    let out = a.penetrates(&b).unwrap();
    assert!(out.length() > 0.0);
    let parted = b_at - out * 1.01;
    assert!(!a.collides(&b.shape.at(&parted)));
}

#[test]
fn a_box_slides_into_a_ramp() {
    let ramp = Segment::new(Vec2::ZERO, Vec2::new(4.0, 4.0));
    let crate_box = Box2d::square(0.5);
    let hit = crate_box
        .at(&Vec2::new(3.0, 0.5))
        .cast(&ramp.at(&Vec2::ZERO), Vec2::NEG_X)
        .unwrap();
    assert_eq!(hit.time, 1.5);
    assert_near(hit.normal, Vec2::new(1.0, -1.0).normalize());
    // Its top left corner meets the ramp.
    assert_near(hit.point, Vec2::new(1.0, 1.0));
}

#[test]
fn a_crate_slides_into_a_wall() {
    // A wall along an axis is a box of no width, so a crate meets it by two boxes' formulas.
    let crate_box = Box2d::square(1.0);
    let crate_at = Vec2::new(-1.0, 0.0);
    let wall = WALL.at(&Vec2::ZERO);
    let hit = crate_box.at(&crate_at).cast(&wall, Vec2::X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::NEG_X, Vec2::new(2.0, 0.0))
    );
    assert_eq!(crate_box.at(&crate_at).toi(&wall, Vec2::X), Some(2.0));
    assert_eq!(
        crate_box.at(&crate_at).toi_and_exit(&wall, Vec2::X),
        Some((2.0, 4.0))
    );
    // The wall, moving the other way, hits the crate's face, in the middle of where they touch.
    let hit = wall.cast(&crate_box.at(&crate_at), Vec2::NEG_X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::X, Vec2::new(0.0, 0.0))
    );
    // Touching counts, at its end too.
    let touching_at = Vec2::new(1.0, 2.0);
    let touching = crate_box.at(&touching_at);
    assert!(touching.collides(&wall) && wall.collides(&touching));
    assert!(!crate_box.at(&Vec2::new(1.0, 2.01)).collides(&wall));
    // Through it, the crate comes out the nearest way, and the wall the other.
    let through_at = Vec2::new(1.25, 0.0);
    let through = crate_box.at(&through_at);
    assert_eq!(through.penetrates(&wall), Some(Vec2::new(-0.25, 0.0)));
    assert_eq!(wall.penetrates(&through), Some(Vec2::new(0.25, 0.0)));
}

#[test]
fn a_crate_falls_onto_a_floor() {
    let floor = Segment::new(Vec2::new(-3.0, 0.0), Vec2::new(3.0, 0.0));
    let floor = floor.at(&Vec2::ZERO);
    let crate_box = Box2d::square(1.0);
    let hit = crate_box
        .at(&Vec2::new(0.5, 3.0))
        .cast(&floor, Vec2::NEG_Y)
        .unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::Y, Vec2::new(0.5, 0.0))
    );
    // Turned by 45°, it lands on its corner, by the polygons' test.
    let turned =
        Transform2d::from_translation(Vec2::new(0.5, 3.0)).with_angle(std::f32::consts::FRAC_PI_4);
    let hit = crate_box.at(&turned).cast(&floor, Vec2::NEG_Y).unwrap();
    assert!(
        (hit.time - (3.0 - std::f32::consts::SQRT_2)).abs() < 1e-5,
        "{hit:?}"
    );
    assert_near(hit.normal, Vec2::Y);
    assert_near(hit.point, Vec2::new(0.5, 0.0));
}

#[test]
fn a_ball_against_a_wall() {
    let wall = WALL.at(&Vec2::ZERO);
    let ball = Ball::new(0.5);
    // Beside its top end, it overlaps it, and moves out away from it.
    let by_the_end = Vec2::new(1.75, 1.25);
    assert!(ball.at(&by_the_end).collides(&wall));
    let out = ball.at(&by_the_end).penetrates(&wall).unwrap();
    let depth = 0.5 - Vec2::new(0.25, 0.25).length();
    assert_near(out, Vec2::new(-1.0, 1.0).normalize() * depth);
    // Rolling at it, it touches its side.
    let hit = ball.at(&Vec2::ZERO).cast(&wall, Vec2::X).unwrap();
    assert!((hit.time - 1.5).abs() < 1e-4, "{hit:?}");
    assert_near(hit.normal, Vec2::NEG_X);
    assert_near(hit.point, Vec2::new(2.0, 0.0));
}

#[test]
fn a_segment_whose_ends_are_the_same_is_a_point() {
    let point = Segment::new(Vec2::ONE, Vec2::ONE);
    let crate_box = Box2d::square(1.0);
    let crate_at = Vec2::new(5.0, 1.0);
    let toi = point.at(&Vec2::ZERO).toi(&crate_box.at(&crate_at), Vec2::X);
    assert_eq!(toi, Some(3.0));
    assert!(!point.at(&Vec2::ZERO).collides(&crate_box.at(&crate_at)));
}

#[test]
fn a_turned_segment_is_a_wall_where_it_turns_to() {
    // From (-1, 0) to (1, 0), turned to stand up at x = 2.
    let segment = Segment::new(Vec2::NEG_X, Vec2::X);
    let at =
        Transform2d::from_translation(Vec2::new(2.0, 0.0)).with_angle(std::f32::consts::FRAC_PI_2);
    let hit = Point
        .at(&Vec2::new(0.0, 0.5))
        .cast(&segment.at(&at), Vec2::X)
        .unwrap();
    assert!((hit.time - 2.0).abs() < 1e-6, "{hit:?}");
    assert_near(hit.normal, Vec2::NEG_X);
}

#[test]
fn shape2d_has_the_segment_s_answers() {
    let wall = Shape2d::segment(WALL.a, WALL.b);
    assert_eq!(wall.area(), 0.0);
    let hit = Point.at(&Vec2::ZERO).cast(&wall.at(&Vec2::ZERO), Vec2::X);
    assert_eq!(
        hit,
        Point.at(&Vec2::ZERO).cast(&WALL.at(&Vec2::ZERO), Vec2::X)
    );
}

#[test]
fn a_character_stands_on_a_floor_of_segments() {
    // A floor of two segments end to end, along y = 0, with a seam at x = 1.
    let floor = [
        Segment::new(Vec2::new(-4.0, 0.0), Vec2::new(1.0, 0.0)),
        Segment::new(Vec2::new(1.0, 0.0), Vec2::new(6.0, 0.0)),
    ];
    let dt = 1.0 / 60.0;
    for character in [Shape2d::ball(0.5), Shape2d::square(0.5)] {
        let (mut pos, mut vel) = (Vec2::new(0.0, 1.5), Vec2::new(2.0, 0.0));
        let mut on_floor = false;
        for _ in 0..60 {
            vel.y -= 20.0 * dt;
            let obstacles = floor.iter().map(|segment| segment.at(&Vec2::ZERO));
            let slide = character.at(&pos).move_and_slide(obstacles, vel, dt);
            pos += slide.moved;
            vel = slide.vel;
            on_floor = slide.hits().iter().any(|hit| hit.normal.y > 0.7);
        }
        // A second later, it has run 2, over the seam, and stands on the floor, a skin above
        // it.
        assert!((pos.x - 2.0).abs() < 1e-3, "{character:?} at {pos}");
        assert!(pos.y > 0.5 && pos.y < 0.51, "{character:?} at {pos}");
        assert!(on_floor, "{character:?} at {pos}");
    }
}
