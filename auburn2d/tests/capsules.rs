//! Capsules against the other shapes, and a ball against a segment, worked out by hand.

use auburn2d::prelude::*;

/// A capsule 3 long and 1 wide, lying along x, its ends' centers at x = ±1.
const LYING: Capsule = Capsule::new(Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), 0.5);

/// A character 0.8 wide and 2 tall, its feet 1 below its center.
const UPRIGHT: Capsule = Capsule::new(Vec2::new(0.0, -0.6), Vec2::new(0.0, 0.6), 0.4);

fn assert_near(got: Vec2, want: Vec2) {
    assert!((got - want).length() < 1e-4, "got {got:?}, want {want:?}");
}

fn assert_close(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-4, "got {got}, want {want}");
}

#[test]
fn a_ray_hits_a_capsule_on_its_side_and_on_its_end() {
    let capsule = LYING.at(&Vec2::ZERO);
    // From below, onto its flat side.
    let below_at = Vec2::new(0.0, -3.0);
    let below = Point.at(&below_at);
    let hit = below.cast(&capsule, Vec2::Y).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.5, Vec2::NEG_Y, Vec2::new(0.0, -0.5))
    );
    assert_eq!(below.toi_and_exit(&capsule, Vec2::Y), Some((2.5, 3.5)));
    // From the right, onto the tip of its end.
    let right_at = Vec2::new(3.0, 0.0);
    let right = Point.at(&right_at);
    let hit = right.cast(&capsule, Vec2::NEG_X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.5, Vec2::X, Vec2::new(1.5, 0.0))
    );
    // From below, 0.3 past the end's center: onto its rounding, 0.4 below that center.
    let hit = Point
        .at(&Vec2::new(1.3, -3.0))
        .cast(&capsule, Vec2::Y)
        .unwrap();
    assert_close(hit.time, 2.6);
    assert_near(hit.normal, Vec2::new(0.6, -0.8));
    assert_near(hit.point, Vec2::new(1.3, -0.4));
    // Past its end by more than its radius, it misses.
    assert_eq!(Point.at(&Vec2::new(1.6, -3.0)).toi(&capsule, Vec2::Y), None);
}

#[test]
fn a_point_in_a_capsule_goes_out_across_its_segment() {
    let capsule = LYING.at(&Vec2::ZERO);
    let point = Vec2::new(0.5, 0.1);
    assert!(Point.at(&point).collides(&capsule));
    let out = Point.at(&point).penetrates(&capsule).unwrap();
    assert_near(out, Vec2::new(0.0, 0.4));
    let back = capsule.penetrates(&Point.at(&point)).unwrap();
    assert_near(back, Vec2::new(0.0, -0.4));
    // Beyond the end, out from the end's center: 0.25 from it, and 0.25 more to go.
    let point = Vec2::new(1.15, 0.2);
    let out = Point.at(&point).penetrates(&capsule).unwrap();
    assert_near(out, Vec2::new(0.15, 0.2));
}

#[test]
fn a_ball_falls_onto_a_capsule() {
    let ball = Ball::new(0.5);
    let hit = ball
        .at(&Vec2::new(0.0, 3.0))
        .cast(&LYING.at(&Vec2::ZERO), Vec2::NEG_Y)
        .unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::Y, Vec2::new(0.0, 0.5))
    );
    // The capsule rising into the ball, the other way round.
    let hit = LYING
        .at(&Vec2::ZERO)
        .cast(&ball.at(&Vec2::new(0.0, 3.0)), Vec2::Y)
        .unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::NEG_Y, Vec2::new(0.0, 2.5))
    );
}

#[test]
fn a_ball_hits_a_wall_by_its_formula() {
    let wall = Segment::new(Vec2::new(2.0, -1.0), Vec2::new(2.0, 1.0));
    let wall = wall.at(&Vec2::ZERO);
    let ball = Ball::new(0.5);
    let hit = ball.at(&Vec2::ZERO).cast(&wall, Vec2::X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.5, Vec2::NEG_X, Vec2::new(2.0, 0.0))
    );
    // Level with a point 0.3 above the wall's end: onto the end.
    let hit = ball.at(&Vec2::new(0.0, 1.3)).cast(&wall, Vec2::X).unwrap();
    assert_close(hit.time, 1.6);
    assert_near(hit.normal, Vec2::new(-0.8, 0.6));
    assert_near(hit.point, Vec2::new(2.0, 1.0));
    // Through the wall, it is out the other side once it has moved by 5.
    let span = ball.at(&Vec2::ZERO).toi_and_exit(&wall, Vec2::X);
    assert_eq!(span, Some((1.5, 2.5)));
    // The wall moving into the ball.
    let hit = wall.cast(&ball.at(&Vec2::ZERO), Vec2::NEG_X).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (1.5, Vec2::X, Vec2::new(0.5, 0.0))
    );
}

#[test]
fn a_character_lands_on_a_floor() {
    // A floor whose top is at y = 0, from x = -5 to 5.
    let floor = Box2d::new(Vec2::new(5.0, 1.0));
    let floor_at = Vec2::new(0.0, -1.0);
    let body_at = Vec2::new(0.0, 2.0);
    let body = UPRIGHT.at(&body_at);
    let fall = Vec2::new(0.0, -5.0);
    let hit = body.cast(&floor.at(&floor_at), fall).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (0.2, Vec2::Y, Vec2::ZERO)
    );
    // Over the floor's corner, 0.2 past it: on its rounded bottom, from the corner.
    let body_at = Vec2::new(5.2, 2.0);
    let body = UPRIGHT.at(&body_at);
    let hit = body.cast(&floor.at(&floor_at), fall).unwrap();
    let rise = (0.4f32 * 0.4 - 0.2 * 0.2).sqrt();
    assert_close(hit.time, (1.4 - rise) / 5.0);
    assert_near(hit.normal, Vec2::new(0.2, rise) / 0.4);
    assert_near(hit.point, Vec2::new(5.0, 0.0));
    // Standing on it, sunk in by 0.1, it goes up by 0.1.
    let standing_at = Vec2::new(0.0, 0.9);
    let standing = UPRIGHT.at(&standing_at);
    let out = standing.penetrates(&floor.at(&floor_at)).unwrap();
    assert_near(out, Vec2::new(0.0, 0.1));
}

#[test]
fn two_characters_run_into_each_other() {
    let (a, b) = (Vec2::ZERO, Vec2::new(3.0, 0.5));
    let hit = UPRIGHT.at(&a).cast(&UPRIGHT.at(&b), Vec2::X).unwrap();
    // Their sides meet once they are 0.8 apart, along where both are flat: from y = -0.1 to 0.6.
    assert_eq!(hit.time, 2.2);
    assert_eq!(hit.normal, Vec2::NEG_X);
    assert_near(hit.point, Vec2::new(2.6, 0.25));
    let span = UPRIGHT.at(&a).toi_and_exit(&UPRIGHT.at(&b), Vec2::X);
    assert_eq!(span, Some((2.2, 3.8)));
}

#[test]
fn a_character_lands_on_a_floor_of_segments_and_slides_down_a_slope() {
    // Along x, as the character is upright: by the formula.
    let floor = Segment::new(Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0));
    let body_at = Vec2::new(1.0, 3.0);
    let body = UPRIGHT.at(&body_at);
    let hit = body.cast(&floor.at(&Vec2::ZERO), Vec2::NEG_Y).unwrap();
    assert_eq!(
        (hit.time, hit.normal, hit.point),
        (2.0, Vec2::Y, Vec2::new(1.0, 0.0))
    );
    // A slope at 45°, through support functions: its rounded bottom meets it 0.4 out from the
    // point of the slope at x = 0, which its bottom end's center falls onto.
    let slope = Segment::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    let body_at = Vec2::new(0.0, 3.0);
    let body = UPRIGHT.at(&body_at);
    let hit = body.cast(&slope.at(&Vec2::ZERO), Vec2::NEG_Y).unwrap();
    let normal = Vec2::new(-1.0, 1.0) / 2f32.sqrt();
    assert_close(hit.time, 2.4 - 0.4 * 2f32.sqrt());
    assert_near(hit.normal, normal);
    let end = Vec2::new(0.0, 3.0 - 0.6 - hit.time);
    assert_near(hit.point, end - normal * 0.4);
}

#[test]
fn a_turned_capsule_falls_onto_a_floor() {
    // At 45°, its lower end's center at (-1, 4): its bottom is 3.75 above the floor.
    let capsule = Capsule::new(Vec2::new(-1.0, -1.0), Vec2::ONE, 0.25);
    let floor = Box2d::new(Vec2::new(5.0, 1.0));
    let floor_at = Vec2::new(0.0, -1.0);
    let hit = capsule
        .at(&Vec2::new(0.0, 5.0))
        .cast(&floor.at(&floor_at), Vec2::NEG_Y)
        .unwrap();
    assert_close(hit.time, 3.75);
    assert_near(hit.normal, Vec2::Y);
    assert_near(hit.point, Vec2::new(-1.0, 0.0));
    // The same capsule, upright and turned by `Transform2d`.
    let upright = Capsule::new(
        Vec2::new(0.0, -2f32.sqrt()),
        Vec2::new(0.0, 2f32.sqrt()),
        0.25,
    );
    let turned =
        Transform2d::from_translation(Vec2::new(0.0, 5.0)).with_angle(std::f32::consts::FRAC_PI_4);
    let toi = upright.at(&turned).toi(&floor.at(&floor_at), Vec2::NEG_Y);
    assert_close(toi.unwrap(), 3.75);
}

#[test]
fn two_crossed_capsules_part_across_one_of_them() {
    // Two segments 2√2 long, crossed at right angles at their middles, rounded by 0.1: each has
    // to go √2 along the other, and 0.2 more.
    let a = Capsule::new(Vec2::new(-1.0, -1.0), Vec2::ONE, 0.1);
    let b = Capsule::new(Vec2::new(-1.0, 1.0), Vec2::new(1.0, -1.0), 0.1);
    let (a, b) = (a.at(&Vec2::ZERO), b.at(&Vec2::ZERO));
    assert!(a.collides(&b));
    let out = a.penetrates(&b).unwrap();
    assert_close(out.length(), 2f32.sqrt() + 0.2);
    assert_close(out.x.abs(), out.y.abs());
    // Moved by it, they only touch.
    let moved = Capsule::new(Vec2::new(-1.0, -1.0), Vec2::ONE, 0.1);
    let moved = moved.at(&out);
    assert!(moved.collides(&b));
    assert!(moved.penetrates(&b).unwrap().length() < 1e-5);
}

#[test]
fn a_capsule_of_one_point_is_a_ball() {
    let pill = Capsule::new(Vec2::ZERO, Vec2::ZERO, 0.5);
    let ball = Ball::new(0.5);
    let wall = Box2d::new(Vec2::new(0.5, 3.0));
    let at = Transform2d::from_translation(Vec2::new(3.0, 1.0)).with_angle(0.3);
    for vel in [Vec2::X, Vec2::new(2.0, 1.0), Vec2::new(1.0, -3.0)] {
        let from = Vec2::new(0.0, 0.5);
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
fn scaled_and_in_shape2d() {
    // Scaled by 2, it is 6 long and 2 wide.
    let shape = Shape2d::capsule(LYING.a, LYING.b, LYING.radius);
    let twice = ScaleTranslate2d::new(Vec2::ZERO, 2.0);
    let toi = Point
        .at(&Vec2::new(0.0, -3.0))
        .toi(&shape.at(&twice), Vec2::Y);
    assert_eq!(toi, Some(2.0));
    assert_eq!(shape.area(), LYING.area());
    assert_close(LYING.area(), std::f32::consts::PI * 0.25 + 2.0);
}

#[test]
fn a_capsule_runs_over_a_floor_of_tiles() {
    // Upright, falling onto a floor of two boxes side by side, whose top is at y = 0, and
    // running over the seam between them, at x = 2.
    let tile = Box2d::new(Vec2::new(2.0, 1.0));
    let floor = [Vec2::new(0.0, -1.0), Vec2::new(4.0, -1.0)];
    let (mut pos, mut vel) = (Vec2::new(0.0, 1.5), Vec2::new(3.0, 0.0));
    let dt = 1.0 / 60.0;
    for _ in 0..60 {
        vel.y -= 20.0 * dt;
        let obstacles = floor.iter().map(|at| tile.at(at));
        let slide = UPRIGHT.at(&pos).move_and_slide(obstacles, vel, dt);
        pos += slide.moved;
        vel = slide.vel;
    }
    // A second later, it has run 3 and stands on the floor, a skin above it.
    assert!((pos.x - 3.0).abs() < 1e-4, "{pos}");
    assert!(pos.y > 1.0 && pos.y < 1.01, "{pos}");
    assert_eq!(vel.y, 0.0);
}
