//! A cylinder, as a wheel or a barrel, with the answers worked out by hand.

use auburn3d::prelude::*;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_4, PI};

fn near(got: Vec3, want: Vec3) {
    assert!(got.distance(want) < 1e-4, "got {got}, want {want}");
}

/// `penetrates` against a curve is good to 1% of the depth.
fn out(got: Option<Vec3>, want: Vec3) {
    let got = got.expect("they overlap");
    assert!(
        got.distance(want) < 0.01 * want.length(),
        "got {got}, want {want}"
    );
}

/// A wheel 0.6 high and 0.2 wide, its axle along x.
const WHEEL: Cylinder3d = Cylinder3d::new(Vec3::new(-0.1, 0.0, 0.0), Vec3::new(0.1, 0.0, 0.0), 0.3);

/// A barrel 2 high and 1 wide that stands along y.
const BARREL: Cylinder3d =
    Cylinder3d::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.5);

/// A floor whose top is at y = 0, with its place.
const FLOOR: (Box3d, Vec3) = (
    Box3d::new(Vec3::new(5.0, 1.0, 5.0)),
    Vec3::new(0.0, -1.0, 0.0),
);

#[test]
fn a_wheel_stands_on_the_road_along_its_tread() {
    let down = Vec3::NEG_Y;
    // On the road's middle, and off to a side of it.
    for at in [Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.234, 1.0, -2.5)] {
        let hit = WHEEL.at(&at).cast(&FLOOR.0.at(&FLOOR.1), down).unwrap();
        assert!((hit.time - 0.7).abs() < 1e-5);
        near(hit.normal, Vec3::Y);
        assert!(
            (hit.point.x - at.x).abs() <= 0.1 + 1e-5,
            "{hit:?} from {at}"
        );
        near(hit.point, Vec3::new(hit.point.x, 0.0, at.z));
    }
}

/// By the faces' planes, a wheel whose way takes longer than any number touched the road at a place that
/// was none.
#[test]
fn a_wheel_too_slow_to_say_when_it_lands_lands_on_the_road() {
    let hit =
        (WHEEL.at(&Vec3::new(0.3, 100.0, 0.2))).cast(&FLOOR.0.at(&FLOOR.1), Vec3::NEG_Y * 1e-37);
    let hit = hit.expect("it lands, at no time there is a number for");
    assert_eq!(hit.time, f32::INFINITY);
    near(hit.normal, Vec3::Y);
    assert!(
        hit.point.y.abs() < 1e-4 && (hit.point.x - 0.3).abs() <= 0.1 + 1e-4,
        "{hit:?}"
    );
}

#[test]
fn a_wheel_clears_a_curb_beside_it_that_a_ball_would_stand_on() {
    let at = Vec3::new(0.0, 1.0, 0.0);
    let curb = Box3d::new(Vec3::new(0.5, 0.05, 5.0));
    for (x, clears) in [(0.65, true), (0.601, true), (0.599, false), (0.55, false)] {
        let curb_at = Vec3::new(x, 0.05, 0.0);
        let curb = curb.at(&curb_at);
        let time = WHEEL.at(&at).toi(&curb, Vec3::NEG_Y);
        assert_eq!(time.is_none(), clears, "a curb at {x}: {time:?}");
        assert!(
            Ball::new(0.3)
                .at(&at)
                .collides(&curb.shape.at(&Vec3::new(x, 0.8, 0.0)))
        );
    }
}

#[test]
fn a_wheel_that_leans_stands_on_its_rim() {
    // Leaning by 45°, its lowest place is on the rim, 0.1 along its axle and 0.3 down its side.
    let lean =
        Transform3d::from_translation(Vec3::Y).with_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let hit = WHEEL.at(&lean).cast(&FLOOR.0.at(&FLOOR.1), Vec3::NEG_Y);
    let hit = hit.unwrap();
    assert!((hit.time - (1.0 - 0.4 * FRAC_1_SQRT_2)).abs() < 1e-5);
    near(hit.normal, Vec3::Y);
    near(hit.point, Vec3::new(0.2 * FRAC_1_SQRT_2, 0.0, 0.0));
}

/// By the face, however large it is and whichever way the wheel comes: through the support functions
/// alone, one that came down at a slant touched up to 1e-5 of the floor's size early, 18 cm on 40 km.
#[test]
fn a_wheel_that_comes_down_at_a_slant_touches_the_road_exactly() {
    for half in [10.0, 1000.0, 20_000.0] {
        let floor = Box3d::new(Vec3::new(half, 1.0, half));
        let floor = floor.at(&FLOOR.1);
        for k in 0..200 {
            let way = 0.7 * k as f32;
            let at = Vec3::new(5.0 * (3.1 * way).sin(), 1.0, 5.0 * (2.3 * way).cos());
            let vel = Vec3::new(0.2 * way.cos(), -1.0, 0.2 * way.sin());
            let hit = WHEEL.at(&at).cast(&floor, vel).unwrap();
            assert!((hit.time - 0.7).abs() < 2e-7, "{hit:?} on {half}");
            assert_eq!(hit.normal, Vec3::Y);
            assert!(
                hit.point.distance(at + vel * 0.7 - Vec3::Y * 0.3) < 1e-6,
                "{hit:?}"
            );
            // Every cast takes the same time, and the road moved up to the wheel does too.
            assert_eq!(WHEEL.at(&at).toi(&floor, vel), Some(hit.time));
            let (enter, exit) = WHEEL.at(&at).toi_and_exit(&floor, vel).unwrap();
            assert!(enter == hit.time && exit > enter);
            let up = floor.cast(&WHEEL.at(&at), -vel).unwrap();
            assert_eq!((up.time, up.normal), (hit.time, Vec3::NEG_Y));
            near(up.point, at - Vec3::Y * 0.3);
        }
    }
}

/// It touches in the middle of what of its tread is on the road, by one edge of it once it leans, and
/// not at all where its place is past the road's side.
#[test]
fn a_wheel_touches_in_the_middle_of_what_is_on_the_road() {
    let road = FLOOR.0.at(&FLOOR.1);
    // The road ends at x = 5.
    for (x, lean, want) in [
        (0.0, 0.0, Some(0.0)),
        (4.95, 0.0, Some(4.925)),
        (5.05, 0.0, Some(4.975)),
        (0.0, 1e-6, Some(0.0)),
        (0.0, 1e-3, Some(-0.1)),
        (0.0, -1e-3, Some(0.1)),
        (5.11, 0.0, None),
    ] {
        let at = Transform3d::from_translation(Vec3::new(x, 1.0, 2.0))
            .with_rotation(Quat::from_rotation_z(lean));
        let hit = WHEEL.at(&at).cast(&road, Vec3::NEG_Y);
        assert_eq!(hit.is_some(), want.is_some(), "at {x}: {hit:?}");
        if let (Some(hit), Some(want)) = (hit, want) {
            assert_eq!(hit.normal, Vec3::Y);
            let point = Vec3::new(want, 0.0, 2.0);
            assert!(hit.point.distance(point) < 5e-4, "at {x}: {hit:?}");
        }
    }
}

/// A coin lies on its flat side: on the middle of it, or of the part of it that is on a table.
#[test]
fn a_coin_touches_in_the_middle_of_what_is_on_the_table() {
    let coin = Cylinder3d::new(Vec3::NEG_Y * 0.01, Vec3::Y * 0.01, 0.5);
    let table = FLOOR.0.at(&FLOOR.1);
    for (from, want) in [
        (Vec3::new(1.0, 1.0, 2.0), Vec3::new(1.0, 0.0, 2.0)),
        (Vec3::new(5.0, 1.0, 2.0), Vec3::new(4.75, 0.0, 2.0)),
        (Vec3::new(-5.3, 1.0, 2.0), Vec3::new(-4.9, 0.0, 2.0)),
        (Vec3::new(1.0, 1.0, 5.4), Vec3::new(1.0, 0.0, 4.95)),
    ] {
        let hit = coin.at(&from).cast(&table, Vec3::NEG_Y).unwrap();
        assert!((hit.time - 0.99).abs() < 2e-7, "{hit:?}");
        assert_eq!(hit.normal, Vec3::Y);
        near(hit.point, want);
    }
}

/// A ramp, as a turned box and as a polyhedron, and a wheel that rolls down onto it.
#[test]
fn a_wheel_touches_a_ramp_square_on() {
    let turn = Quat::from_rotation_x(0.3);
    let up = turn * Vec3::Y;
    let block = Box3d::new(Vec3::new(400.0, 1.0, 400.0));
    let hull = Poly3d::from(block);
    let ramp = Transform3d::from_translation(-up).with_rotation(turn);
    let from = Vec3::new(3.0, 5.0, 1.0);
    let vel = Vec3::new(0.0, -2.0, 3.0);
    let want = (from.dot(up) - 0.3) / -vel.dot(up);
    let at = &from;
    for hit in [
        WHEEL.at(at).cast(&block.at(&ramp), vel),
        WHEEL.at(at).cast(&hull.at(&ramp), vel),
    ] {
        let hit = hit.unwrap();
        assert!((hit.time - want).abs() < 1e-6, "{hit:?}, not at {want}");
        assert!(hit.normal.distance(up) < 1e-6, "{hit:?}");
        near(hit.point, from + want * vel - 0.3 * up);
    }
}

/// Where a move stops, a skin off the road, and what it says of it: as exact on a large road.
#[test]
fn a_move_stops_a_skin_above_a_large_road() {
    let road = Box3d::new(Vec3::new(2000.0, 1.0, 2000.0));
    // Of half its length, 0.1.
    let skin = 0.1 / 256.0;
    let from = Vec3::new(1.0, 0.8, 2.0);
    let slide = WHEEL
        .at(&from)
        .move_and_slide([road.at(&FLOOR.1)], Vec3::new(0.0, -2.0, 1.0), 1.0);
    let end = from + slide.moved;
    assert!((end.y - 0.3 - skin).abs() < 0.2 * skin, "{end}");
    assert!((end.z - 3.0).abs() < 1e-5, "{end}");
    let [hit] = slide.hits() else {
        panic!("one hit: {slide:?}");
    };
    assert_eq!(hit.normal, Vec3::Y);
    assert!(
        hit.point.y.abs() < 1e-6 && (hit.point.x - 1.0).abs() < 1e-6,
        "{hit:?}"
    );
}

/// A block whose top is further along -x than its bottom, and a leaning barrel that comes down beside
/// it, its lowest place 1e-3 past the top's side: a skin above the top, that side's plane is as far out as
/// that, but the top isn't. The point said to be on the block was past it by as much.
#[test]
fn a_barrel_beside_a_blocks_top_touches_the_block() {
    let corner = |k: usize| {
        let sign = |bit: usize| if k >> bit & 1 == 0 { -1.0 } else { 1.0 };
        let y = 0.5 * sign(1) - 0.5;
        Vec3::new(sign(0) - 0.5 * y, y, sign(2))
    };
    let block = Poly3d::new((0..8).map(corner).collect::<Vec<_>>());
    let barrel = Cylinder3d::new(Vec3::NEG_Y, Vec3::Y, 1.0);
    let turn = Quat::from_rotation_z(0.5);
    // Its lowest place, from its middle: along its axis by 1, and across it by 1.
    let lowest = turn * Vec3::new(-1.0, -1.0, 0.0);
    let from = Vec3::new(-1.001, 0.5, 0.0) - lowest;
    let at = Transform3d::from_translation(from).with_rotation(turn);
    let slide = barrel
        .at(&at)
        .move_and_slide([block.at(&Vec3::ZERO)], Vec3::NEG_Y, 1.0);
    let hit = slide.hits().first().expect("its skin is 1/256");
    assert!(hit.point.x >= -1.0 - 1e-5, "{hit:?}");
}

/// Out of a face by the face's own normal and as deep as it is, not by EPA's, good to 1%: out of a large
/// floor and a tilted one too, for `penetrates`, a `cast` and a move, which goes a skin further.
#[test]
fn a_barrel_goes_out_of_a_floor_straight_up() {
    for (half, tilt) in [(10.0, 0.0), (10.0, 0.3), (3000.0, 0.3), (20_000.0, 0.0)] {
        let turn = Quat::from_rotation_x(tilt);
        let up = turn * Vec3::Y;
        let floor = Box3d::new(Vec3::new(half, 1.0, half));
        let floor_at = Transform3d::from_translation(-up).with_rotation(turn);
        let floor = floor.at(&floor_at);
        for k in 0..100 {
            let way = 0.7 * k as f32;
            let leans = Quat::from_rotation_y(way) * Quat::from_rotation_z(0.4 * way.sin());
            let axis = leans * Vec3::Y;
            let reach = axis.dot(up).abs() + 0.5 * up.cross(axis).length();
            let deep = 0.05 + 0.001 * k as f32;
            let along = turn * Vec3::new(3.0 * way.sin(), 0.0, 3.0 * way.cos());
            let at =
                Transform3d::from_translation(along + up * (reach - deep)).with_rotation(leans);
            let barrel = BARREL.at(&at);
            let out = barrel.penetrates(&floor).unwrap();
            assert!(
                out.distance(up * deep) < 1e-6,
                "{out}, not {deep} up, of {half} and {tilt}"
            );
            let hit = barrel.cast(&floor, -up).unwrap();
            assert!(hit.time == 0.0 && hit.normal.distance(up) < 1e-6, "{hit:?}");
            assert!(hit.point.dot(up).abs() < 1e-6, "{hit:?}");
            let moved = barrel.move_and_slide([floor], Vec3::ZERO, 0.0).moved;
            let skin = 0.5 / 256.0;
            assert!(
                moved.distance(up * (deep + skin)) < 0.1 * skin,
                "{moved}, of {half}"
            );
        }
    }
}

#[test]
fn a_barrel_is_as_high_as_its_ends_and_as_wide_as_its_side() {
    let at = Vec3::ZERO;
    let barrel = BARREL.at(&at);
    // Past the rim, where a capsule of its ends would reach on, and a box would fill the corner.
    for (p, inside) in [
        (Vec3::new(0.0, 0.99, 0.0), true),
        (Vec3::new(0.0, 1.01, 0.0), false),
        (Vec3::new(0.49, 0.99, 0.0), true),
        (Vec3::new(0.51, 0.0, 0.0), false),
        (Vec3::new(0.35, 0.99, 0.35), true),
        (Vec3::new(0.36, 0.99, 0.36), false),
    ] {
        assert_eq!(barrel.collides(&Point.at(&p)), inside, "{p}");
        assert_eq!(barrel.penetrates(&Point.at(&p)).is_some(), inside, "{p}");
    }
}

#[test]
fn a_barrel_goes_out_the_shortest_way() {
    let floor_at = Vec3::ZERO;
    let floor = Box3d::new(Vec3::new(5.0, 1.0, 5.0));
    // By its end, standing.
    let at = Vec3::new(0.3, 1.9, 0.4);
    out(
        BARREL.at(&at).penetrates(&floor.at(&floor_at)),
        Vec3::Y * 0.1,
    );
    // By its side, against a wall as high as it.
    let wall = Box3d::new(Vec3::new(1.0, 5.0, 5.0));
    let at = Vec3::new(-1.4, 0.3, 0.2);
    out(
        BARREL.at(&at).penetrates(&wall.at(&floor_at)),
        Vec3::X * -0.1,
    );
    // Beside another, by their sides, along the way between their axes.
    let at = Vec3::new(0.48, 0.3, 0.64);
    out(
        BARREL.at(&at).penetrates(&BARREL.at(&floor_at)),
        0.2 * Vec3::new(0.6, 0.0, 0.8),
    );
}

#[test]
fn a_ball_rolls_off_a_rim() {
    // Beside the rim of the barrel's top, the way out is from the rim's nearest place.
    let ball_at = Vec3::new(0.5 + 0.3 * 0.6, 1.0 + 0.3 * 0.8, 0.0);
    let found = Ball::new(0.4)
        .at(&ball_at)
        .penetrates(&BARREL.at(&Vec3::ZERO));
    out(found, 0.1 * Vec3::new(0.6, 0.8, 0.0));
}

#[test]
fn a_cylinders_box_holds_its_two_flat_sides() {
    let (min, max) = BARREL.at(&Vec3::new(3.0, 1.0, -2.0)).bounding_box();
    assert_eq!(
        (min, max),
        (Vec3::new(2.5, 0.0, -2.5), Vec3::new(3.5, 2.0, -1.5))
    );
    // Leaning by 45° about z, twice as large.
    let lean = Transform3d::from_rotation(Quat::from_rotation_z(FRAC_PI_4)).with_scale(2.0);
    let (min, max) = BARREL.at(&lean).bounding_box();
    let out = (2.0 + 1.0) * FRAC_1_SQRT_2;
    near(max, Vec3::new(out, out, 1.0));
    near(min, -max);
}

/// Stretched, its flat sides are ellipses.
#[cfg(feature = "bevy")]
#[test]
fn a_stretched_cylinder_is_as_wide_as_it_is_stretched() {
    use bevy::prelude::Transform;
    let wide = Transform::from_scale(Vec3::new(2.0, 1.5, 1.0));
    let (min, max) = BARREL.at(&wide).bounding_box();
    near(max, Vec3::new(1.0, 1.5, 0.5));
    near(min, -max);
    // Leaning by 45° about z: each end's middle 1.5 out along its axis, and its rim 1 across.
    let lean = wide.with_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let (min, max) = BARREL.at(&lean).bounding_box();
    near(
        max,
        Vec3::new(2.5 * FRAC_1_SQRT_2, 2.5 * FRAC_1_SQRT_2, 0.5),
    );
    near(min, -max);
    // Past its narrow way, and within its wide one.
    let wide = BARREL.at(&wide);
    assert!(wide.collides(&Point.at(&Vec3::new(0.99, 1.49, 0.0))));
    assert!(!wide.collides(&Point.at(&Vec3::new(0.0, 1.49, 0.51))));
    let hit = Ball::new(0.5)
        .at(&Vec3::new(4.0, 0.2, 0.0))
        .cast(&wide, Vec3::NEG_X)
        .unwrap();
    assert!((hit.time - 2.5).abs() < 1e-4);
    near(hit.normal, Vec3::X);
    near(hit.point, Vec3::new(1.0, 0.2, 0.0));
}

#[test]
fn a_barrel_slides_along_the_floor_and_a_wall() {
    let wall = (
        Box3d::new(Vec3::new(1.0, 5.0, 5.0)),
        Vec3::new(2.0, 0.0, 0.0),
    );
    let at = Vec3::new(0.0, 1.0, 0.0);
    let solid = [FLOOR.0.at(&FLOOR.1), wall.0.at(&wall.1)];
    // Down onto the floor it stands on, and into the wall 0.5 from its side.
    let slide = BARREL
        .at(&at)
        .move_and_slide(solid, Vec3::new(1.0, -1.0, 1.0), 1.0);
    near(slide.vel, Vec3::Z);
    let skin = 0.5 / 256.0;
    let end = at + slide.moved;
    assert!(
        (end - Vec3::new(0.5, 1.0, 1.0)).abs().max_element() < 2.0 * skin,
        "{end}"
    );
    assert!(!solid.iter().any(|solid| BARREL.at(&end).collides(solid)));
}

/// A wheel keeps the skin of its narrower way however it leans, where the box around it widens.
#[test]
fn a_wheels_skin_is_its_own_not_its_boxs() {
    let floor = Box3d::new(Vec3::splat(1.0));
    for angle in [0.0, 0.3, FRAC_PI_4, 1.2] {
        let turn = Quat::from_rotation_z(angle);
        let high = Transform3d::from_translation(Vec3::Y * 2.0).with_rotation(turn);
        let slide = WHEEL
            .at(&high)
            .move_and_slide([floor.at(&Vec3::ZERO)], Vec3::NEG_Y, 1.0);
        let down = Transform3d {
            translation: high.translation + slide.moved,
            ..high
        };
        let gap = WHEEL.at(&down).bounding_box().0.y - 1.0;
        let skin = 0.1 / 256.0;
        assert!(
            (0.9 * skin..1.2 * skin).contains(&gap),
            "{gap} of {skin} at {angle}"
        );
    }
}

#[test]
fn a_cylinders_volume_is_its_flat_sides_area_times_its_length() {
    assert!((BARREL.volume() - PI * 0.25 * 2.0).abs() < 1e-6);
    assert!((WHEEL.volume() - PI * 0.09 * 0.2).abs() < 1e-7);
}

/// GJK's points on the barrel's side, from normals that were a little off, were kept for where a ball
/// touches it beside its rim: 5e-3 rad round the side from there, though the normal was right.
#[test]
fn a_ball_beside_a_rim_touches_where_its_normal_says() {
    let barrel = Cylinder3d::new(
        Vec3::new(0.52753234, 0.2669633, 1.3363557),
        Vec3::new(0.52753234, 0.2669633, -0.48253155),
        0.75327,
    );
    let (ball, barrel_at) = (
        Ball::new(1.6191446),
        Vec3::new(-1.210629, -2.157745, -2.8885746),
    );
    let (from, vel) = (
        Vec3::new(1.588439, 0.3760736, -1.2093766),
        Vec3::new(-8.848573, -8.04217, -4.935007),
    );
    // As drawn, and from beside there.
    for k in 0..200 {
        let from = from + Vec3::new(0.7, -0.4, 0.2) * (k as f32 * 1e-4);
        let hit = ball.at(&from).cast(&barrel.at(&barrel_at), vel).unwrap();
        let want = from + vel * hit.time - hit.normal * ball.radius;
        assert!(
            hit.point.distance(want) < 4e-4,
            "{hit:?} from {from}, want {want}"
        );
    }
}

/// GJK's points about a place on the side lie nearly on one plane along the axis, where EPA's first
/// step broke, and the way out was along the barrel, half its length.
#[test]
fn a_point_that_touches_a_side_goes_straight_out() {
    let barrel = Cylinder3d::new(
        Vec3::new(-1.0556333, -0.3210938, -1.0686523),
        Vec3::new(0.76633286, -0.0053164214, 0.8259678),
        0.41089678,
    );
    let at = Vec3::new(-2.990694, 2.587129, -1.6630057);
    let axis = (barrel.b - barrel.a).normalize();
    let (u, v) = axis.any_orthonormal_pair();
    for k in 0..200 {
        let angle = 0.031 * k as f32;
        let out = u * angle.cos() + v * angle.sin();
        let along = barrel.a.lerp(barrel.b, 0.2 + 0.003 * k as f32);
        let p = at + along + out * barrel.radius;
        let slide = barrel
            .at(&at)
            .move_and_slide([Point.at(&p)], Vec3::ZERO, 0.0);
        // Out by the skin and the step back beyond it, away from the point.
        let skin = barrel.radius / 256.0;
        let error = (slide.moved + out * skin).length();
        assert!(error < 0.1 * skin, "{} at {k}", slide.moved);
    }
}
