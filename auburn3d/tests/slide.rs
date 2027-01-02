//! `move_and_slide`: moves worked out by hand, creases and corners, a character running over the
//! seams of a tiled floor and walking up a curb, and random scenes and a city it must never end
//! up in. `move_and_collide`, and a character standing at the edge of a ledge by it.

use auburn3d::prelude::*;
use std::f32::consts::{FRAC_PI_4, SQRT_2};

/// How far a hit leaves a shape of `size` from what it hit: the skin, 1/256 of its size, and
/// 1/16 of that more.
fn rest(size: f32) -> f32 {
    size / 256.0 * (1.0 + 1.0 / 16.0)
}

#[track_caller]
fn assert_near(got: Vec3, want: Vec3) {
    assert!((got - want).length() < 1e-5, "got {got}, want {want}");
}

/// A floor whose top is at y = 0.
const FLOOR: Box3d = Box3d::new(Vec3::new(10.0, 1.0, 10.0));
const FLOOR_AT: Vec3 = Vec3::new(0.0, -1.0, 0.0);
/// A character 1 wide and deep, and 2 tall.
const PLAYER: Box3d = Box3d::new(Vec3::new(0.5, 1.0, 0.5));
/// A character 1.8 tall, of radius 0.3, as the city's: its feet are 0.9 below its center.
const CAPSULE: Capsule = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
/// A wall whose west face is at x = 3.
const WALL: Box3d = Box3d::new(Vec3::new(1.0, 10.0, 10.0));
const WALL_AT: Vec3 = Vec3::new(4.0, 0.0, 0.0);

#[test]
fn moves_all_the_way_with_nothing_in_the_way() {
    let vel = Vec3::new(3.0, -1.5, 2.0);
    let slide =
        PLAYER
            .at(&Vec3::new(0.0, 5.0, 0.0))
            .move_and_slide([FLOOR.at(&FLOOR_AT)], vel, 2.0);
    assert_eq!(slide.moved, vel * 2.0);
    assert_eq!(slide.vel, vel);
    assert!(slide.hits().is_empty());
}

#[test]
fn falls_onto_a_floor_and_stops_a_skin_above_it() {
    let slide = PLAYER.at(&Vec3::new(0.0, 3.0, 0.0)).move_and_slide(
        [FLOOR.at(&FLOOR_AT)],
        Vec3::new(1.0, -4.0, 0.5),
        1.0,
    );
    // It falls 2 less the skin, in about half the time, and runs on along the floor.
    let skin = 0.5 / 256.0;
    let fell = 2.0 - skin;
    assert_near(slide.moved, Vec3::new(1.0, -fell + rest(0.5) - skin, 0.5));
    assert_eq!(slide.vel, Vec3::new(1.0, 0.0, 0.5));
    let [hit] = slide.hits() else {
        panic!("one hit: {slide:?}");
    };
    assert_eq!((hit.obstacle, hit.normal), (0, Vec3::Y));
    assert!((hit.time - fell / 4.0).abs() < 1e-6, "{hit:?}");
    // Where its bottom face, then a skin above the floor, would touch it.
    assert_near(hit.point, Vec3::new(fell / 4.0, 0.0, fell / 8.0));
}

#[test]
fn a_capsule_falls_onto_a_floor_and_stops_a_skin_above_it() {
    let slide = CAPSULE.at(&Vec3::new(0.0, 3.0, 0.0)).move_and_slide(
        [FLOOR.at(&FLOOR_AT)],
        Vec3::new(1.0, -4.0, 0.0),
        1.0,
    );
    let fell = 2.1 - 0.3 / 256.0;
    assert_near(slide.moved, Vec3::new(1.0, -2.1 + rest(0.3), 0.0));
    assert_eq!(slide.vel, Vec3::new(1.0, 0.0, 0.0));
    let [hit] = slide.hits() else {
        panic!("one hit: {slide:?}");
    };
    assert_eq!(hit.normal, Vec3::Y);
    assert!((hit.time - fell / 4.0).abs() < 1e-6, "{hit:?}");
    // Right below its center.
    assert_near(hit.point, Vec3::new(fell / 4.0, 0.0, 0.0));
}

#[test]
fn slides_along_a_wall() {
    let ball = Ball::new(1.0);
    let slide =
        ball.at(&Vec3::ZERO)
            .move_and_slide([WALL.at(&WALL_AT)], Vec3::new(4.0, 1.0, -1.0), 1.0);
    assert_near(slide.moved, Vec3::new(2.0 - rest(1.0), 1.0, -1.0));
    assert_eq!(slide.vel, Vec3::new(0.0, 1.0, -1.0));
    let [hit] = slide.hits() else {
        panic!("one hit: {slide:?}");
    };
    assert_eq!(hit.normal, Vec3::NEG_X);
    assert!((hit.point.x - 3.0).abs() < 1e-6, "{hit:?}");
}

#[test]
fn stops_against_a_floor_and_a_wall() {
    let obstacles = [FLOOR.at(&FLOOR_AT), WALL.at(&WALL_AT)];
    let slide = PLAYER.at(&Vec3::new(0.0, 1.5, 0.0)).move_and_slide(
        obstacles,
        Vec3::new(5.0, -5.0, 0.0),
        1.0,
    );
    // Against the floor and the wall, a skin from each.
    assert_near(
        slide.moved,
        Vec3::new(2.5 - rest(0.5), -0.5 + rest(0.5), 0.0),
    );
    assert_eq!(slide.vel, Vec3::ZERO);
    let normals: Vec<Vec3> = slide.hits().iter().map(|hit| hit.normal).collect();
    assert_eq!(normals, [Vec3::Y, Vec3::NEG_X]);
}

#[test]
fn slides_along_the_foot_of_a_wall() {
    let obstacles = [FLOOR.at(&FLOOR_AT), WALL.at(&WALL_AT)];
    let slide = PLAYER.at(&Vec3::new(0.0, 1.5, 0.0)).move_and_slide(
        obstacles,
        Vec3::new(5.0, -5.0, 2.0),
        1.0,
    );
    assert_near(
        slide.moved,
        Vec3::new(2.5 - rest(0.5), -0.5 + rest(0.5), 2.0),
    );
    assert_eq!(slide.vel, Vec3::new(0.0, 0.0, 2.0));
    assert_eq!(slide.hits().len(), 2);
}

/// A floor, and a ceiling that slopes down along +x to meet it along z, at x = 3.
fn wedge() -> [(Box3d, Transform3d); 2] {
    let slab = Box3d::new(Vec3::new(10.0, 1.0, 10.0));
    let ceiling = Transform3d::from_rotation(Quat::from_rotation_z(-FRAC_PI_4))
        .with_translation(Vec3::new(3.0, std::f32::consts::SQRT_2, 0.0));
    [
        (slab, Transform3d::from_translation(FLOOR_AT)),
        (slab, ceiling),
    ]
}

#[test]
fn stops_where_sliding_along_one_obstacle_goes_into_another_square_on_to_their_crease() {
    // Sliding right along the floor goes into the ceiling, and their crease is along z, which
    // the move doesn't go along at all.
    let obstacles = wedge();
    let ball = Ball::new(0.25);
    let start = Vec3::new(0.0, 0.5, 0.0);
    let slide = ball.at(&start).move_and_slide(
        obstacles.iter().map(|(b, at)| b.at(at)),
        Vec3::new(10.0, -1.0, 0.0),
        1.0,
    );
    assert_eq!(slide.vel, Vec3::ZERO);
    assert_eq!(slide.hits().len(), 2);
    for (obstacle, (b, at)) in obstacles.iter().enumerate() {
        let end = start + slide.moved;
        assert!(!ball.at(&end).collides(&b.at(at)), "in obstacle {obstacle}");
    }
}

#[test]
fn slides_along_the_crease_of_two_obstacles() {
    // As above, but moving along z too: it goes on along the crease, at what of the move goes
    // along it.
    let obstacles = wedge();
    let ball = Ball::new(0.25);
    let start = Vec3::new(0.0, 0.5, 0.0);
    let slide = ball.at(&start).move_and_slide(
        obstacles.iter().map(|(b, at)| b.at(at)),
        Vec3::new(10.0, -1.0, 2.0),
        1.0,
    );
    assert_near(slide.vel, Vec3::new(0.0, 0.0, 2.0));
    assert!((slide.moved.z - 2.0).abs() < 1e-5, "{slide:?}");
    // The ceiling first, which the ball's top meets as it falls onto the floor.
    let obstacles: Vec<usize> = slide.hits().iter().map(|hit| hit.obstacle).collect();
    assert_eq!(obstacles, [1, 0]);
}

/// Two slopes at `angle` degrees, which meet in a gutter along z, through the origin: each a big
/// box, with its top face through the gutter.
fn gutter(angle: f32) -> [(Box3d, Transform3d); 2] {
    let slab = Box3d::new(Vec3::new(20.0, 1.0, 20.0));
    let angle = angle.to_radians();
    [angle, -angle].map(|angle| {
        let turn = Quat::from_rotation_z(angle);
        (
            slab,
            Transform3d::from_rotation(turn).with_translation(-(turn * Vec3::Y)),
        )
    })
}

#[test]
fn falls_into_a_gutter_and_runs_along_it() {
    // A ball falls onto one slope, slides down it into the other, and on along the gutter where
    // they meet. Between slopes at 60°, sliding along the second would take it into the first,
    // and between slopes at 30°, up the second, back against its fall: in 2D, it stops between
    // both.
    for angle in [60.0, 30.0] {
        let obstacles = gutter(angle);
        let ball = Ball::new(0.5);
        let start = Vec3::new(0.3, 3.0, 0.0);
        let slide = ball.at(&start).move_and_slide(
            obstacles.iter().map(|(b, at)| b.at(at)),
            Vec3::new(0.0, -10.0, 3.0),
            1.0,
        );
        assert_near(slide.vel, Vec3::new(0.0, 0.0, 3.0));
        assert_eq!(slide.hits().len(), 2, "at {angle}°: {slide:?}");
        let end = start + slide.moved;
        // In the gutter, as far along it as the move went: a radius from each slope, by its
        // normal's height up, and a skin more.
        let height = 0.5 / angle.to_radians().cos();
        assert!((end.z - 3.0).abs() < 1e-4, "at {angle}°: at {end}");
        assert!(end.x.abs() < 1e-3, "at {angle}°: at {end}");
        assert!(
            (end.y - height).abs() < 4.0 * rest(0.5),
            "at {angle}°: at {end}"
        );
        for (b, at) in &obstacles {
            assert!(!ball.at(&end).collides(&b.at(at)), "at {angle}°: at {end}");
        }
    }
}

/// A pit with three sides, each a slope at 45°, which meet in a corner at the origin: each a big
/// box, with its top face through the corner.
fn pit() -> [(Box3d, Transform3d); 3] {
    let slab = Box3d::new(Vec3::new(20.0, 1.0, 20.0));
    [0.0, 120.0, 240.0f32].map(|around| {
        let turn = Quat::from_rotation_y(around.to_radians()) * Quat::from_rotation_z(FRAC_PI_4);
        (
            slab,
            Transform3d::from_rotation(turn).with_translation(-(turn * Vec3::Y)),
        )
    })
}

#[test]
fn stops_in_a_corner_of_three_sides() {
    // A ball falls into the pit, slides down one side, across another and into the third, and
    // stops: sliding on would take it up the third, back against its fall.
    let obstacles = pit();
    let ball = Ball::new(0.5);
    let start = Vec3::new(0.2, 3.0, 0.1);
    let slide = ball.at(&start).move_and_slide(
        obstacles.iter().map(|(b, at)| b.at(at)),
        Vec3::new(0.0, -10.0, 0.0),
        1.0,
    );
    assert_eq!(slide.vel, Vec3::ZERO, "{slide:?}");
    let mut hit: Vec<usize> = slide.hits().iter().map(|hit| hit.obstacle).collect();
    hit.sort();
    assert_eq!(hit, [0, 1, 2], "{slide:?}");
    // Under gravity, it settles in the corner: a radius from each side, by its normal's height
    // up, and a skin more, and stays there.
    let (mut pos, mut vel) = (start + slide.moved, Vec3::ZERO);
    for _ in 0..60 {
        vel.y -= 20.0 / 60.0;
        let sides = obstacles.iter().map(|(b, at)| b.at(at));
        let slide = ball.at(&pos).move_and_slide(sides, vel, 1.0 / 60.0);
        pos += slide.moved;
        vel = slide.vel;
    }
    let height = 0.5 / FRAC_PI_4.cos();
    assert_eq!(vel, Vec3::ZERO, "at {pos}");
    assert!(
        (pos - Vec3::new(0.0, height, 0.0)).length() < 4.0 * rest(0.5),
        "at {pos}"
    );
    for (b, at) in &obstacles {
        assert!(!ball.at(&pos).collides(&b.at(at)), "at {pos}");
    }
}

#[test]
fn hits_a_ceiling_and_stops_rising() {
    let ceiling_at = Vec3::new(0.0, 5.0, 0.0);
    let slide = PLAYER.at(&Vec3::ZERO).move_and_slide(
        [FLOOR.at(&ceiling_at)],
        Vec3::new(1.0, 10.0, 0.0),
        1.0,
    );
    assert_eq!(slide.vel, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(slide.hits()[0].normal, Vec3::NEG_Y);
    assert!(
        (slide.moved.y - (3.0 - rest(0.5))).abs() < 1e-5,
        "{slide:?}"
    );
}

#[test]
fn moving_away_from_what_it_touches_is_not_stopped() {
    // Standing on the floor, a skin above it.
    let at = Vec3::new(0.0, 1.0 + rest(0.5), 0.0);
    let floor = [FLOOR.at(&FLOOR_AT)];
    for vel in [
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::new(-2.0, 0.0, 1.0),
        Vec3::new(1.0, 1.0, 1.0),
    ] {
        let slide = PLAYER.at(&at).move_and_slide(floor, vel, 1.0);
        assert_eq!(slide.moved, vel, "at {vel}");
        assert!(slide.hits().is_empty(), "at {vel}");
    }
}

#[test]
fn stands_still_at_rest() {
    let at = Vec3::new(0.0, 1.0 + rest(0.5), 0.0);
    let slide = PLAYER
        .at(&at)
        .move_and_slide([FLOOR.at(&FLOOR_AT)], Vec3::ZERO, 1.0);
    assert_eq!(slide.moved, Vec3::ZERO);
    assert!(slide.hits().is_empty());
}

/// Steps on the floor at `steps_a_second` for a second, under gravity, from `start`: every step
/// hits the floor right below, and leaves it at rest where it started.
fn stands_on_the_floor<S: Shape>(shape: &S, start: Vec3, steps_a_second: f32, name: &str) {
    let dt = 1.0 / steps_a_second;
    let (mut pos, mut vel) = (start, Vec3::ZERO);
    for step in 0..1000 {
        vel.y -= 50.0 * dt;
        let slide = Collider::new(shape, &pos).move_and_slide([FLOOR.at(&FLOOR_AT)], vel, dt);
        pos += slide.moved;
        vel = slide.vel;
        let normals: Vec<Vec3> = slide.hits().iter().map(|hit| hit.normal).collect();
        let at = format!("{name}, {steps_a_second} steps a second, step {step}");
        assert_eq!(normals, [Vec3::Y], "{at}: {slide:?}");
        assert_eq!(vel, Vec3::ZERO, "{at}");
        // Right below it.
        let point = slide.hits()[0].point;
        assert!((point - start.with_y(0.0)).length() < 1e-5, "{at}: {point}");
    }
    assert_near(pos, start);
}

#[test]
fn hits_the_floor_it_stands_on_on_every_step_however_short() {
    // On the shortest steps, gravity pulls the character down by less than a millionth of its
    // size, much less than the skin.
    for steps_a_second in [60.0, 480.0, 960.0, 1920.0, 3840.0, 10_000.0] {
        let player = Box3d::new(Vec3::new(0.4, 0.75, 0.4));
        let start = Vec3::new(0.0, 0.75 + rest(0.4), 0.0);
        stands_on_the_floor(&player, start, steps_a_second, "box");
        let start = Vec3::new(0.0, 0.4 + rest(0.4), 0.0);
        stands_on_the_floor(&Ball::new(0.4), start, steps_a_second, "ball");
        let start = Vec3::new(0.0, 0.9 + rest(0.3), 0.0);
        stands_on_the_floor(&CAPSULE, start, steps_a_second, "capsule");
    }
}

#[test]
fn moves_out_of_what_it_starts_in() {
    // Sunk 0.25 into the floor, it comes out by the shortest way, up, and then falls back onto
    // it.
    let slide = PLAYER.at(&Vec3::new(0.0, 0.75, 0.0)).move_and_slide(
        [FLOOR.at(&FLOOR_AT)],
        Vec3::new(0.0, -1.0, 0.0),
        1.0,
    );
    assert_near(slide.moved, Vec3::new(0.0, 0.25 + rest(0.5), 0.0));
    assert_eq!(slide.hits().len(), 1);
    // Standing on it, at rest, it comes out too, and so does a capsule.
    let slide =
        PLAYER
            .at(&Vec3::new(0.0, 1.0, 0.0))
            .move_and_slide([FLOOR.at(&FLOOR_AT)], Vec3::ZERO, 1.0);
    assert_near(slide.moved, Vec3::new(0.0, rest(0.5), 0.0));
    let slide = CAPSULE.at(&Vec3::new(0.0, 0.8, 0.0)).move_and_slide(
        [FLOOR.at(&FLOOR_AT)],
        Vec3::ZERO,
        1.0,
    );
    assert_near(slide.moved, Vec3::new(0.0, 0.1 + rest(0.3), 0.0));
}

/// A box that starts in a capsule or a segment turned another way comes out of it, the shortest
/// way. The way out took the box, grown by the skin, for a capsule along its diagonal, which was
/// apart from them, and the box stayed in them.
#[test]
fn a_box_moves_out_of_a_turned_capsule_and_a_turned_segment_it_starts_in() {
    let cube = Box3d::cube(0.5);
    let turn = Quat::from_rotation_z(0.5);
    let beam = Capsule::new(Vec3::new(-2.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0), 0.3);
    let wire = Segment::new(Vec3::new(-2.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0));
    let at = |y: f32| Transform3d::from_rotation(turn).with_translation(Vec3::new(0.2, y, 0.0));
    let (beam_at, wire_at) = (at(0.8), at(0.45));
    let (beam, wire) = (beam.at(&beam_at), wire.at(&wire_at));
    for (name, slide, way_out) in [
        (
            "capsule",
            cube.at(&Vec3::ZERO).move_and_slide([beam], Vec3::ZERO, 1.0),
            cube.at(&Vec3::ZERO).penetrates(&beam).unwrap(),
        ),
        (
            "segment",
            cube.at(&Vec3::ZERO).move_and_slide([wire], Vec3::ZERO, 1.0),
            cube.at(&Vec3::ZERO).penetrates(&wire).unwrap(),
        ),
    ] {
        let out = way_out.normalize();
        let want = way_out + out * rest(0.5);
        assert!(
            (slide.moved - want).length() < 1e-5,
            "{name}: {slide:?}, want {want}"
        );
    }
    // Falling onto the segment, it stops by its bottom edge at x = 0.5, as far above it as a
    // hit leaves it, along the normal square on to both.
    let from = Vec3::new(0.0, 5.0, 0.0);
    let cast = cube.at(&from).cast(&wire, Vec3::NEG_Y).unwrap();
    let normal = Vec3::new(-0.5f32.sin(), 0.5f32.cos(), 0.0);
    assert_near(cast.normal, normal);
    let slide = cube
        .at(&from)
        .move_and_collide([wire], Vec3::new(0.0, -10.0, 0.0), 1.0);
    let hit = slide.hits()[0];
    assert_near(hit.normal, normal);
    let fell = cast.time - rest(0.5) / normal.y;
    assert_near(slide.moved, Vec3::new(0.0, -fell, 0.0));
    // On the segment, beside the edge.
    let along = hit.point - wire_at.translation;
    assert!(along.dot(normal).abs() < 1e-5, "{hit:?}");
    assert!(
        (hit.point - cast.point).length() < 2e-3,
        "{hit:?}, {cast:?}"
    );
}

/// A capsule falls onto a segment or a capsule turned another way, by the sweep of its segment,
/// with the skin on its radius, and stands on it, as on a floor.
#[test]
fn a_capsule_lands_on_a_turned_beam_and_a_turned_pipe() {
    // At 45° between x and z, under the capsule's bottom end, at (0.3, 2.4, 0.3).
    let beam = Segment::new(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(2.0, 0.0, 2.0));
    let pipe = Capsule::new(beam.a, beam.b, 0.2);
    let (beam, pipe) = (beam.at(&Vec3::ZERO), pipe.at(&Vec3::ZERO));
    let from = Vec3::new(0.3, 3.0, 0.3);
    let vel = Vec3::new(0.0, -10.0, 0.0);
    for (name, slide, gap, top) in [
        (
            "beam",
            CAPSULE.at(&from).move_and_slide([beam], vel, 1.0),
            2.1,
            0.0,
        ),
        (
            "pipe",
            CAPSULE.at(&from).move_and_slide([pipe], vel, 1.0),
            1.9,
            0.2,
        ),
    ] {
        assert_near(slide.moved, Vec3::new(0.0, rest(0.3) - gap, 0.0));
        assert_near(slide.vel, Vec3::ZERO);
        let [hit] = slide.hits() else {
            panic!("{name}: one hit: {slide:?}");
        };
        assert_near(hit.normal, Vec3::Y);
        assert_near(hit.point, Vec3::new(0.3, top, 0.3));
    }
}

#[test]
fn says_which_obstacle_it_hit() {
    let walls = [
        Vec3::new(-10.0, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 0.0),
        Vec3::new(4.0, 0.0, 0.0),
    ];
    let slide = PLAYER.at(&Vec3::ZERO).move_and_slide(
        walls.iter().map(|at| WALL.at(at)),
        Vec3::new(5.0, 0.0, 0.0),
        1.0,
    );
    assert_eq!(slide.hits()[0].obstacle, 2);
    assert!((slide.hits()[0].time - (2.5 - 0.5 / 256.0) / 5.0).abs() < 1e-6);
}

#[test]
fn hits_an_edge_before_a_face_beyond_it_whatever_their_order() {
    // A ball rolling down at a curb, whose rounded top edge it hits, and a wall beyond it. Its
    // path comes beside the curb's edge before it would hit the wall's face, and the moves find
    // when it hits the edge only once they know when the wall's face is: listed before the wall,
    // and after it.
    let curb = (
        Box3d::new(Vec3::new(0.5, 0.25, 5.0)),
        Vec3::new(1.5, 0.0, 0.0),
    );
    let obstacles = [curb, (WALL, WALL_AT)];
    let (ball, at) = (Ball::new(0.5), Vec3::new(0.0, 0.6, 0.0));
    let ball = ball.at(&at);
    let vel = Vec3::new(5.0, -1.0, 0.0);
    let moved = |stops: bool, obstacles: &[(Box3d, Vec3)]| {
        let obstacles = obstacles.iter().map(|(b, at)| b.at(at));
        if stops {
            ball.move_and_collide(obstacles, vel, 1.0)
        } else {
            ball.move_and_slide(obstacles, vel, 1.0)
        }
    };
    let reversed = [obstacles[1], obstacles[0]];
    for stops in [false, true] {
        let (before, after) = (moved(stops, &obstacles), moved(stops, &reversed));
        let hit = before.hits()[0];
        assert_eq!(hit.obstacle, 0, "{before:?}");
        // On the curb's top west edge, with the normal turned up and back.
        assert!(hit.normal.x < -0.1 && hit.normal.y > 0.1, "{before:?}");
        assert_near(hit.point, Vec3::new(1.0, 0.25, 0.0));
        assert_eq!(after.hits()[0].obstacle, 1, "{after:?}");
        assert_eq!(before.moved, after.moved);
        assert_eq!(before.vel, after.vel);
        let hits = |slide: &Slide| {
            slide
                .hits()
                .iter()
                .map(|hit| (hit.time, hit.normal))
                .collect()
        };
        let hits: (Vec<_>, Vec<_>) = (hits(&before), hits(&after));
        assert_eq!(hits.0, hits.1);
    }
}

#[test]
fn a_point_slides_with_no_skin() {
    let slide =
        Point
            .at(&Vec3::ZERO)
            .move_and_slide([WALL.at(&WALL_AT)], Vec3::new(4.0, 2.0, 1.0), 1.0);
    assert_near(slide.moved, Vec3::new(3.0, 2.0, 1.0));
    assert_eq!(slide.vel, Vec3::new(0.0, 2.0, 1.0));
}

#[test]
fn slides_down_a_slope() {
    // A slope at 30°, through the origin, and a ball, a box and a capsule resting on it, the box
    // and the capsule turned with it, sliding down.
    let angle = 30f32.to_radians();
    let turn = Quat::from_rotation_z(angle);
    let normal = turn * Vec3::Y;
    let down = turn * Vec3::NEG_X;
    let slope = Box3d::new(Vec3::new(50.0, 1.0, 50.0));
    let slope_at = Transform3d::from_rotation(turn).with_translation(-normal);
    let gravity = Vec3::new(0.0, -4.0, 0.0);
    let along = gravity.dot(down) * down;
    let place = |height: f32, size: f32| {
        Transform3d::from_rotation(turn).with_translation(normal * (height + rest(size)))
    };
    let check = |name: &str, place: Transform3d, slide: Slide, collides: bool| {
        assert!((slide.vel - along).length() < 1e-4, "{name}: {slide:?}");
        assert!((slide.moved - along).length() < 1e-3, "{name}: {slide:?}");
        assert!(
            (slide.hits()[0].normal - normal).length() < 1e-4,
            "{name}: {slide:?}"
        );
        assert!(!collides, "{name} at {}", place.translation + slide.moved);
    };
    let slope = [slope.at(&slope_at)];
    let ball = Ball::new(0.5);
    let at = place(0.5, 0.5);
    let slide = ball.at(&at).move_and_slide(slope, gravity, 1.0);
    let end = at.with_translation(at.translation + slide.moved);
    check("ball", at, slide, ball.at(&end).collides(&slope[0]));
    let cube = Box3d::cube(0.5);
    let at = place(0.5, 0.5);
    let slide = cube.at(&at).move_and_slide(slope, gravity, 1.0);
    let end = at.with_translation(at.translation + slide.moved);
    check("box", at, slide, cube.at(&end).collides(&slope[0]));
    let at = place(0.9, 0.3);
    let slide = CAPSULE.at(&at).move_and_slide(slope, gravity, 1.0);
    let end = at.with_translation(at.translation + slide.moved);
    check("capsule", at, slide, CAPSULE.at(&end).collides(&slope[0]));
}

/// A ball's and a capsule's casts against a polyhedron take its test of their cores, a point and a
/// segment, grown by the skin: they slide down a slope that is the corners of a box as they do down
/// the box.
#[test]
fn slides_down_a_polyhedron() {
    let turn = Quat::from_rotation_z(30f32.to_radians());
    let normal = turn * Vec3::Y;
    let down = turn * Vec3::NEG_X;
    let slope = Poly3d::from(Box3d::new(Vec3::new(50.0, 1.0, 50.0)));
    let slope_at = Transform3d::from_rotation(turn).with_translation(-normal);
    let gravity = Vec3::new(0.0, -4.0, 0.0);
    let along = gravity.dot(down) * down;
    let ball = Ball::new(0.5);
    let at = normal * (0.5 + rest(0.5));
    let slope = [slope.at(&slope_at)];
    let slide = ball.at(&at).move_and_slide(slope, gravity, 1.0);
    assert!((slide.vel - along).length() < 1e-4, "{slide:?}");
    assert!((slide.moved - along).length() < 1e-3, "{slide:?}");
    assert!(
        (slide.hits()[0].normal - normal).length() < 1e-4,
        "{slide:?}"
    );
    assert!(!ball.at(&(at + slide.moved)).collides(&slope[0]));
    let at = Transform3d::from_rotation(turn).with_translation(normal * (0.9 + rest(0.3)));
    let slide = CAPSULE.at(&at).move_and_slide(slope, gravity, 1.0);
    assert!((slide.vel - along).length() < 1e-4, "{slide:?}");
    assert!((slide.moved - along).length() < 1e-3, "{slide:?}");
    assert!(
        (slide.hits()[0].normal - normal).length() < 1e-4,
        "{slide:?}"
    );
    let end = at.with_translation(at.translation + slide.moved);
    assert!(!CAPSULE.at(&end).collides(&slope[0]));
}

/// A capsule's casts against a box turned another way take the sweep of its segment, grown by
/// the skin: an upright character lands on a slope and slides down it, as one turned with the
/// slope does.
#[test]
fn an_upright_capsule_lands_on_a_slope_and_slides_down_it() {
    let turn = Quat::from_rotation_z(30f32.to_radians());
    let normal = turn * Vec3::Y;
    let down = turn * Vec3::NEG_X;
    let slope = Box3d::new(Vec3::new(50.0, 1.0, 50.0));
    let slope_at = Transform3d::from_rotation(turn).with_translation(-normal);
    let slope = [slope.at(&slope_at)];
    let gravity = Vec3::new(0.0, -4.0, 0.0);
    let along = gravity.dot(down) * down;
    // Resting on it by its bottom end, whose center is its radius and what a hit leaves above
    // the slope.
    let at = normal * (0.3 + rest(0.3)) + Vec3::new(0.0, 0.6, 0.0);
    let slide = CAPSULE.at(&at).move_and_slide(slope, gravity, 1.0);
    assert!((slide.vel - along).length() < 1e-4, "{slide:?}");
    assert!((slide.moved - along).length() < 1e-3, "{slide:?}");
    assert!(
        (slide.hits()[0].normal - normal).length() < 1e-4,
        "{slide:?}"
    );
    assert!(!CAPSULE.at(&(at + slide.moved)).collides(&slope[0]));
    // Falling from 5 above the slope's middle: its bottom end's center, at (0, y), is its radius
    // and the skin above the slope once y cos 30° is that.
    let skin = 0.3 / 256.0;
    let fell = 4.4 - (0.3 + skin) / normal.y;
    let start = Vec3::new(0.0, 5.0, 0.0);
    let slide = CAPSULE.at(&start).move_and_slide(slope, gravity, 2.0);
    let hit = slide.hits()[0];
    assert!((hit.time - fell / 4.0).abs() < 1e-5, "{hit:?}");
    assert!((hit.normal - normal).length() < 1e-4, "{hit:?}");
    // Where its bottom end, then a skin above the slope, would touch it.
    let touch = Vec3::new(0.0, 4.4 - fell, 0.0) - normal * (0.3 + skin);
    assert!((hit.point - touch).length() < 1e-4, "{hit:?}");
    assert!((slide.vel - along).length() < 1e-4, "{slide:?}");
    assert!(!CAPSULE.at(&(start + slide.moved)).collides(&slope[0]));
}

/// A box grown by the skin is a box rounded by it, so a box's cast against a capsule turned
/// another way is the capsule's against it, the other way round, with the skin on its radius.
#[test]
fn a_turned_crate_falls_onto_a_capsule() {
    // A cube 1 wide, turned by 45° about z, falls by its bottom edge, 0.5 √2 below its center,
    // onto the top of an upright capsule, at y = 0.9.
    let crate_at = Transform3d::from_rotation(Quat::from_rotation_z(FRAC_PI_4))
        .with_translation(Vec3::new(0.0, 5.0, 0.0));
    let cube = Box3d::cube(0.5);
    let slide = cube.at(&crate_at).move_and_slide(
        [CAPSULE.at(&Vec3::ZERO)],
        Vec3::new(0.0, -4.0, 0.0),
        2.0,
    );
    let skin = 0.5 / 256.0;
    let fell = 4.1 - 0.5 * SQRT_2 - skin;
    assert!(
        (slide.moved - Vec3::new(0.0, -fell + rest(0.5) - skin, 0.0)).length() < 1e-5,
        "{slide:?}"
    );
    assert!(slide.vel.length() < 1e-5, "{slide:?}");
    // The normal is up within a rounding, as the crate is turned, and what that leaves of the
    // move may touch the capsule again.
    let hit = slide.hits()[0];
    assert!((hit.normal - Vec3::Y).length() < 1e-5, "{hit:?}");
    assert!((hit.time - fell / 4.0).abs() < 1e-5, "{hit:?}");
    // Where its bottom edge, then a skin above the capsule's top, would touch it.
    assert!(
        (hit.point - Vec3::new(0.0, 0.9, 0.0)).length() < 1e-5,
        "{hit:?}"
    );
}

#[test]
fn moves_along_a_turned_corridor_barely_wider_than_it() {
    // A ball in a corridor 1.5 skins wider than it, turned to many angles, so that it is always
    // within the skin of the floor or the ceiling, and moving along it. Rounding leaves its
    // velocity going a little into one or the other, or away.
    let ball = Ball::new(0.5);
    let skin = 0.5 / 256.0;
    let side = Box3d::new(Vec3::new(50.0, 1.0, 50.0));
    for i in 0..64 {
        let i = i as f32;
        let turn = Quat::from_rotation_y(i * 0.21)
            * Quat::from_rotation_x(i * 0.37)
            * Quat::from_rotation_z(i * 0.1 - 3.2);
        let (along, normal) = (turn * Vec3::new(0.6, 0.0, 0.8), turn * Vec3::Y);
        let floor_at = Transform3d::from_rotation(turn).with_translation(-normal);
        let ceiling_at =
            Transform3d::from_rotation(turn).with_translation(normal * (1.0 + 1.5 * skin + 1.0));
        let start = normal * (0.5 + 0.75 * skin);
        let obstacles = [side.at(&floor_at), side.at(&ceiling_at)];
        let vel = along * 3.0;
        let slide = ball.at(&start).move_and_slide(obstacles, vel, 1.0);
        let off = slide.moved - vel;
        assert!(off.dot(along).abs() < 1e-4, "at {i}: {slide:?}");
        assert!(off.dot(normal).abs() < skin, "at {i}: {slide:?}");
    }
}

/// A walker pressed between two obstacles that are nearly opposed: in the crease of two walls,
/// and at a gap between two, whose upright edges, rounded by the skin, make such a crease. A step
/// up to one obstacle's skin and back from it, along its normal, goes into the other's skin by
/// nearly as much, so a walker that made one on every step sank into the first of the two.
mod pressed_between_two {
    use super::*;

    const SKIN: f32 = 0.3 / 256.0;

    /// The way out of the crease along the leaning wall's face, `angle` from the other's, and the
    /// way into that wall.
    fn leaning(angle: f32) -> (Vec3, Vec3) {
        (
            Vec3::new(angle.cos(), 0.0, angle.sin()),
            Vec3::new(-angle.sin(), 0.0, angle.cos()),
        )
    }

    /// Two walls `angle` apart, whose faces meet along y, through the origin: one's is z = 0, and
    /// the other's leans over it. `leaning_first` says which comes first among the obstacles.
    fn walls(angle: f32, leaning_first: bool) -> [(Box3d, Transform3d); 2] {
        let wall = Box3d::new(Vec3::new(40.0, 1.75, 0.25));
        let (along, into) = leaning(angle);
        let flat = (
            wall,
            Transform3d::from_translation(Vec3::new(30.0, 0.0, -0.25)),
        );
        let leaning = (
            wall,
            Transform3d::from_rotation(Quat::from_rotation_y(-angle))
                .with_translation(along * 40.0 + into * 0.25),
        );
        if leaning_first {
            [leaning, flat]
        } else {
            [flat, leaning]
        }
    }

    /// How far within the skin of either wall the walker is at `pos`, at most: under 0, beyond
    /// both.
    fn within(pos: Vec3, angle: f32) -> f32 {
        let (_, into) = leaning(angle);
        0.3 + SKIN - pos.z.min(-pos.dot(into))
    }

    /// Where a skin off both walls stops the walker, along x, and 0.3 short of there.
    fn stop_and_start(angle: f32) -> (f32, Vec3) {
        let half = (0.5 * angle).tan();
        let stop = (0.3 + SKIN) / half;
        (stop, Vec3::new(stop + 0.3, 0.0, (stop + 0.3) * half))
    }

    #[test]
    fn held_in_a_crease_for_a_minute_it_stays_out_of_both_walls() {
        // It sank into the wall that came first, on every walk whose way led away from that one
        // and into the other: within a minute, 8 skins between walls 0.08 rad apart, 35 at 0.04
        // and 101 at 0.02, still going.
        for angle in [0.3, 0.15, 0.08, 0.04, 0.02] {
            let (stop, start) = stop_and_start(angle);
            let (along, into) = leaning(angle);
            // Along either wall and a little away from it, into the other, with the walls either
            // way round.
            let flat = Vec3::new(-3.0, 0.0, 0.01);
            let leant = along * -3.0 - into * 0.01;
            for (vel, leaning_first) in [(flat, false), (flat, true), (leant, false), (leant, true)]
            {
                for steps_a_second in [60.0, 144.0] {
                    let obstacles = walls(angle, leaning_first);
                    let scene = format!(
                        "{angle} rad, at {vel}, {steps_a_second} steps a second, the leaning wall \
                         first: {leaning_first}"
                    );
                    let mut pos = start;
                    for step in 0..(60.0 * steps_a_second) as usize {
                        let obstacles = obstacles.iter().map(|(b, at)| b.at(at));
                        let slide =
                            CAPSULE
                                .at(&pos)
                                .move_and_slide(obstacles, vel, 1.0 / steps_a_second);
                        pos += slide.moved;
                        let deep = within(pos, angle);
                        assert!(
                            deep < SKIN / 8.0,
                            "{scene}, step {step}: {} skins in a skin, at {pos}",
                            deep / SKIN
                        );
                    }
                    // And it got there.
                    assert!(pos.x < stop + 0.05, "{scene}: at {pos}");
                }
            }
        }
    }

    #[test]
    fn pressed_into_a_crease_another_way_on_every_step_it_stays_out_of_both_walls() {
        // On a floor, under gravity, with the three every way round: at a lean and a speed that
        // change on every step, and on every third walk, in for a few steps and out for a few.
        let mut rng = Rng(3);
        let floor = (
            Box3d::new(Vec3::new(60.0, 0.5, 60.0)),
            Transform3d::from_translation(Vec3::new(20.0, -1.4 - rest(0.3), 0.0)),
        );
        for angle in [0.3, 0.08, 0.02] {
            let (_, start) = stop_and_start(angle);
            for walk in 0..12 {
                let [first, second] = walls(angle, walk % 2 == 1);
                let obstacles = match walk % 3 {
                    0 => [first, second, floor],
                    1 => [floor, first, second],
                    _ => [first, floor, second],
                };
                let dt = if walk % 4 < 2 {
                    1.0 / 60.0
                } else {
                    1.0 / 144.0
                };
                // Into the crease, at any lean between the two walls' and a little past each.
                let (lean, speed) = (rng.range(-0.5, 0.5 + angle), rng.range(1.0, 6.0));
                let (mut pos, mut fall) = (start, 0.0);
                for step in 0..2000 {
                    let back = walk % 3 == 2 && step / 7 % 2 == 1;
                    let lean = lean + rng.range(-0.3, 0.3) + if back { 3.1 } else { 0.0 };
                    let run = Vec3::new(-lean.cos(), 0.0, -lean.sin()) * speed;
                    fall -= 20.0 * dt;
                    let vel = (run * rng.range(0.5, 1.5)).with_y(fall);
                    let obstacles = obstacles.iter().map(|(b, at)| b.at(at));
                    let slide = CAPSULE.at(&pos).move_and_slide(obstacles, vel, dt);
                    pos += slide.moved;
                    fall = slide.vel.y;
                    let deep = within(pos, angle);
                    assert!(
                        deep < SKIN / 8.0,
                        "{angle} rad, walk {walk}, step {step}: {} skins in a skin, at {pos}",
                        deep / SKIN
                    );
                }
            }
        }
    }

    #[test]
    fn beside_a_planter_as_far_from_a_wall_as_it_is_wide_it_stays_out_of_the_wall() {
        // The city's walker, in a pocket between a wall and a planter 0.6 from it, with the floor
        // and a wall across: the planter's upright edge is 0.125 rad from the wall where the skin
        // rounds it. It was 1 mm inside the wall after 60 steps, and past the planter after 100.
        let boxes = [
            (Vec3::new(5.0, 1.75, 0.1), Vec3::new(26.6, 201.75, 19.1)),
            (Vec3::new(0.6, 0.25, 0.6), Vec3::new(30.5, 200.25, 20.4)),
            (Vec3::new(32.0, 0.125, 14.0), Vec3::new(0.0, 199.875, 18.0)),
            (Vec3::new(0.2, 2.0, 32.0), Vec3::new(31.8, 201.75, 0.0)),
        ]
        .map(|(half, at)| (Box3d::new(half), at));
        let mut pos = Vec3::new(31.1287, 200.90125, 19.5001);
        let vel = Vec3::new(-3.989, 0.0, 0.2955);
        for step in 0..600 {
            // A slide, and a move down onto the floor.
            let obstacles = boxes.iter().map(|(b, at)| b.at(at));
            let walker = CAPSULE.at(&pos);
            pos += walker
                .move_and_slide(obstacles.clone(), vel, 1.0 / 60.0)
                .moved;
            let walker = CAPSULE.at(&pos);
            pos += walker
                .move_and_collide(obstacles, Vec3::NEG_Y * 0.6, 1.0)
                .moved;
            for (i, (b, at)) in boxes.iter().enumerate() {
                assert!(
                    !CAPSULE.at(&pos).collides(&b.at(at)),
                    "step {step}: in box {i}, at {pos}"
                );
            }
            // Not past the planter's edge, at x = 31.1.
            assert!(pos.x > 31.1, "step {step}: at {pos}");
        }
    }

    /// Where the walker ends, pressed for 3 s into a corridor along -x between two walls, whose
    /// mouth is at x = 0 and which is `wider` skins wider than the walker, from 0.5 in front of
    /// the mouth and `side` off its middle, at 3 and `lean` off the corridor's way, with all of it
    /// moved by `at`: and whether it ever was in a wall.
    fn into_a_corridor(at: Vec3, wider: f32, side: f32, lean: f32, dt: f32) -> (Vec3, bool) {
        let gap = 0.6 + wider * SKIN;
        let wall = Box3d::new(Vec3::new(2.0, 1.75, 10.0));
        let walls = [
            at + Vec3::new(-2.0, 0.0, -10.0),
            at + Vec3::new(-2.0, 0.0, gap + 10.0),
        ];
        let vel = Vec3::new(-lean.cos(), 0.0, -lean.sin()) * 3.0;
        let mut pos = at + Vec3::new(0.5, 0.0, 0.5 * gap + side);
        let mut inside = false;
        for _ in 0..(3.0 / dt) as usize {
            let obstacles = walls.iter().map(|at| wall.at(at));
            pos += CAPSULE.at(&pos).move_and_slide(obstacles, vel, dt).moved;
            inside |= walls
                .iter()
                .any(|at| CAPSULE.at(&pos).collides(&wall.at(at)));
        }
        (pos - at, inside)
    }

    /// The walks that [`into_a_corridor`] makes: how far off the middle of the mouth, at what
    /// lean, and the step.
    fn walks(sides: f32) -> impl Iterator<Item = (f32, f32, f32)> {
        (0..40).map(move |i| {
            let i = i as f32;
            let dt = if i % 2.0 == 0.0 {
                1.0 / 60.0
            } else {
                1.0 / 144.0
            };
            (sides * (i * 0.37).sin(), 0.5 * (i * 0.61).sin(), dt)
        })
    }

    #[test]
    fn gets_into_no_gap_less_than_2_skins_wider_than_it() {
        // With its skin, it is 2 skins wider than itself. Sinking into a wall at the mouth, it got
        // into gaps 1 to 2 skins wider at the origin, on a third of these walks, and 200 out, into
        // one as wide as itself.
        for at in [Vec3::ZERO, Vec3::new(30.0, 200.0, 19.0)] {
            for wider in [0.0, 1.0, 1.5, 1.9] {
                for (side, lean, dt) in walks(0.4) {
                    let (end, inside) = into_a_corridor(at, wider, side, lean, dt);
                    let walk = format!("{wider} skins wider, at {at}, from {side} at {lean}");
                    assert!(end.x > -0.1, "{walk}: it ends at {end}");
                    assert!(!inside, "{walk}: it was in a wall");
                }
            }
        }
    }

    #[test]
    fn goes_through_a_gap_2_25_skins_wider_than_it() {
        // A step back from each wall, and as much again, which is how far off one it touches it
        // already: from in front of the mouth, at any lean, it goes in and out of the far end, 4
        // on.
        for at in [Vec3::ZERO, Vec3::new(30.0, 200.0, 19.0)] {
            for wider in [2.25, 2.5, 4.0] {
                for (side, lean, dt) in walks(0.0) {
                    let (end, inside) = into_a_corridor(at, wider, side, lean, dt);
                    let walk = format!("{wider} skins wider, at {at}, at {lean}");
                    assert!(end.x < -4.3, "{walk}: it ends at {end}");
                    assert!(!inside, "{walk}: it was in a wall");
                }
            }
        }
    }
}

/// A character runs and falls over floors and walls of tiles, cubes side by side, for a few
/// seconds of 60 steps each: the seams between them never stop it.
mod tiles {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const TILE: Box3d = Box3d::cube(0.5);

    /// A floor of `n` by `m` tiles of side 1, along x and z from the origin, with tops at y = 0.
    fn floor(n: usize, m: usize) -> Vec<Vec3> {
        (0..n)
            .flat_map(|i| (0..m).map(move |j| Vec3::new(i as f32 + 0.5, -0.5, j as f32 + 0.5)))
            .collect()
    }

    /// Runs `shape` at `run` across the floor from `at`, with gravity pulling it down at 30,
    /// for `n` steps of 1/60 s: where it ends, and whether every step after the first
    /// `landing` hit only the floor's top, and nothing else, below the shape or where the step
    /// took it. It moves against the tiles nearby, as a game would.
    fn run<S: Shape>(
        shape: &S,
        at: Vec3,
        run: Vec3,
        tiles: &[Vec3],
        landing: usize,
        n: usize,
    ) -> Vec3 {
        let reach = shape.support(run).dot(run.normalize()) + run.length() * DT;
        let (mut pos, mut vel) = (at, run);
        for step in 0..n {
            let from = pos;
            vel = run.with_y(vel.y - 30.0 * DT);
            let nearby = tiles
                .iter()
                .filter(|at| (**at - pos).with_y(0.0).abs().max_element() < 3.0)
                .map(|at| TILE.at(at));
            let slide = Collider::new(shape, &pos).move_and_slide(nearby, vel, DT);
            pos += slide.moved;
            vel = slide.vel;
            if step >= landing {
                let at = format!("step {step}, at {pos}: {slide:?}");
                let [hit] = slide.hits() else {
                    panic!("one hit, {at}");
                };
                assert_eq!(hit.normal, Vec3::Y, "{at}");
                assert_eq!(vel, run, "{at}");
                let ran = slide.moved.with_y(0.0) - run * DT;
                assert!(ran.length() < 1e-6, "{at}");
                assert!(hit.point.y.abs() <= 1e-5, "{at}");
                assert!((hit.point - from).with_y(0.0).length() <= reach, "{at}");
            }
        }
        pos
    }

    #[test]
    fn a_box_runs_over_the_seams_of_a_floor() {
        let tiles = floor(60, 60);
        for (start, landing) in [(1.0, 0), (1.0 + 1e-6, 1), (2.0, 20)] {
            // Along a seam, over the corners where four tiles meet, and across seams at a slant.
            for (from, vel) in [
                (Vec3::new(1.0, start, 5.0), Vec3::new(5.0, 0.0, 0.0)),
                (Vec3::new(1.0, start, 1.0), Vec3::new(4.0, 0.0, 3.0)),
            ] {
                let end = run(&PLAYER, from, vel, &tiles, landing, 600);
                // For 10 seconds.
                let want = from + vel * 10.0;
                assert!(
                    (end - want).with_y(0.0).length() < 1e-3,
                    "from {from}: at {end}"
                );
                assert!(
                    (end.y - 1.0).abs() < 2.0 * rest(0.5),
                    "from {from}: at {end}"
                );
            }
        }
    }

    #[test]
    fn a_ball_and_a_capsule_run_over_the_seams_of_a_floor() {
        let tiles = floor(60, 60);
        let vel = Vec3::new(4.0, 0.0, 3.0);
        let end = run(
            &Ball::new(0.5),
            Vec3::new(1.0, 0.5, 1.0),
            vel,
            &tiles,
            0,
            600,
        );
        assert!(
            (end - Vec3::new(41.0, 0.5 + rest(0.5), 31.0)).length() < 1e-3,
            "at {end}"
        );
        let end = run(
            &CAPSULE,
            Vec3::new(1.0, 0.9, 5.0),
            Vec3::X * 5.0,
            &tiles,
            0,
            600,
        );
        assert!(
            (end - Vec3::new(51.0, 0.9 + rest(0.3), 5.0)).length() < 1e-3,
            "at {end}"
        );
    }

    #[test]
    fn slides_up_and_down_along_a_wall_of_tiles() {
        // A wall of tiles, with its west face at x = 0, and a character pushed into it as it
        // rises and falls past the seams, and along them, as in a game seen from above.
        let wall: Vec<Vec3> = (0..40)
            .flat_map(|i| (0..8).map(move |j| Vec3::new(0.5, i as f32 - 20.0, j as f32 - 4.0)))
            .collect();
        let mut pos = Vec3::new(-0.5, 0.0, 0.0);
        for step in 0..600 {
            let up = if (step / 100) % 2 == 0 { 3.0 } else { -3.0 };
            let vel = Vec3::new(1.0, up, 0.5 * up);
            let slide = PLAYER
                .at(&pos)
                .move_and_slide(wall.iter().map(|at| TILE.at(at)), vel, DT);
            pos += slide.moved;
            let normals: Vec<Vec3> = slide.hits().iter().map(|hit| hit.normal).collect();
            assert_eq!(normals, [Vec3::NEG_X], "step {step}, at {pos}");
            assert_eq!(slide.vel, vel.with_x(0.0), "step {step}, at {pos}");
            assert!(
                (slide.moved - vel.with_x(0.0) * DT).with_x(0.0).length() < 1e-5,
                "step {step}, at {pos}"
            );
        }
    }
}

/// `move_and_collide`: `move_and_slide` stopped at its first hit, back along `vel` from it, and a
/// character stood at the edge of a ledge by it.
mod stopping_at_the_first_hit {
    use super::*;

    #[test]
    fn moves_all_the_way_with_nothing_in_the_way() {
        let vel = Vec3::new(3.0, -1.5, 2.0);
        let moved =
            PLAYER
                .at(&Vec3::new(0.0, 5.0, 0.0))
                .move_and_collide([FLOOR.at(&FLOOR_AT)], vel, 2.0);
        assert_eq!(moved.moved, vel * 2.0);
        assert_eq!(moved.vel, vel);
        assert!(moved.hits().is_empty());
    }

    #[test]
    fn stops_above_a_floor_on_the_way_it_came() {
        // Falling onto the floor at a slant, it stops as far above it as `move_and_slide` leaves
        // it, but on the line it moved along, and keeps what of `vel` goes along the floor.
        let vel = Vec3::new(1.0, -4.0, 0.5);
        let moved =
            PLAYER
                .at(&Vec3::new(0.0, 3.0, 0.0))
                .move_and_collide([FLOOR.at(&FLOOR_AT)], vel, 1.0);
        assert_near(moved.moved, vel * (2.0 - rest(0.5)) / 4.0);
        assert_eq!(moved.vel, Vec3::new(1.0, 0.0, 0.5));
        let [hit] = moved.hits() else {
            panic!("one hit: {moved:?}");
        };
        assert_eq!((hit.obstacle, hit.normal), (0, Vec3::Y));
        // It hit when it reached the skin, a little further on, and touched the floor there but
        // for the skin, as `move_and_slide`'s hit has it.
        let fell = 2.0 - 0.5 / 256.0;
        assert!((hit.time - fell / 4.0).abs() < 1e-6, "{hit:?}");
        assert_near(hit.point, Vec3::new(fell / 4.0, 0.0, fell / 8.0));
    }

    #[test]
    fn stops_at_the_first_of_the_obstacles_in_its_way() {
        // It would reach the wall at 5 too, whether that comes before the one at 4 or after it.
        for (walls, first) in [([-10.0, 5.0, 10.0, 4.0], 3), ([-10.0, 4.0, 10.0, 5.0], 1)] {
            let walls = walls.map(|x| Vec3::new(x, 0.0, 0.0));
            let moved = PLAYER.at(&Vec3::ZERO).move_and_collide(
                walls.iter().map(|at| WALL.at(at)),
                Vec3::new(5.0, 0.0, 0.0),
                1.0,
            );
            assert_near(moved.moved, Vec3::new(2.5 - rest(0.5), 0.0, 0.0));
            assert_eq!(moved.vel, Vec3::ZERO);
            let [hit] = moved.hits() else {
                panic!("one hit: {moved:?}");
            };
            assert_eq!((hit.obstacle, hit.normal), (first, Vec3::NEG_X));
        }
    }

    #[test]
    fn moves_out_of_what_it_starts_in() {
        // Sunk 0.25 into the floor, it comes out by the shortest way, up, as `move_and_slide`
        // does, at rest, and moving along the floor.
        let at = Vec3::new(0.0, 0.75, 0.0);
        for vel in [Vec3::ZERO, Vec3::X] {
            let moved = PLAYER
                .at(&at)
                .move_and_collide([FLOOR.at(&FLOOR_AT)], vel, 1.0);
            assert_near(moved.moved, Vec3::new(0.0, 0.25 + rest(0.5), 0.0) + vel);
            assert!(moved.hits().is_empty(), "{moved:?}");
        }
    }

    #[test]
    fn goes_no_nearer_to_what_it_is_nearer_than_a_hit_leaves_it() {
        // Beyond the skin by half as much as a hit leaves it, it stays where it is, though it
        // moves down, whether the move would take it into the skin or not.
        let skin = 0.5 / 256.0;
        let at = Vec3::new(0.0, 1.0 + skin * (1.0 + 1.0 / 32.0), 0.0);
        for vel in [Vec3::new(1.0, -1.0, 0.0), Vec3::new(1.0, -1.0, 0.0) * 1e-6] {
            let moved = PLAYER
                .at(&at)
                .move_and_collide([FLOOR.at(&FLOOR_AT)], vel, 1.0);
            assert_eq!(moved.moved, Vec3::ZERO, "at {vel}");
            assert_eq!(moved.vel, vel.with_y(0.0), "at {vel}");
            let [hit] = moved.hits() else {
                panic!("one hit: {moved:?}");
            };
            assert_eq!(hit.normal, Vec3::Y, "at {vel}");
            assert_near(hit.point.with_x(0.0), Vec3::ZERO);
        }
    }

    const DT: f32 = 1.0 / 60.0;

    /// A ledge whose top is at y = 0, and whose edge is along z, at x = 0.
    const LEDGE: Box3d = Box3d::new(Vec3::new(50.0, 50.0, 100.0));
    const LEDGE_AT: Vec3 = Vec3::new(-50.0, -50.0, 0.0);

    /// A step of a character as the city's walker: along the ground at `along` by
    /// `move_and_slide`, with nothing pulling it down, and then down onto the ground by
    /// `move_and_collide`, if it lands on something that faces up.
    fn walk(pos: Vec3, along: Vec3) -> Option<Vec3> {
        let pos = pos
            + CAPSULE
                .at(&pos)
                .move_and_slide([LEDGE.at(&LEDGE_AT)], along, DT)
                .moved;
        let down =
            CAPSULE
                .at(&pos)
                .move_and_collide([LEDGE.at(&LEDGE_AT)], Vec3::NEG_Y * 0.35, 1.0);
        let lands = down.hits().first().is_some_and(|hit| hit.normal.y > 0.05);
        lands.then_some(pos + down.moved)
    }

    #[test]
    fn a_character_stands_at_the_edge_of_a_ledge() {
        // Its center 0.2 past the edge, for a minute at rest, it moves only down, onto the edge,
        // and walking along the edge, never across it.
        let start = Vec3::new(0.2, 0.9, 0.0);
        let landed = walk(start, Vec3::ZERO).unwrap();
        assert_eq!(landed.with_y(0.0), start.with_y(0.0));
        for along in [0.0, 1.0] {
            let mut pos = landed;
            for step in 0..3600 {
                pos = walk(pos, Vec3::Z * along).unwrap_or_else(|| panic!("step {step}: {pos}"));
                assert_eq!(pos.x, 0.2, "step {step}");
                assert!((pos.y - landed.y).abs() < 1e-6, "step {step}: {pos}");
            }
            assert!((pos.z - along * 60.0).abs() < 1e-3, "{pos}");
        }
    }

    #[test]
    fn a_character_stood_on_a_ledge_by_a_cast_creeps_off_its_edge() {
        // A cast down leaves it touching the edge, within the skin, and the next move moves it
        // out the shortest way, outwards along the edge's slanted normal: a little on every
        // step, until it is off, in less than 2 s.
        let mut pos = Vec3::new(0.2, 0.9, 0.0);
        let mut steps = 0;
        loop {
            let ledge = LEDGE.at(&LEDGE_AT);
            pos += CAPSULE
                .at(&pos)
                .move_and_slide([ledge], Vec3::ZERO, DT)
                .moved;
            match CAPSULE.at(&pos).cast(&ledge, Vec3::NEG_Y) {
                Some(hit) if hit.normal.y > 0.05 && hit.time <= 0.35 => pos.y -= hit.time,
                _ => break,
            }
            steps += 1;
            assert!(steps < 120, "{pos}");
        }
        assert!(pos.x > 0.3, "after {steps} steps: {pos}");
    }
}

/// A capsule character, as the city's, walking by one `move_and_slide` a step under gravity:
/// up a curb by its rounded bottom, and up a step too tall for that, by a step a game builds on
/// top from the hits' normals.
mod walking {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const GRAVITY: f32 = 20.0;
    /// The sidewalk's top, above the road at y = 0.
    const CURB: f32 = 0.15;
    /// From the capsule's center to its feet.
    const HALF_HEIGHT: f32 = 0.9;

    /// The road, and a sidewalk on it, for z below -5.
    fn street() -> [(Box3d, Vec3); 2] {
        let road = (
            Box3d::new(Vec3::new(50.0, 1.0, 50.0)),
            Vec3::new(0.0, -1.0, 0.0),
        );
        let sidewalk = (
            Box3d::new(Vec3::new(50.0, 0.5 + 0.5 * CURB, 20.0)),
            Vec3::new(0.0, 0.5 * CURB - 0.5, -25.0),
        );
        [road, sidewalk]
    }

    /// A step of `shape` at `pos` and `vel`, walking at `wish` along the ground: where it ends,
    /// its velocity, and whether it stands on something. It keeps what of `Slide::vel` goes up or
    /// down, but drops what goes up while it stands, as the docs say.
    fn step<S: Shape>(
        shape: &S,
        solids: &[(Box3d, Vec3)],
        pos: Vec3,
        vel: Vec3,
        wish: Vec3,
    ) -> (Vec3, Vec3, bool) {
        let vel = wish.with_y(vel.y - GRAVITY * DT);
        let obstacles = solids.iter().map(|(b, at)| b.at(at));
        let slide = Collider::new(shape, &pos).move_and_slide(obstacles, vel, DT);
        // It stands on anything that faces up, a curb's edge too.
        let grounded = slide.hits().iter().any(|hit| hit.normal.y > 0.05);
        let up = if grounded {
            slide.vel.y.min(0.0)
        } else {
            slide.vel.y
        };
        (pos + slide.moved, slide.vel.with_y(up), grounded)
    }

    /// Walking along -z at `speed`, from 1 before the curb, for half a second, at the velocity
    /// that `next` makes of the last move's and whether it stood: where it ends, and the highest
    /// its feet went.
    fn up_the_curb(speed: f32, next: impl Fn(Vec3, bool) -> Vec3) -> (Vec3, f32) {
        let solids = street();
        let mut pos = Vec3::new(0.0, HALF_HEIGHT + rest(0.3), -4.0);
        let (mut vel, mut stands, mut highest) = (Vec3::NEG_Z * speed, true, 0.0_f32);
        for _ in 0..30 {
            let now = next(vel, stands) - Vec3::Y * GRAVITY * DT;
            let obstacles = solids.iter().map(|(b, at)| b.at(at));
            let slide = CAPSULE.at(&pos).move_and_slide(obstacles, now, DT);
            pos += slide.moved;
            vel = slide.vel;
            stands = slide.hits().iter().any(|hit| hit.normal.y > 0.05);
            highest = highest.max(pos.y - HALF_HEIGHT);
        }
        (pos, highest)
    }

    #[test]
    fn up_a_curb_by_what_of_slide_vel_it_keeps() {
        // Keeping all of it, it keeps a quarter of its speed along the ground at the curb's edge,
        // which faces 30° up: walking, it gets 0.12 up the edge, and slides back down.
        let (pos, highest) = up_the_curb(4.5, |vel, _| vel);
        assert!(highest > 0.1 && highest < 0.12, "{highest}");
        assert!(pos.z > -5.0 && pos.y - HALF_HEIGHT < 0.05, "at {pos}");
        // Setting its own speed along the ground, and keeping what goes up, it goes up faster on
        // each step of the climb: running, it rises 1.0 above the curb.
        let (_, highest) = up_the_curb(9.0, |vel, _| Vec3::new(0.0, vel.y, -9.0));
        assert!(highest > CURB + 1.0, "{highest}");
        // Dropping what goes up while it stands, it goes no higher than 0.02 above the curb, and
        // loses 0.2 along the ground to it, walking or running.
        for speed in [4.5, 9.0] {
            let (pos, highest) = up_the_curb(speed, |vel, stands| {
                let up = if stands { vel.y.min(0.0) } else { vel.y };
                Vec3::new(0.0, up, -speed)
            });
            assert!(highest < CURB + 0.02, "at {speed}: {highest}");
            assert!(
                (pos.y - HALF_HEIGHT - CURB).abs() < 0.01,
                "at {speed}: at {pos}"
            );
            let lost = pos.z - (-4.0 - speed * 0.5);
            assert!((lost - 0.2).abs() < 0.02, "at {speed}: lost {lost}");
        }
    }

    #[test]
    fn walks_up_a_curb_and_down_again() {
        let solids = street();
        let feet = |pos: Vec3| pos.y - HALF_HEIGHT;
        let (mut pos, mut vel) = (Vec3::new(0.0, HALF_HEIGHT + rest(0.3), 0.0), Vec3::ZERO);
        let mut grounded = false;
        for _ in 0..120 {
            (pos, vel, grounded) = step(&CAPSULE, &solids, pos, vel, Vec3::NEG_Z * 4.0);
        }
        assert!(grounded, "at {pos}");
        assert!((feet(pos) - CURB).abs() < 0.01, "at {pos}");
        assert!(pos.z < -6.0, "at {pos}");
        for _ in 0..120 {
            (pos, vel, grounded) = step(&CAPSULE, &solids, pos, vel, Vec3::Z * 4.0);
        }
        assert!(grounded, "at {pos}");
        assert!(feet(pos).abs() < 0.01, "at {pos}");
        assert!(pos.z > -2.0, "at {pos}");
    }

    #[test]
    fn stands_on_a_curb_and_slides_off_its_edge() {
        let solids = street();
        // With its center over the sidewalk, it stands on it, and with its center over the road,
        // its rounded bottom on the curb's edge, it slides off, down to the road.
        let on = Vec3::new(0.0, CURB + HALF_HEIGHT + rest(0.3), -5.1);
        let (mut pos, mut vel) = (on, Vec3::ZERO);
        for _ in 0..60 {
            (pos, vel, _) = step(&CAPSULE, &solids, pos, vel, Vec3::ZERO);
        }
        assert!((pos - on).length() < 1e-5, "at {pos}");
        let (mut pos, mut vel) = (Vec3::new(0.0, CURB + HALF_HEIGHT, -4.9), Vec3::ZERO);
        let mut grounded = false;
        for _ in 0..60 {
            (pos, vel, grounded) = step(&CAPSULE, &solids, pos, vel, Vec3::ZERO);
        }
        assert!(grounded, "at {pos}");
        assert!((pos.y - HALF_HEIGHT).abs() < 0.01, "at {pos}");
        assert!(pos.z > -5.0 + 0.25, "at {pos}");
    }

    /// The tallest step a character walks up.
    const STEP: f32 = 0.35;

    /// [`step`], with a step up onto what is in its way if it is no taller than [`STEP`], and
    /// the character stood on something: where a hit was steep, it tries going up, across and
    /// down again, by `move_and_collide`, and keeps that if it gets further.
    fn step_up<S: Shape>(
        shape: &S,
        solids: &[(Box3d, Vec3)],
        pos: Vec3,
        vel: Vec3,
        wish: Vec3,
        grounded: bool,
    ) -> (Vec3, Vec3, bool) {
        let obstacles = || solids.iter().map(|(b, at)| b.at(at));
        let plain = Collider::new(shape, &pos).move_and_slide(obstacles(), wish, DT);
        let steep = plain.hits().iter().any(|hit| hit.normal.y.abs() < 0.7);
        if grounded && steep {
            let up = Collider::new(shape, &pos).move_and_slide(obstacles(), Vec3::Y * STEP, 1.0);
            let high = pos + up.moved;
            let across = Collider::new(shape, &high).move_and_slide(obstacles(), wish, DT);
            let there = high + across.moved;
            let down = Vec3::NEG_Y * (up.moved.y + 0.1);
            // Down by a move that stops where it lands: sliding on, a rounded bottom would slide
            // off the edge of what it lands on.
            let landed = Collider::new(shape, &there).move_and_collide(obstacles(), down, 1.0);
            let gained = |moved: Vec3| moved.with_y(0.0).length();
            let stood = landed.hits().iter().any(|hit| hit.normal.y > 0.7);
            if stood && gained(there - pos) > gained(plain.moved) + 1e-4 {
                return (there + landed.moved, vel.with_y(0.0), true);
            }
        }
        step(shape, solids, pos, vel, wish)
    }

    #[test]
    fn a_game_steps_up_what_is_too_tall_to_slide_onto() {
        // A box character walks along +x at a step 0.3 high, whose west face is at x = 3: it
        // stops at it, as a box has no rounded bottom, and a game steps it up.
        let solids = [
            (
                Box3d::new(Vec3::new(50.0, 1.0, 50.0)),
                Vec3::new(0.0, -1.0, 0.0),
            ),
            (
                Box3d::new(Vec3::new(10.0, 0.65, 10.0)),
                Vec3::new(13.0, -0.35, 0.0),
            ),
        ];
        let start = Vec3::new(0.0, 1.0 + rest(0.5), 0.0);
        let wish = Vec3::X * 3.0;
        let (mut pos, mut vel, mut grounded) = (start, Vec3::ZERO, true);
        for _ in 0..120 {
            (pos, vel, grounded) = step(&PLAYER, &solids, pos, vel, wish);
        }
        assert!(grounded && (pos.x - 2.5).abs() < 0.01, "at {pos}");
        let (mut pos, mut vel, mut grounded) = (start, Vec3::ZERO, true);
        for _ in 0..120 {
            (pos, vel, grounded) = step_up(&PLAYER, &solids, pos, vel, wish, grounded);
        }
        assert!(grounded, "at {pos}");
        assert!((pos.y - 1.3).abs() < 0.01, "at {pos}");
        assert!(pos.x > 5.0, "at {pos}");
    }
}

/// A small generator, so that the scenes are the same on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }

    fn chance(&mut self, p: f32) -> bool {
        self.next() < p
    }

    fn turn(&mut self) -> Quat {
        let axis = Vec3::new(
            self.range(-1.0, 1.0),
            self.range(-1.0, 1.0),
            self.range(-1.0, 1.0),
        );
        Quat::from_axis_angle(axis.normalize_or(Vec3::Y), self.range(-3.0, 3.0))
    }
}

/// A ball, a box or a capsule: the shapes of the scenes and the city, as a game with shapes of
/// several kinds makes an enum of them.
#[derive(Clone, Copy, Debug)]
enum Solid {
    Ball(Ball),
    Box(Box3d),
    Capsule(Capsule),
}

impl Shape for Solid {
    fn support(&self, dir: Vec3) -> Vec3 {
        match self {
            Solid::Ball(s) => s.support(dir),
            Solid::Box(s) => s.support(dir),
            Solid::Capsule(s) => s.support(dir),
        }
    }

    fn primitive(&self) -> auburn3d::shape::Primitive<'_> {
        match self {
            Solid::Ball(s) => s.primitive(),
            Solid::Box(s) => s.primitive(),
            Solid::Capsule(s) => s.primitive(),
        }
    }
}

/// Random scenes of boxes, some turned, balls and capsules, with a ball, a box or a capsule
/// moving through them: wherever it starts outside them, it never ends in one.
mod scenes {
    use super::*;

    #[test]
    fn never_ends_in_an_obstacle() {
        let mut rng = Rng(7);
        let mut moves = 0;
        for scene in 0..300 {
            let obstacles: Vec<(Solid, Transform3d)> = (0..8)
                .map(|_| {
                    let kind = rng.next();
                    let shape = if kind < 0.25 {
                        Solid::Ball(Ball::new(rng.range(0.2, 2.0)))
                    } else if kind < 0.45 {
                        let a = Vec3::new(0.0, -rng.range(0.0, 2.0), 0.0);
                        Solid::Capsule(Capsule::new(a, -a, rng.range(0.2, 1.5)))
                    } else {
                        Solid::Box(Box3d::new(Vec3::new(
                            rng.range(0.2, 3.0),
                            rng.range(0.2, 3.0),
                            rng.range(0.2, 3.0),
                        )))
                    };
                    let turn = if rng.chance(0.5) {
                        Quat::IDENTITY
                    } else {
                        rng.turn()
                    };
                    let at = Vec3::new(
                        rng.range(-8.0, 8.0),
                        rng.range(-8.0, 8.0),
                        rng.range(-8.0, 8.0),
                    );
                    (shape, Transform3d::from_rotation(turn).with_translation(at))
                })
                .collect();
            let (r, h, d) = (
                rng.range(0.2, 1.0),
                rng.range(0.2, 1.0),
                rng.range(0.2, 1.0),
            );
            let shape = match scene % 3 {
                0 => Solid::Ball(Ball::new(r)),
                1 => Solid::Box(Box3d::new(Vec3::new(r, h, d))),
                _ => {
                    let a = Vec3::new(0.0, -h, 0.0);
                    Solid::Capsule(Capsule::new(a, -a, r))
                }
            };
            let mut at = Transform3d::from_translation(Vec3::new(
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
            ));
            let inside = |at: &Transform3d| {
                obstacles
                    .iter()
                    .position(|(b, b_at)| shape.at(at).collides(&b.at(b_at)))
            };
            if inside(&at).is_some() {
                continue;
            }
            for step in 0..30 {
                let vel = Vec3::new(
                    rng.range(-20.0, 20.0),
                    rng.range(-20.0, 20.0),
                    rng.range(-20.0, 20.0),
                );
                let slide = shape.at(&at).move_and_slide(
                    obstacles.iter().map(|(b, b_at)| b.at(b_at)),
                    vel,
                    rng.range(0.0, 1.0),
                );
                let next = at.with_translation(at.translation + slide.moved);
                if let Some(i) = inside(&next) {
                    panic!(
                        "scene {scene}, step {step}: {shape:?} at {} moved by {} into \
                         {:?}: {slide:?}",
                        at.translation, slide.moved, obstacles[i]
                    );
                }
                at = next;
                moves += 1;
            }
        }
        assert!(moves > 3000, "{moves} moves");
    }
}

/// A walker in a city of boxes that don't turn, as the owner's city has: a capsule walks it for
/// 20,000 steps of 1/60 s, turning at random and jumping now and then, by one `move_and_slide` a
/// step, and never ends up inside anything.
mod city {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const GRAVITY: f32 = 20.0;
    const JUMP: f32 = 6.0;
    const CURB: f32 = 0.15;
    /// From the capsule's center to its feet.
    const HALF_HEIGHT: f32 = 0.9;
    /// The blocks' side, and the roads' width between them.
    const BLOCK: f32 = 20.0;
    const ROAD: f32 = 8.0;
    const BLOCKS: usize = 5;

    /// A box between two corners.
    fn between(lo: Vec3, hi: Vec3) -> (Box3d, Vec3) {
        (Box3d::new(0.5 * (hi - lo)), 0.5 * (lo + hi))
    }

    /// The ground, a wall around it all, and on each block, a sidewalk [`CURB`] high, buildings,
    /// lamp posts and tree trunks: about 200 boxes.
    fn generate(rng: &mut Rng) -> Vec<(Box3d, Vec3)> {
        let size = BLOCKS as f32 * (BLOCK + ROAD) + ROAD;
        let mut solids = vec![between(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(size, 0.0, size),
        )];
        for (lo, hi) in [
            (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(0.0, 4.0, size + 1.0)),
            (
                Vec3::new(size, 0.0, -1.0),
                Vec3::new(size + 1.0, 4.0, size + 1.0),
            ),
            (Vec3::new(0.0, 0.0, -1.0), Vec3::new(size, 4.0, 0.0)),
            (Vec3::new(0.0, 0.0, size), Vec3::new(size, 4.0, size + 1.0)),
        ] {
            solids.push(between(lo, hi));
        }
        for i in 0..BLOCKS {
            for j in 0..BLOCKS {
                let x = ROAD + i as f32 * (BLOCK + ROAD);
                let z = ROAD + j as f32 * (BLOCK + ROAD);
                let corner = Vec3::new(x, 0.0, z);
                let at = |dx: f32, dz: f32| corner + Vec3::new(dx, CURB, dz);
                solids.push(between(at(0.0, 0.0) - Vec3::Y, at(BLOCK, BLOCK)));
                // Buildings, 3 from the curb, from one to three of them side by side.
                let n = 1 + (rng.next() * 3.0) as usize;
                let wide = (BLOCK - 6.0) / n as f32;
                for k in 0..n {
                    let lo = at(3.0 + k as f32 * wide, 3.0 + rng.range(0.0, 3.0));
                    let hi = at(
                        3.0 + (k + 1) as f32 * wide - 0.5,
                        BLOCK - 3.0 - rng.range(0.0, 3.0),
                    );
                    solids.push(between(lo, hi + Vec3::Y * rng.range(4.0, 20.0)));
                }
                // Lamp posts at the corners, and trunks along two sides.
                for (dx, dz) in [
                    (1.0, 1.0),
                    (BLOCK - 1.0, 1.0),
                    (1.0, BLOCK - 1.0),
                    (BLOCK - 1.0, BLOCK - 1.0),
                ] {
                    let foot = at(dx, dz);
                    solids.push(between(
                        foot - Vec3::new(0.1, 0.0, 0.1),
                        foot + Vec3::new(0.1, 4.0, 0.1),
                    ));
                }
                for k in 0..3 {
                    let along = 5.0 + 5.0 * k as f32 + rng.range(-1.0, 1.0);
                    for foot in [at(along, 1.5), at(1.5, along)] {
                        let half = Vec3::new(0.15, 0.0, 0.15);
                        solids.push(between(foot - half, foot + half + Vec3::Y * 2.0));
                    }
                }
            }
        }
        solids
    }

    /// `from` moved towards `to` by at most `by`.
    fn approach(from: Vec3, to: Vec3, by: f32) -> Vec3 {
        let gap = to - from;
        if gap.length() <= by {
            to
        } else {
            from + gap * (by / gap.length())
        }
    }

    /// The solids that a capsule at `center` may touch within a step, as a game finds them.
    fn near(solids: &[(Box3d, Vec3)], center: Vec3, out: &mut Vec<(Box3d, Vec3)>) {
        let reach = Vec3::new(1.5, 2.0, 1.5);
        out.clear();
        out.extend(
            solids
                .iter()
                .filter(|(b, at)| (*at - center).abs().cmple(b.half_size + reach).all()),
        );
    }

    #[test]
    fn a_wanderer_never_ends_up_inside_anything() {
        let mut rng = Rng(11);
        let solids = generate(&mut rng);
        let real = Capsule::new(CAPSULE.a, CAPSULE.b, CAPSULE.radius);
        let mut pos = Vec3::new(0.5 * ROAD, HALF_HEIGHT + rest(0.3), 0.5 * ROAD);
        let (mut vel, mut wish, mut grounded) = (Vec3::ZERO, Vec3::ZERO, false);
        let mut nearby = Vec::new();
        let (mut on_sidewalks, mut blocked, mut jumps) = (0, 0, 0);
        for i in 0..20_000 {
            if i % 90 == 0 {
                let angle = rng.range(0.0, std::f32::consts::TAU);
                let speed = if rng.chance(0.5) { 4.5 } else { 9.0 };
                wish = Vec3::new(angle.cos(), 0.0, angle.sin()) * speed;
            }
            let accel = if grounded { 60.0 } else { 8.0 };
            vel = approach(vel.with_y(0.0), wish, accel * DT).with_y(vel.y);
            if grounded && rng.chance(0.01) {
                vel.y = JUMP;
                jumps += 1;
            }
            vel.y -= GRAVITY * DT;
            near(&solids, pos, &mut nearby);
            let obstacles = nearby.iter().map(|(b, at)| b.at(at));
            let slide = CAPSULE.at(&pos).move_and_slide(obstacles, vel, DT);
            let before = pos;
            pos += slide.moved;
            vel = slide.vel;
            grounded = slide.hits().iter().any(|hit| hit.normal.y > 0.05);
            let feet = pos.y - HALF_HEIGHT;
            assert!(feet > -1e-3, "step {i}: at {pos}");
            on_sidewalks += (grounded && feet > 0.5 * CURB) as u32;
            let moved = (pos - before).with_y(0.0).length();
            blocked += (grounded && moved < wish.length() * DT * 0.5) as u32;
            near(&solids, pos, &mut nearby);
            for (b, at) in &nearby {
                let depth = real.at(&pos).penetrates(&b.at(at));
                assert!(
                    depth.is_none_or(|d| d.length() < 1e-3),
                    "step {i}: at {pos}, in {b:?} at {at} by {depth:?}: {slide:?}"
                );
            }
        }
        // It went where there is something to bump into, and up onto the sidewalks.
        assert!(on_sidewalks > 2_000, "{on_sidewalks} steps on sidewalks");
        assert!(blocked > 500, "{blocked} steps blocked");
        assert!(jumps > 50, "{jumps} jumps");
    }
}
