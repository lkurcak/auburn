//! `move_and_slide`: moves worked out by hand, a character running over the seams of a tiled
//! floor and wall, and random scenes it must never end up in. `move_and_collide`, and a character
//! standing at the edge of a ledge by it.

use auburn2d::prelude::*;

/// How far a hit leaves a shape of `size` from what it hit: the skin, 1/256 of its size, and
/// 1/16 of that more.
fn rest(size: f32) -> f32 {
    size / 256.0 * (1.0 + 1.0 / 16.0)
}

#[track_caller]
fn assert_near(got: Vec2, want: Vec2) {
    assert!((got - want).length() < 1e-5, "got {got}, want {want}");
}

/// A floor whose top is at y = 0.
const FLOOR: Box2d = Box2d::new(Vec2::new(10.0, 1.0));
const FLOOR_AT: Vec2 = Vec2::new(0.0, -1.0);
/// A character 1 wide and 2 tall.
const PLAYER: Box2d = Box2d::new(Vec2::new(0.5, 1.0));

#[test]
fn moves_all_the_way_with_nothing_in_the_way() {
    let vel = Vec2::new(3.0, -1.5);
    let slide = PLAYER
        .at(&Vec2::new(0.0, 5.0))
        .move_and_slide([FLOOR.at(&FLOOR_AT)], vel, 2.0);
    assert_eq!(slide.moved, vel * 2.0);
    assert_eq!(slide.vel, vel);
    assert!(slide.hits().is_empty());
}

#[test]
fn falls_onto_a_floor_and_stops_a_skin_above_it() {
    let slide = PLAYER.at(&Vec2::new(0.0, 3.0)).move_and_slide(
        [FLOOR.at(&FLOOR_AT)],
        Vec2::new(1.0, -4.0),
        1.0,
    );
    // It falls 2 less the skin, in about half the time, and runs on along the floor.
    let skin = 0.5 / 256.0;
    let fell = 2.0 - skin;
    assert_near(slide.moved, Vec2::new(1.0, -fell + rest(0.5) - skin));
    assert_eq!(slide.vel, Vec2::new(1.0, 0.0));
    let [hit] = slide.hits() else {
        panic!("one hit: {slide:?}");
    };
    assert_eq!((hit.obstacle, hit.normal), (0, Vec2::Y));
    assert!((hit.time - fell / 4.0).abs() < 1e-6, "{hit:?}");
    // Where its bottom side, then a skin above the floor, would touch it.
    assert_near(hit.point, Vec2::new(fell / 4.0, 0.0));
}

#[test]
fn slides_along_a_wall() {
    // A wall whose left side is at x = 3.
    let wall = Box2d::new(Vec2::new(1.0, 10.0));
    let wall_at = Vec2::new(4.0, 0.0);
    let ball = Ball::new(1.0);
    let slide = ball
        .at(&Vec2::ZERO)
        .move_and_slide([wall.at(&wall_at)], Vec2::new(4.0, 1.0), 1.0);
    assert_near(slide.moved, Vec2::new(2.0 - rest(1.0), 1.0));
    assert_eq!(slide.vel, Vec2::new(0.0, 1.0));
    let [hit] = slide.hits() else {
        panic!("one hit: {slide:?}");
    };
    assert_eq!(hit.normal, Vec2::NEG_X);
    assert!((hit.point.x - 3.0).abs() < 1e-6, "{hit:?}");
}

#[test]
fn stops_in_a_corner() {
    let wall = Box2d::new(Vec2::new(1.0, 10.0));
    let wall_at = Vec2::new(4.0, 0.0);
    let obstacles = [FLOOR.at(&FLOOR_AT), wall.at(&wall_at)];
    let slide =
        PLAYER
            .at(&Vec2::new(0.0, 1.5))
            .move_and_slide(obstacles, Vec2::new(5.0, -5.0), 1.0);
    // Against the floor and the wall, a skin from each.
    assert_near(slide.moved, Vec2::new(2.5 - rest(0.5), -0.5 + rest(0.5)));
    assert_eq!(slide.vel, Vec2::ZERO);
    let normals: Vec<Vec2> = slide.hits().iter().map(|hit| hit.normal).collect();
    assert_eq!(normals, [Vec2::Y, Vec2::NEG_X]);
}

#[test]
fn stops_where_sliding_along_one_obstacle_goes_into_another() {
    // A ceiling that slopes down to the right meets the floor: sliding right along the floor
    // goes into it.
    let ceiling = Box2d::new(Vec2::new(10.0, 1.0));
    let turned = Transform2d::from_angle(-std::f32::consts::FRAC_PI_4)
        .with_translation(Vec2::new(3.0, 1.0 + std::f32::consts::SQRT_2));
    let floor_at = Transform2d::from_translation(FLOOR_AT);
    let obstacles = [FLOOR.at(&floor_at), ceiling.at(&turned)];
    let ball = Ball::new(0.25);
    let slide = ball
        .at(&Vec2::new(0.0, 0.5))
        .move_and_slide(obstacles, Vec2::new(10.0, -1.0), 1.0);
    assert_eq!(slide.vel, Vec2::ZERO);
    assert_eq!(slide.hits().len(), 2);
    for (obstacle, b) in obstacles.iter().enumerate() {
        let at = Vec2::new(0.0, 0.5) + slide.moved;
        assert!(!ball.at(&at).collides(b), "in obstacle {obstacle}");
    }
}

#[test]
fn hits_a_ceiling_and_stops_rising() {
    let ceiling_at = Vec2::new(0.0, 5.0);
    let slide =
        PLAYER
            .at(&Vec2::ZERO)
            .move_and_slide([FLOOR.at(&ceiling_at)], Vec2::new(1.0, 10.0), 1.0);
    assert_eq!(slide.vel, Vec2::new(1.0, 0.0));
    assert_eq!(slide.hits()[0].normal, Vec2::NEG_Y);
    assert!(
        (slide.moved.y - (3.0 - rest(0.5))).abs() < 1e-5,
        "{slide:?}"
    );
}

#[test]
fn moving_away_from_what_it_touches_is_not_stopped() {
    // Standing on the floor, a skin above it.
    let at = Vec2::new(0.0, 1.0 + rest(0.5));
    let floor = [FLOOR.at(&FLOOR_AT)];
    for vel in [
        Vec2::new(0.0, 3.0),
        Vec2::new(-2.0, 0.0),
        Vec2::new(1.0, 1.0),
    ] {
        let slide = PLAYER.at(&at).move_and_slide(floor, vel, 1.0);
        assert_eq!(slide.moved, vel, "at {vel}");
        assert!(slide.hits().is_empty(), "at {vel}");
    }
}

#[test]
fn stands_still_at_rest() {
    let at = Vec2::new(0.0, 1.0 + rest(0.5));
    let slide = PLAYER
        .at(&at)
        .move_and_slide([FLOOR.at(&FLOOR_AT)], Vec2::ZERO, 1.0);
    assert_eq!(slide.moved, Vec2::ZERO);
    assert!(slide.hits().is_empty());
}

#[test]
fn hits_the_floor_it_stands_on_on_every_step_however_short() {
    // On the shortest steps, gravity pulls the character down by less than a millionth of its
    // size, much less than the skin.
    let shapes = [
        (Shape2d::box2d(Vec2::new(0.4, 0.75)), 0.75, 0.4),
        (Shape2d::ball(0.4), 0.4, 0.4),
    ];
    for (shape, bottom, size) in shapes {
        for steps_a_second in [60.0, 480.0, 960.0, 1920.0, 3840.0, 10_000.0] {
            let dt = 1.0 / steps_a_second;
            let start = Vec2::new(0.0, bottom + rest(size));
            let (mut pos, mut vel) = (start, Vec2::ZERO);
            for step in 0..1000 {
                vel.y -= 50.0 * dt;
                let slide = shape
                    .at(&pos)
                    .move_and_slide([FLOOR.at(&FLOOR_AT)], vel, dt);
                pos += slide.moved;
                vel = slide.vel;
                let normals: Vec<Vec2> = slide.hits().iter().map(|hit| hit.normal).collect();
                let at = format!("{shape:?}, {steps_a_second} steps a second, step {step}");
                assert_eq!(normals, [Vec2::Y], "{at}: {slide:?}");
                assert_eq!(vel, Vec2::ZERO, "{at}");
                // Right below it.
                assert_near(slide.hits()[0].point, Vec2::ZERO);
            }
            assert_near(pos, start);
        }
    }
}

#[test]
fn moves_out_of_what_it_starts_in() {
    // Sunk 0.25 into the floor, it comes out by the shortest way, up, and then falls back onto
    // it.
    let slide = PLAYER.at(&Vec2::new(0.0, 0.75)).move_and_slide(
        [FLOOR.at(&FLOOR_AT)],
        Vec2::new(0.0, -1.0),
        1.0,
    );
    assert_near(slide.moved, Vec2::new(0.0, 0.25 + rest(0.5)));
    assert_eq!(slide.hits().len(), 1);
    // Standing on it, at rest, it comes out too.
    let slide =
        PLAYER
            .at(&Vec2::new(0.0, 1.0))
            .move_and_slide([FLOOR.at(&FLOOR_AT)], Vec2::ZERO, 1.0);
    assert_near(slide.moved, Vec2::new(0.0, rest(0.5)));
}

#[test]
fn says_which_obstacle_it_hit() {
    let wall = Box2d::new(Vec2::new(1.0, 10.0));
    let walls = [
        Vec2::new(-10.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(4.0, 0.0),
    ];
    let slide = PLAYER.at(&Vec2::ZERO).move_and_slide(
        walls.iter().map(|at| wall.at(at)),
        Vec2::new(5.0, 0.0),
        1.0,
    );
    assert_eq!(slide.hits()[0].obstacle, 2);
    assert!((slide.hits()[0].time - (2.5 - 0.5 / 256.0) / 5.0).abs() < 1e-6);
}

#[test]
fn a_point_slides_with_no_skin() {
    let wall = Box2d::new(Vec2::new(1.0, 10.0));
    let slide = Point.at(&Vec2::ZERO).move_and_slide(
        [wall.at(&Vec2::new(4.0, 0.0))],
        Vec2::new(4.0, 2.0),
        1.0,
    );
    assert_near(slide.moved, Vec2::new(3.0, 2.0));
    assert_eq!(slide.vel, Vec2::new(0.0, 2.0));
}

#[test]
fn slides_down_a_slope() {
    // A slope at 30°, through the origin, and a ball and a box resting on it, sliding down.
    let angle = 30f32.to_radians();
    let normal = Vec2::new(-angle.sin(), angle.cos());
    let down = Vec2::new(-angle.cos(), -angle.sin());
    let slope = Box2d::new(Vec2::new(50.0, 1.0));
    let slope_at = Transform2d::from_angle(angle).with_translation(-normal);
    let player_at = Transform2d::from_angle(angle);
    let cases: [(Shape2d, f32); 2] = [(Shape2d::ball(0.5), 0.5), (Shape2d::square(0.5), 0.5)];
    for (shape, size) in cases {
        let start = normal * (0.5 + rest(size));
        let place = player_at.with_translation(start);
        let slide =
            shape
                .at(&place)
                .move_and_slide([slope.at(&slope_at)], Vec2::new(0.0, -4.0), 1.0);
        // Gravity, less what goes into the slope: along it, down.
        let along = Vec2::new(0.0, -4.0).dot(down) * down;
        assert!((slide.vel - along).length() < 1e-4, "{shape:?}: {slide:?}");
        assert!(
            (slide.moved - along).length() < 1e-3,
            "{shape:?}: {slide:?}"
        );
        assert!(
            (slide.hits()[0].normal - normal).length() < 1e-4,
            "{shape:?}"
        );
        let end = place.with_translation(start + slide.moved);
        assert!(!shape.at(&end).collides(&slope.at(&slope_at)), "{shape:?}");
    }
}

/// A valley of two slopes, at `left` and `right` degrees from flat, which meet at the origin:
/// each a big box, with its top side through it.
fn valley(left: f32, right: f32) -> [(Box2d, Transform2d); 2] {
    let slab = Box2d::new(Vec2::new(50.0, 1.0));
    [-left, right].map(|angle| {
        let angle = angle.to_radians();
        let normal = Vec2::from_angle(angle).perp();
        (
            slab,
            Transform2d::from_angle(angle).with_translation(-normal),
        )
    })
}

#[test]
fn stops_at_the_bottom_of_a_valley() {
    // A ball falls onto one slope, and slides down it into the other. Between slopes at 60°,
    // sliding along the second would take it into the first, and between slopes at 30°, up the
    // second, back against its fall: either way, it stops, where 3D's goes on along the gutter
    // the two slopes make.
    let ball = Ball::new(0.5);
    for angle in [60.0, 30.0] {
        let obstacles = valley(angle, angle);
        let start = Vec2::new(0.3, 3.0);
        let slide = ball.at(&start).move_and_slide(
            obstacles.iter().map(|(b, at)| b.at(at)),
            Vec2::new(0.0, -10.0),
            1.0,
        );
        assert_eq!(slide.vel, Vec2::ZERO, "at {angle}°: {slide:?}");
        let hit: Vec<usize> = slide.hits().iter().map(|hit| hit.obstacle).collect();
        assert_eq!(hit, [1, 0], "at {angle}°: {slide:?}");
        // At the bottom: a radius from each slope, by its normal's height up, and a skin more.
        let end = start + slide.moved;
        let height = 0.5 / angle.to_radians().cos();
        assert!(end.x.abs() < 1e-3, "at {angle}°: at {end}");
        assert!(
            (end.y - height).abs() < 4.0 * rest(0.5),
            "at {angle}°: at {end}"
        );
        for (b, at) in &obstacles {
            assert!(!ball.at(&end).collides(&b.at(at)), "at {angle}°: at {end}");
        }
    }
    // Dropped off center into a valley under gravity, it slides up and back, each time less high,
    // and comes to rest at the bottom, within a second or two. Sliding up the second slope there,
    // against its fall, it went side to side for ever, by up to 1.6 mm a step, between slopes at
    // 20° and 40°.
    let skin = 0.5 / 256.0;
    for (left, right) in [
        (20.0, 40.0),
        (40.0, 20.0),
        (30.0, 30.0),
        (10.0, 70.0),
        (45.0, 44.0),
    ] {
        let obstacles = valley(left, right);
        let (mut pos, mut vel) = (Vec2::new(0.4, 2.0), Vec2::ZERO);
        for step in 0..240 {
            vel.y -= 20.0 / 60.0;
            let slopes = obstacles.iter().map(|(b, at)| b.at(at));
            let slide = ball.at(&pos).move_and_slide(slopes, vel, 1.0 / 60.0);
            pos += slide.moved;
            vel = slide.vel;
            if step >= 180 {
                let at = format!("between {left}° and {right}°, step {step}, at {pos}");
                assert_eq!(vel, Vec2::ZERO, "{at}: {slide:?}");
                assert!(slide.moved.length() < skin / 8.0, "{at}: {slide:?}");
            }
        }
        for (b, at) in &obstacles {
            assert!(!ball.at(&pos).collides(&b.at(at)), "at {pos}");
        }
    }
}

#[test]
fn moves_along_a_turned_corridor_barely_wider_than_it() {
    // A ball in a corridor 1.5 skins wider than it, turned to many angles, so that it is
    // always within the skin of the floor or the ceiling, and moving along it. Rounding leaves
    // its velocity going a little into one or the other, or away.
    let ball = Ball::new(0.5);
    let skin = 0.5 / 256.0;
    let side = Box2d::new(Vec2::new(50.0, 1.0));
    for i in 0..64 {
        let angle = i as f32 * 0.1 - 3.2;
        let (along, normal) = (Vec2::from_angle(angle), Vec2::from_angle(angle).perp());
        let floor_at = Transform2d::from_angle(angle).with_translation(-normal);
        let ceiling_at =
            Transform2d::from_angle(angle).with_translation(normal * (1.0 + 1.5 * skin + 1.0));
        let start = normal * (0.5 + 0.75 * skin);
        let obstacles = [side.at(&floor_at), side.at(&ceiling_at)];
        let vel = along * 3.0;
        let slide = ball.at(&start).move_and_slide(obstacles, vel, 1.0);
        let off = slide.moved - vel;
        assert!(off.dot(along).abs() < 1e-4, "at {angle}: {slide:?}");
        assert!(off.dot(normal).abs() < skin, "at {angle}: {slide:?}");
    }
}

/// `move_and_collide`: `move_and_slide` stopped at its first hit, back along `vel` from it, and a
/// character stood at the edge of a ledge by it.
mod stopping_at_the_first_hit {
    use super::*;

    #[test]
    fn moves_all_the_way_with_nothing_in_the_way() {
        let vel = Vec2::new(3.0, -1.5);
        let moved =
            PLAYER
                .at(&Vec2::new(0.0, 5.0))
                .move_and_collide([FLOOR.at(&FLOOR_AT)], vel, 2.0);
        assert_eq!(moved.moved, vel * 2.0);
        assert_eq!(moved.vel, vel);
        assert!(moved.hits().is_empty());
    }

    #[test]
    fn stops_above_a_floor_on_the_way_it_came() {
        // Falling onto the floor at a slant, it stops as far above it as `move_and_slide` leaves
        // it, but on the line it moved along, and keeps what of `vel` goes along the floor.
        let vel = Vec2::new(1.0, -4.0);
        let moved =
            PLAYER
                .at(&Vec2::new(0.0, 3.0))
                .move_and_collide([FLOOR.at(&FLOOR_AT)], vel, 1.0);
        assert_near(moved.moved, vel * (2.0 - rest(0.5)) / 4.0);
        assert_eq!(moved.vel, Vec2::new(1.0, 0.0));
        let [hit] = moved.hits() else {
            panic!("one hit: {moved:?}");
        };
        assert_eq!((hit.obstacle, hit.normal), (0, Vec2::Y));
        // It hit when it reached the skin, a little further on, and touched the floor there but
        // for the skin, as `move_and_slide`'s hit has it.
        let fell = 2.0 - 0.5 / 256.0;
        assert!((hit.time - fell / 4.0).abs() < 1e-6, "{hit:?}");
        assert_near(hit.point, Vec2::new(fell / 4.0, 0.0));
    }

    #[test]
    fn stops_at_the_first_of_the_obstacles_in_its_way() {
        let wall = Box2d::new(Vec2::new(1.0, 10.0));
        let walls = [
            Vec2::new(-10.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(4.0, 0.0),
        ];
        let moved = PLAYER.at(&Vec2::ZERO).move_and_collide(
            walls.iter().map(|at| wall.at(at)),
            Vec2::new(5.0, 0.0),
            1.0,
        );
        assert_near(moved.moved, Vec2::new(2.5 - rest(0.5), 0.0));
        assert_eq!(moved.vel, Vec2::ZERO);
        let [hit] = moved.hits() else {
            panic!("one hit: {moved:?}");
        };
        assert_eq!((hit.obstacle, hit.normal), (2, Vec2::NEG_X));
    }

    #[test]
    fn moves_out_of_what_it_starts_in() {
        // Sunk 0.25 into the floor, it comes out by the shortest way, up, as `move_and_slide`
        // does, at rest, and moving along the floor.
        let at = Vec2::new(0.0, 0.75);
        for vel in [Vec2::ZERO, Vec2::X] {
            let moved = PLAYER
                .at(&at)
                .move_and_collide([FLOOR.at(&FLOOR_AT)], vel, 1.0);
            assert_near(moved.moved, Vec2::new(0.0, 0.25 + rest(0.5)) + vel);
            assert!(moved.hits().is_empty(), "{moved:?}");
        }
    }

    #[test]
    fn goes_no_nearer_to_what_it_is_nearer_than_a_hit_leaves_it() {
        // Beyond the skin by half as much as a hit leaves it, it stays where it is, though it
        // moves down, whether the move would take it into the skin or not.
        let skin = 0.5 / 256.0;
        let at = Vec2::new(0.0, 1.0 + skin * (1.0 + 1.0 / 32.0));
        for vel in [Vec2::new(1.0, -1.0), Vec2::new(1.0, -1.0) * 1e-6] {
            let moved = PLAYER
                .at(&at)
                .move_and_collide([FLOOR.at(&FLOOR_AT)], vel, 1.0);
            assert_eq!(moved.moved, Vec2::ZERO, "at {vel}");
            assert_eq!(moved.vel, vel.with_y(0.0), "at {vel}");
            let [hit] = moved.hits() else {
                panic!("one hit: {moved:?}");
            };
            assert_eq!(hit.normal, Vec2::Y, "at {vel}");
            assert!(hit.point.y.abs() < 1e-5, "at {vel}: {hit:?}");
        }
    }

    const DT: f32 = 1.0 / 60.0;

    /// A character 1.8 tall, of radius 0.3: its feet are 0.9 below its center.
    const CAPSULE: Capsule = Capsule::new(Vec2::new(0.0, -0.6), Vec2::new(0.0, 0.6), 0.3);

    /// A ledge whose top is at y = 0, and whose edge is at x = 0.
    const LEDGE: Box2d = Box2d::new(Vec2::new(50.0, 50.0));
    const LEDGE_AT: Vec2 = Vec2::new(-50.0, -50.0);

    /// A step of a character standing still, with nothing pulling it down, by `move_and_slide`,
    /// and then down onto the ground by `move_and_collide`, if it lands on something that faces
    /// up.
    fn stand(pos: Vec2) -> Option<Vec2> {
        let ledge = LEDGE.at(&LEDGE_AT);
        let pos = pos
            + CAPSULE
                .at(&pos)
                .move_and_slide([ledge], Vec2::ZERO, DT)
                .moved;
        let down = CAPSULE
            .at(&pos)
            .move_and_collide([ledge], Vec2::NEG_Y * 0.35, 1.0);
        let lands = down.hits().first().is_some_and(|hit| hit.normal.y > 0.05);
        lands.then_some(pos + down.moved)
    }

    #[test]
    fn a_character_stands_at_the_edge_of_a_ledge() {
        // Its center 0.2 past the edge, for a minute, it moves only down, onto the edge.
        let start = Vec2::new(0.2, 0.9);
        let landed = stand(start).unwrap();
        assert_eq!(landed.x, start.x);
        let mut pos = landed;
        for step in 0..3600 {
            pos = stand(pos).unwrap_or_else(|| panic!("step {step}: {pos}"));
            assert_eq!(pos.x, 0.2, "step {step}");
            assert!((pos.y - landed.y).abs() < 1e-6, "step {step}: {pos}");
        }
    }

    #[test]
    fn a_character_stood_on_a_ledge_by_a_cast_creeps_off_its_edge() {
        // A cast down leaves it touching the edge, within the skin, and the next move moves it
        // out the shortest way, outwards along the edge's slanted normal: a little on every
        // step, until it is off, in less than 2 s.
        let mut pos = Vec2::new(0.2, 0.9);
        let mut steps = 0;
        loop {
            let ledge = LEDGE.at(&LEDGE_AT);
            pos += CAPSULE
                .at(&pos)
                .move_and_slide([ledge], Vec2::ZERO, DT)
                .moved;
            match CAPSULE.at(&pos).cast(&ledge, Vec2::NEG_Y) {
                Some(hit) if hit.normal.y > 0.05 && hit.time <= 0.35 => pos.y -= hit.time,
                _ => break,
            }
            steps += 1;
            assert!(steps < 120, "{pos}");
        }
        assert!(pos.x > 0.3, "after {steps} steps: {pos}");
    }
}

/// A character runs and falls over floors and walls of tiles, square boxes side by side, for a
/// few seconds of 60 steps each: the seams between them never stop it.
mod tiles {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const TILE: Box2d = Box2d::new(Vec2::new(0.5, 0.5));

    /// A row of `n` tiles of side 1 along x, with tops at y = 0, from x = 0.
    fn floor(n: usize) -> Vec<Vec2> {
        (0..n).map(|i| Vec2::new(i as f32 + 0.5, -0.5)).collect()
    }

    /// `n` steps of `dt`, on which rounding may turn the floor's normal by up to `tilt` from
    /// straight up.
    #[derive(Clone, Copy)]
    struct Steps {
        n: usize,
        dt: f32,
        tilt: f32,
    }

    /// `n` steps of 1/60 s, on which the floor's normal is straight up.
    const fn at_60(n: usize) -> Steps {
        Steps {
            n,
            dt: DT,
            tilt: 0.0,
        }
    }

    /// Runs `shape` at `run` along x from `at`, with gravity pulling it down at 30, for
    /// `steps`: where it ends, and whether every step after the first `landing` hit only the
    /// floor's top, and nothing else, below the shape or where the step took it.
    fn run<S: Shape>(
        shape: &S,
        at: Vec2,
        run: f32,
        tiles: &[Vec2],
        landing: usize,
        steps: Steps,
    ) -> Vec2 {
        let Steps { n, dt, tilt } = steps;
        let reach = shape.support(Vec2::X).x + run.abs() * dt;
        let (mut pos, mut vel) = (at, Vec2::new(run, 0.0));
        for step in 0..n {
            let from = pos;
            vel.x = run;
            vel.y -= 30.0 * dt;
            let slide = shape
                .at(&pos)
                .move_and_slide(tiles.iter().map(|at| TILE.at(at)), vel, dt);
            pos += slide.moved;
            vel = slide.vel;
            if step >= landing {
                let at = format!("step {step}, at {pos}: {slide:?}");
                let [hit] = slide.hits() else {
                    panic!("one hit, {at}");
                };
                assert!(hit.normal.angle_to(Vec2::Y).abs() <= tilt, "{at}");
                assert!(
                    (vel - Vec2::new(run, 0.0)).length() <= run.abs() * tilt,
                    "{at}"
                );
                let ran = slide.moved.x - run * dt;
                assert!(ran.abs() < 1e-6, "{at}");
                assert!(hit.point.y.abs() <= 1e-5 + tilt * reach, "{at}");
                assert!((hit.point.x - from.x).abs() <= reach, "{at}");
            }
        }
        pos
    }

    #[test]
    fn a_box_runs_over_the_seams_of_a_floor() {
        let tiles = floor(100);
        for (start, landing) in [(1.0, 0), (1.0 + 1e-6, 1), (2.0, 20)] {
            let at = Vec2::new(1.0, start);
            let end = run(&PLAYER, at, 5.0, &tiles, landing, at_60(600));
            // 5 a second, for 10 seconds.
            assert!((end.x - 51.0).abs() < 1e-3, "from {at}: at {end}");
            assert!((end.y - 1.0).abs() < 2.0 * rest(0.5), "from {at}: at {end}");
        }
    }

    #[test]
    fn a_ball_runs_over_the_seams_of_a_floor() {
        let tiles = floor(100);
        let ball = Ball::new(0.5);
        let end = run(&ball, Vec2::new(1.0, 0.5), 5.0, &tiles, 0, at_60(600));
        assert!((end.x - 51.0).abs() < 1e-3, "at {end}");
    }

    #[test]
    fn runs_far_from_the_origin() {
        let tiles: Vec<Vec2> = floor(100)
            .iter()
            .map(|at| *at + Vec2::new(1000.0, 0.0))
            .collect();
        // Left for a second, then right for ten. Each step runs as far as near the origin, but
        // adding it to a position near 1000 rounds it to 6e-5.
        let end = run(&PLAYER, Vec2::new(1010.0, 1.0), -5.0, &tiles, 0, at_60(60));
        let end = run(&PLAYER, end, 5.0, &tiles, 0, at_60(600));
        assert!((end.x - 1055.0).abs() < 660.0 * 3e-5, "at {end}");
    }

    #[test]
    fn runs_over_the_seams_on_short_steps() {
        // 10,000 steps a second, over five seams. Gravity pulls the character into the floor by
        // much less than the skin on each, so the floor is hit a long way ahead, at a shallow
        // angle, and the ball's normal can come out of the next tile's rounded corner instead,
        // turned by rounding.
        let tiles = floor(10);
        let steps = Steps {
            n: 10_000,
            dt: 1e-4,
            tilt: 1e-3,
        };
        let end = run(
            &PLAYER,
            Vec2::new(1.0, 1.0 + rest(0.5)),
            5.0,
            &tiles,
            0,
            steps,
        );
        assert!((end.x - 6.0).abs() < 1e-3, "at {end}");
        let ball = Ball::new(0.5);
        let end = run(
            &ball,
            Vec2::new(1.0, 0.5 + rest(0.5)),
            5.0,
            &tiles,
            0,
            steps,
        );
        assert!((end.x - 6.0).abs() < 1e-3, "at {end}");
    }

    #[test]
    fn slides_up_and_down_along_a_wall_of_tiles() {
        // A wall of tiles, with its left side at x = 0, and a character pushed into it as it
        // rises and falls past the seams, as in a game seen from above.
        let wall: Vec<Vec2> = (0..40).map(|i| Vec2::new(0.5, i as f32 - 20.0)).collect();
        let mut pos = Vec2::new(-0.5, 0.0);
        for step in 0..600 {
            let up = if (step / 100) % 2 == 0 { 3.0 } else { -3.0 };
            let vel = Vec2::new(1.0, up);
            let slide = PLAYER
                .at(&pos)
                .move_and_slide(wall.iter().map(|at| TILE.at(at)), vel, DT);
            pos += slide.moved;
            let normals: Vec<Vec2> = slide.hits().iter().map(|hit| hit.normal).collect();
            assert_eq!(normals, [Vec2::NEG_X], "step {step}, at {pos}");
            assert_eq!(slide.vel, Vec2::new(0.0, up), "step {step}, at {pos}");
            assert!(
                (slide.moved.y - up * DT).abs() < 1e-5,
                "step {step}, at {pos}"
            );
        }
    }
}

/// Random scenes of boxes, some turned, and balls, with a ball or a box moving through them:
/// wherever it starts outside them, it never ends in one.
mod scenes {
    use super::*;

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
    }

    #[test]
    fn never_ends_in_an_obstacle() {
        let mut rng = Rng(7);
        let mut moves = 0;
        for scene in 0..300 {
            let obstacles: Vec<(Shape2d, Transform2d)> = (0..8)
                .map(|_| {
                    let shape = if rng.next() < 0.3 {
                        Shape2d::ball(rng.range(0.2, 2.0))
                    } else {
                        Shape2d::box2d(Vec2::new(rng.range(0.2, 3.0), rng.range(0.2, 3.0)))
                    };
                    let angle = if rng.next() < 0.5 {
                        0.0
                    } else {
                        rng.range(-1.5, 1.5)
                    };
                    let at = Vec2::new(rng.range(-8.0, 8.0), rng.range(-8.0, 8.0));
                    (shape, Transform2d::from_angle(angle).with_translation(at))
                })
                .collect();
            let shape = if scene % 2 == 0 {
                Shape2d::ball(rng.range(0.2, 1.0))
            } else {
                Shape2d::box2d(Vec2::new(rng.range(0.2, 1.0), rng.range(0.2, 1.0)))
            };
            let mut at = Transform2d::from_translation(Vec2::new(
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
            ));
            let inside = |at: &Transform2d| {
                obstacles
                    .iter()
                    .position(|(b, b_at)| shape.at(at).collides(&b.at(b_at)))
            };
            if inside(&at).is_some() {
                continue;
            }
            for step in 0..30 {
                let vel = Vec2::new(rng.range(-20.0, 20.0), rng.range(-20.0, 20.0));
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
