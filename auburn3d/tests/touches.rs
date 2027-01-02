//! `each_touch`: the places where two shapes touch, worked out by hand. The randomized suite checks them
//! by the exact truth, in scenes drawn at random.

use auburn3d::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2};

/// A floor whose top is at y = 0.
const FLOOR: Box3d = Box3d::new(Vec3::new(10.0, 1.0, 10.0));
const FLOOR_AT: Vec3 = Vec3::new(0.0, -1.0, 0.0);

/// The touches, in order of their places.
fn touches<S: Shape, T: Transformation3d, S2: Shape, T2: Transformation3d>(
    a: &Collider<'_, S, T>,
    b: &Collider<'_, S2, T2>,
    near: f32,
) -> Vec<Touch> {
    let mut all = Vec::new();
    a.each_touch(b, near, |touch| all.push(touch));
    let rounded = |touch: &Touch| (touch.point * 1000.0).round().to_array().map(|x| x as i64);
    all.sort_by_key(rounded);
    all
}

/// That the touches are these, each a place, a normal and a depth, in any order.
#[track_caller]
fn assert_are(touches: &[Touch], want: &[(Vec3, Vec3, f32)]) {
    let near = |touch: &Touch, &(point, normal, depth): &(Vec3, Vec3, f32)| {
        (touch.point - point).length() < 1e-4
            && (touch.normal - normal).length() < 1e-4
            && (touch.depth - depth).abs() < 1e-5
    };
    let all = want
        .iter()
        .all(|want| touches.iter().any(|touch| near(touch, want)));
    assert!(
        all && touches.len() == want.len(),
        "got {touches:#?}, want {want:#?}"
    );
}

/// The corners of a rectangle at a height, `x` and `z` each way from the origin.
fn corners(x: f32, y: f32, z: f32) -> [Vec3; 4] {
    [(-x, -z), (-x, z), (x, -z), (x, z)].map(|(x, z)| Vec3::new(x, y, z))
}

fn box_poly(half: Vec3) -> Poly3d {
    let ends = |x: f32| [-x, x];
    let mut points = Vec::new();
    for x in ends(half.x) {
        for y in ends(half.y) {
            points.extend(ends(half.z).map(|z| Vec3::new(x, y, z)));
        }
    }
    Poly3d::new(points)
}

#[test]
fn a_box_on_a_floor_touches_at_its_four_corners() {
    let crate_box = Box3d::new(Vec3::new(0.5, 1.0, 0.25));
    let floor = FLOOR.at(&FLOOR_AT);
    let want = corners(0.5, 0.0, 0.25).map(|p| (p, Vec3::Y, 0.125));
    let at = Vec3::new(0.0, 0.875, 0.0);
    assert_are(&touches(&crate_box.at(&at), &floor, 0.0), &want);
    // The same turned about y by a whole turn's quarter, of any type, and as polyhedra.
    let turned = Transform3d::from_translation(at).with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let across = corners(0.25, 0.0, 0.5).map(|p| (p, Vec3::Y, 0.125));
    assert_are(&touches(&crate_box.at(&turned), &floor, 0.0), &across);
    let (poly, slab) = (box_poly(crate_box.half_size), box_poly(FLOOR.half_size));
    assert_are(&touches(&poly.at(&at), &floor, 0.0), &want);
    assert_are(
        &touches(&crate_box.at(&at), &slab.at(&FLOOR_AT), 0.0),
        &want,
    );
    assert_are(&touches(&poly.at(&at), &slab.at(&FLOOR_AT), 0.0), &want);
    // From the floor's side, the places are on the crate's bottom, and the way out is down.
    let from_floor = corners(0.5, -0.125, 0.25).map(|p| (p, Vec3::NEG_Y, 0.125));
    assert_are(&touches(&floor, &crate_box.at(&at), 0.0), &from_floor);
}

#[test]
fn a_box_over_an_edge_touches_on_what_is_over_the_other() {
    // Half of it is over the edge of a table 2 wide.
    let table = Box3d::cube(1.0);
    let crate_box = Box3d::cube(0.5);
    let touches = touches(
        &crate_box.at(&Vec3::new(1.0, 1.5, 0.0)),
        &table.at(&Vec3::ZERO),
        0.0,
    );
    let places = [(0.5, -0.5), (0.5, 0.5), (1.0, -0.5), (1.0, 0.5)];
    let want = places.map(|(x, z)| (Vec3::new(x, 1.0, z), Vec3::Y, 0.0));
    assert_are(&touches, &want);
}

#[test]
fn crossed_beams_touch_where_their_edges_cross() {
    // No corner of either is over the other.
    let beam = Box3d::new(Vec3::new(2.0, 0.25, 0.125));
    let turned = Transform3d::from_translation(Vec3::new(0.0, 0.49, 0.0))
        .with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let want = corners(0.125, 0.25, 0.125).map(|p| (p, Vec3::Y, 0.01));
    assert_are(
        &touches(&beam.at(&turned), &beam.at(&Vec3::ZERO), 0.0),
        &want,
    );
}

#[test]
fn a_box_that_crosses_another_at_an_eighth_of_a_turn_touches_at_eight_places() {
    // Two squares that share their middle, one turned by 45°, have an octagon in common.
    let slab = Box3d::new(Vec3::new(1.0, 0.5, 1.0));
    let turned = Transform3d::from_translation(Vec3::new(0.0, 1.0, 0.0))
        .with_rotation(Quat::from_rotation_y(FRAC_PI_4));
    let cut = SQRT_2 - 1.0;
    let mut want = Vec::new();
    for (long, short) in [(1.0, cut), (1.0, -cut), (-1.0, cut), (-1.0, -cut)] {
        want.push((Vec3::new(long, 0.5, short), Vec3::Y, 0.0));
        want.push((Vec3::new(short, 0.5, long), Vec3::Y, 0.0));
    }
    assert_are(
        &touches(&slab.at(&turned), &slab.at(&Vec3::ZERO), 0.0),
        &want,
    );
}

#[test]
fn a_crate_right_on_another_touches_at_each_corner_once() {
    // A corner of each and two crossings are at every one of them.
    let crate_box = Box3d::cube(0.5);
    for turn in [
        Quat::IDENTITY,
        Quat::from_rotation_y(FRAC_PI_2),
        Quat::from_rotation_x(0.7),
    ] {
        let below = Transform3d::from_translation(Vec3::new(3.0, 2.0, 1.0)).with_rotation(turn);
        let above = below.with_translation(below.translation + turn * Vec3::Y);
        let touches = touches(&crate_box.at(&above), &crate_box.at(&below), 0.01);
        let want =
            corners(0.5, 0.5, 0.5).map(|p| (below.translation + turn * p, turn * Vec3::Y, 0.0));
        assert_are(&touches, &want);
    }
}

#[test]
fn a_tilted_box_touches_at_the_side_it_leans_on_and_nearly_at_the_other() {
    // 2 wide, its right side higher by 0.02 and its left one 0.001 into the floor.
    let tilt = 0.01f32.asin();
    let (half, turn) = (Box3d::cube(1.0), Quat::from_rotation_z(tilt));
    let lowest = turn * Vec3::new(-1.0, -1.0, 0.0);
    let at =
        Transform3d::from_translation(Vec3::new(0.0, -0.001 - lowest.y, 0.0)).with_rotation(turn);
    let floor = FLOOR.at(&FLOOR_AT);
    let leans = touches(&half.at(&at), &floor, 0.01);
    assert_eq!(leans.len(), 2, "{leans:?}");
    let near = touches(&half.at(&at), &floor, 0.05);
    assert_eq!(near.len(), 4, "{near:?}");
    for touch in near {
        assert!((touch.normal - Vec3::Y).length() < 1e-5 && touch.point.y.abs() < 1e-5);
        let depth = if touch.point.x < 0.0 {
            0.001
        } else {
            0.001 - 0.02
        };
        assert!((touch.depth - depth).abs() < 1e-5, "{touch:?}");
    }
}

#[test]
fn a_box_through_a_thin_plate_touches_its_near_side() {
    // Its bottom is out below the plate, and the shortest way out is up.
    let plate = Box3d::new(Vec3::new(2.0, 0.01, 2.0));
    let crate_box = Box3d::cube(0.5);
    let at = Vec3::new(0.0, 0.48, 0.0);
    let want = corners(0.5, 0.01, 0.5).map(|p| (p, Vec3::Y, 0.03));
    assert_are(
        &touches(&crate_box.at(&at), &plate.at(&Vec3::ZERO), 0.0),
        &want,
    );
}

#[test]
fn a_wedge_deep_in_a_floor_of_any_size_touches_at_each_corner_on_its_outline() {
    // Its top corner is just past its base's edge, seen from above, over a side 0.012 rad from upright.
    // On a floor of 512 or more, that corner was left out: a line down through it, good to a rounding
    // of the floor's size, went into that side further down than counts as the same place.
    let base = [(-1.0, 0.0), (1.0, 0.0), (0.0, 2.0)].map(|(x, z)| Vec3::new(x, -3.0, z));
    let top = Vec3::new(0.0, -0.5, -0.03);
    let wedge = Poly3d::new(vec![base[0], base[1], base[2], top]);
    let at = |p: Vec3| Vec3::new(p.x, 0.0, p.z);
    let want = [
        (at(base[0]), Vec3::Y, 3.0),
        (at(base[1]), Vec3::Y, 3.0),
        (at(base[2]), Vec3::Y, 3.0),
        (at(top), Vec3::Y, 0.5),
    ];
    for half in [8.0, 64.0, 512.0, 4096.0] {
        let floor = Box3d::cube(half);
        let floor_at = Vec3::new(0.0, -half, 0.0);
        assert_are(
            &touches(&wedge.at(&Vec3::ZERO), &floor.at(&floor_at), 0.0),
            &want,
        );
    }
}

#[test]
fn a_box_balanced_on_an_edge_touches_along_it() {
    let crate_box = Box3d::cube(0.5);
    let at = Transform3d::from_translation(Vec3::new(0.0, 0.5 * SQRT_2 - 0.01, 0.0))
        .with_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let want = [-0.5, 0.5].map(|z| (Vec3::new(0.0, 0.0, z), Vec3::Y, 0.01));
    assert_are(
        &touches(&crate_box.at(&at), &FLOOR.at(&FLOOR_AT), 0.0),
        &want,
    );
    // And on a corner, at it alone.
    let (from, to) = (Vec3::ONE.normalize(), Vec3::NEG_Y);
    let onto = Quat::from_rotation_arc(from, to);
    let at =
        Transform3d::from_translation(Vec3::Y * (0.5 * 3.0f32.sqrt() - 0.01)).with_rotation(onto);
    let touches = touches(&crate_box.at(&at), &FLOOR.at(&FLOOR_AT), 0.0);
    assert_are(&touches, &[(Vec3::ZERO, Vec3::Y, 0.01)]);
}

#[test]
fn a_ridge_in_a_notch_touches_across_the_shortest_way_out_alone() {
    // A roof, whose ridge is along z, under a flat box: it touches at the ridge's two ends.
    let roof = Poly3d::new([
        Vec3::new(-1.0, 0.0, -1.0),
        Vec3::new(1.0, 0.0, -1.0),
        Vec3::new(0.0, 0.5, -1.0),
        Vec3::new(-1.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(0.0, 0.5, 1.0),
    ]);
    let slab = Box3d::new(Vec3::new(2.0, 0.5, 2.0));
    let at = Vec3::new(0.0, 0.99, 0.0);
    let want = [-1.0, 1.0].map(|z| (Vec3::new(0.0, 0.5, z), Vec3::Y, 0.01));
    assert_are(&touches(&slab.at(&at), &roof.at(&Vec3::ZERO), 0.0), &want);
    // A bridge that is nearly flat is touched on both sides of its fold, by a gap that grows from it.
    let fold = Poly3d::new([
        Vec3::new(-1.0, -0.01, -1.0),
        Vec3::new(1.0, -0.01, -1.0),
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(-1.0, -0.01, 1.0),
        Vec3::new(1.0, -0.01, 1.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, -1.0, 0.0),
    ]);
    let touches = touches(
        &slab.at(&Vec3::new(0.0, 0.5, 0.0)),
        &fold.at(&Vec3::ZERO),
        0.05,
    );
    let on_fold = [-1.0, 1.0].map(|z| (Vec3::new(0.0, 0.0, z), Vec3::Y, 0.0));
    let beside = corners(1.0, -0.01, 1.0).map(|p| (p, Vec3::Y, -0.01));
    assert_are(&touches, &[&on_fold[..], &beside[..]].concat());
}

/// Two blades tip to tip touch at both ends of what their tips have in common, as near as those are,
/// however little the one is beside the other: though a line along an axis that parts them can miss the
/// other's tip, and one that doesn't goes in along both of its steep sides.
#[test]
fn blades_tip_to_tip_touch_as_near_as_their_tips_are() {
    // Its tip is 1 long, at the origin, and it is 0.1 wide from 2 below on the one side, to `low` on
    // the other.
    let blade = |up: f32, low: f32| {
        let side = |z: f32, low: f32| [0.5, -0.5].map(|x| Vec3::new(x, -low * up, z));
        Poly3d::new([side(0.0, 0.0), side(0.05, 2.0), side(-0.05, low)].concat())
    };
    // With a base that is square to the way between them, and with none.
    for low in [2.0, 1.0] {
        let (below, above) = (blade(1.0, low), blade(-1.0, low));
        for apart in [1e-3, 0.1] {
            for beside in [0.0, 1e-5, 1e-4, 1e-3, 1e-2] {
                let at = Vec3::new(0.25, apart, beside);
                let found = touches(&above.at(&at), &below.at(&Vec3::ZERO), 0.2);
                let distance = f32::hypot(apart, beside);
                let is_there = |x: f32| {
                    found.iter().any(|touch| {
                        (touch.point - Vec3::X * x).length() < 2e-5
                            && (touch.depth + distance).abs() < 1e-6
                    })
                };
                assert!(
                    found.len() == 2 && is_there(-0.25) && is_there(0.5),
                    "{low} low, {apart} apart and {beside} beside: {found:#?}"
                );
            }
        }
    }
}

#[test]
fn polyhedra_with_too_many_edges_for_every_pair_of_them_touch_as_the_others() {
    // Two drums of 40 sides, one on the other, and one on a floor.
    let ring = |y: f32| {
        (0..40).map(move |k| {
            let angle = std::f32::consts::TAU * k as f32 / 40.0;
            Vec3::new(angle.cos(), y, angle.sin())
        })
    };
    let drum = Poly3d::new(ring(-0.5).chain(ring(0.5)).collect::<Vec<_>>());
    let at = Vec3::new(0.0, 0.49, 0.0);
    let want: Vec<_> = ring(0.0).map(|p| (p, Vec3::Y, 0.01)).collect();
    assert_are(&touches(&drum.at(&at), &FLOOR.at(&FLOOR_AT), 0.0), &want);
    // Turned by half a side, the corners of either are out of the other: each side crosses two.
    let turned = Transform3d::from_translation(Vec3::new(0.0, 0.99, 0.0))
        .with_rotation(Quat::from_rotation_y(std::f32::consts::TAU / 80.0));
    let touches = touches(&drum.at(&turned), &drum.at(&Vec3::ZERO), 0.0);
    assert_eq!(touches.len(), 80);
    for touch in touches {
        assert!((touch.normal - Vec3::Y).length() < 1e-5);
        assert!((touch.point.y - 0.5).abs() < 1e-5 && (touch.depth - 0.01).abs() < 1e-5);
    }
}

/// A capsule along x, 2 between its ends and of radius 0.25.
const LOG: Capsule = Capsule::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.25);

#[test]
fn a_capsule_on_a_floor_touches_at_both_ends_or_at_the_one_it_stands_on() {
    let floor = FLOOR.at(&FLOOR_AT);
    let ends = [-1.0, 1.0].map(|x| (Vec3::new(x, 0.0, 0.0), Vec3::Y, 0.05));
    let at = Vec3::new(0.0, 0.2, 0.0);
    assert_are(&touches(&LOG.at(&at), &floor, 0.0), &ends);
    let slab = box_poly(FLOOR.half_size);
    assert_are(&touches(&LOG.at(&at), &slab.at(&FLOOR_AT), 0.0), &ends);
    // From the floor's side: on the capsule, and down.
    let from_floor = [-1.0, 1.0].map(|x| (Vec3::new(x, -0.05, 0.0), Vec3::NEG_Y, 0.05));
    assert_are(&touches(&floor, &LOG.at(&at), 0.0), &from_floor);
    // Standing on its end.
    let stands = Transform3d::from_translation(Vec3::new(0.0, 1.24, 0.0))
        .with_rotation(Quat::from_rotation_z(FRAC_PI_2));
    let foot = [(Vec3::ZERO, Vec3::Y, 0.01)];
    assert_are(&touches(&LOG.at(&stands), &floor, 0.0), &foot);
}

#[test]
fn a_capsule_over_a_beam_touches_at_its_edges() {
    let beam = Box3d::new(Vec3::new(0.25, 0.5, 2.0));
    let want = [-0.25, 0.25].map(|x| (Vec3::new(x, 0.5, 0.0), Vec3::Y, 0.0));
    let at = Vec3::new(0.0, 0.75, 0.0);
    assert_are(&touches(&LOG.at(&at), &beam.at(&Vec3::ZERO), 0.0), &want);
    // Past the end of one, at that and at its own end.
    let at = Vec3::new(-1.125, 0.75, 0.0);
    let want = [-0.25, -0.125].map(|x| (Vec3::new(x, 0.5, 0.0), Vec3::Y, 0.0));
    assert_are(&touches(&LOG.at(&at), &beam.at(&Vec3::ZERO), 0.0), &want);
}

#[test]
fn a_capsule_along_an_edge_touches_at_both_ends_by_its_own_way_out() {
    // It leans on a step's edge along x, up and out at 45°.
    let step = Box3d::new(Vec3::new(3.0, 1.0, 1.0));
    let out = Vec3::new(0.0, 1.0, 1.0) / SQRT_2;
    let at = Vec3::new(0.0, 1.0, 1.0) + out * 0.24;
    let want = [-1.0, 1.0].map(|x| (Vec3::new(x, 1.0, 1.0), out, 0.01));
    assert_are(&touches(&LOG.at(&at), &step.at(&Vec3::ZERO), 0.0), &want);
}

#[test]
fn a_wire_nearly_along_an_edge_touches_where_it_crosses_it() {
    // A wire 2 mm thick and 8 m long crosses the edge of a 2 m crate at 0.0009 rad, 1 mm off it. Beside
    // the crate's corners, it is over 0.1 mm further off than that, and the crossing of two edges so
    // nearly parallel is none of the places looked at.
    let half = Vec3::ONE;
    let (crate_box, rock) = (Box3d::new(half), box_poly(half));
    let out = Vec3::new(0.0, 1.0, 1.0).normalize();
    let along = Quat::from_axis_angle(out, 9e-4) * Vec3::X;
    let crossing = Vec3::new(0.2, 1.0, 1.0);
    for (from, to) in [(-5.0, 3.0), (-3.0, 5.0)] {
        let wire = Capsule::new(from * along, to * along, 0.001);
        let at = crossing + out * 0.002;
        for touches in [
            touches(&wire.at(&at), &crate_box.at(&Vec3::ZERO), 0.00102),
            touches(&wire.at(&at), &rock.at(&Vec3::ZERO), 0.00102),
        ] {
            let [touch] = touches[..] else {
                panic!("{touches:#?}");
            };
            // Where along the edge is good to a rounding over the angle.
            assert!((touch.point - crossing).length() < 0.02, "{touch:?}");
            assert!((touch.normal - out).length() < 1e-2, "{touch:?}");
            assert!((touch.depth + 0.001).abs() < 1e-5, "{touch:?}");
        }
    }
}

#[test]
fn capsules_side_by_side_touch_where_the_shorter_one_ends_and_crossed_ones_once() {
    let short = Capsule::new(Vec3::new(-0.5, 0.0, 0.0), Vec3::new(0.5, 0.0, 0.0), 0.25);
    let at = Vec3::new(0.0, 0.49, 0.0);
    let want = [-0.5, 0.5].map(|x| (Vec3::new(x, 0.25, 0.0), Vec3::Y, 0.01));
    assert_are(&touches(&short.at(&at), &LOG.at(&Vec3::ZERO), 0.0), &want);
    // Each past the other's end: over what they share.
    let want = [0.5, 1.0].map(|x| (Vec3::new(x, 0.25, 0.0), Vec3::Y, 0.01));
    let at = Vec3::new(1.5, 0.49, 0.0);
    assert_are(&touches(&LOG.at(&at), &LOG.at(&Vec3::ZERO), 0.0), &want);
    // Crossed, at the place where they cross.
    let across = Transform3d::from_translation(Vec3::new(0.3, 0.49, 0.2))
        .with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let want = [(Vec3::new(0.3, 0.25, 0.0), Vec3::Y, 0.01)];
    assert_are(&touches(&LOG.at(&across), &LOG.at(&Vec3::ZERO), 0.0), &want);
    // End to end.
    let want = [(Vec3::new(1.25, 0.0, 0.0), Vec3::X, 0.01)];
    let at = Vec3::new(2.49, 0.0, 0.0);
    assert_are(&touches(&LOG.at(&at), &LOG.at(&Vec3::ZERO), 0.0), &want);
}

#[test]
fn a_ball_and_a_point_touch_once() {
    let ball = Ball::new(0.5);
    let floor = FLOOR.at(&FLOOR_AT);
    let below = [(Vec3::new(1.0, 0.0, 2.0), Vec3::Y, 0.1)];
    assert_are(
        &touches(&ball.at(&Vec3::new(1.0, 0.4, 2.0)), &floor, 0.0),
        &below,
    );
    let far_in = [(Vec3::new(1.0, 0.0, 2.0), Vec3::Y, 0.25)];
    assert_are(
        &touches(&Point.at(&Vec3::new(1.0, -0.25, 2.0)), &floor, 0.0),
        &far_in,
    );
    let beside = [(Vec3::new(0.5, 0.0, 0.0), Vec3::X, 0.25)];
    let at = Vec3::new(0.75, 0.0, 0.0);
    assert_are(&touches(&ball.at(&at), &ball.at(&Vec3::ZERO), 0.0), &beside);
    // Two whose middles are the same part along some axis, as `penetrates` has it.
    let same = touches(&ball.at(&Vec3::ZERO), &ball.at(&Vec3::ZERO), 0.0);
    assert_eq!(same.len(), 1);
    assert!((same[0].depth - 1.0).abs() < 1e-6 && (same[0].normal.length() - 1.0).abs() < 1e-6);
}

#[test]
fn near_is_how_far_apart_they_may_be() {
    let (ball, crate_box) = (Ball::new(0.5), Box3d::cube(0.5));
    let floor = FLOOR.at(&FLOOR_AT);
    let at = Vec3::new(0.0, 0.625, 0.0);
    for near in [0.0, 0.1] {
        assert_eq!(touches(&ball.at(&at), &floor, near), []);
        assert_eq!(touches(&crate_box.at(&at), &floor, near), []);
        assert_eq!(touches(&LOG.at(&(at - Vec3::Y * 0.25)), &floor, near), []);
    }
    let below = [(Vec3::ZERO, Vec3::Y, -0.125)];
    assert_are(&touches(&ball.at(&at), &floor, 0.125), &below);
    let below = corners(0.5, 0.0, 0.5).map(|p| (p, Vec3::Y, -0.125));
    assert_are(&touches(&crate_box.at(&at), &floor, 0.125), &below);
    // Touching exactly is touching, as in `collides`.
    let at = Vec3::new(0.0, 0.5, 0.0);
    assert_are(
        &touches(&ball.at(&at), &floor, 0.0),
        &[(Vec3::ZERO, Vec3::Y, 0.0)],
    );
    let below = corners(0.5, 0.0, 0.5).map(|p| (p, Vec3::Y, 0.0));
    assert_are(&touches(&crate_box.at(&at), &floor, 0.0), &below);
    // Off a corner, the way between the two is from it.
    let out = Vec3::ONE.normalize();
    let at = Vec3::splat(1.0) + out * 0.01;
    let corner = [(Vec3::splat(0.5), out, -0.01)];
    assert_are(
        &touches(&crate_box.at(&at), &crate_box.at(&Vec3::ZERO), 0.02),
        &corner,
    );
}

#[test]
fn however_large_near_is_it_is_as_far_as_it_is() {
    let floor = FLOOR.at(&FLOOR_AT);
    let slab = box_poly(FLOOR.half_size);
    let over = |y: f32| Vec3::new(0.0, y, 0.0);
    for near in [1e6, 1e30, f32::INFINITY] {
        let ball = Ball::new(0.5);
        let below = [(Vec3::ZERO, Vec3::Y, -0.125)];
        assert_are(&touches(&ball.at(&over(0.625)), &floor, near), &below);
        assert_are(
            &touches(&ball.at(&over(0.625)), &slab.at(&FLOOR_AT), near),
            &below,
        );
        assert_are(
            &touches(&ball.at(&over(0.625)), &Point.at(&Vec3::ZERO), near),
            &below,
        );
        let below = [-1.0, 1.0].map(|x| (Vec3::X * x, Vec3::Y, -3.0));
        let log = Capsule::new(Vec3::NEG_X, Vec3::X, 0.5);
        assert_are(&touches(&log.at(&over(3.5)), &floor, near), &below);
        assert_are(
            &touches(&log.at(&over(3.5)), &slab.at(&FLOOR_AT), near),
            &below,
        );
        // Every corner of a box is near then, and its top's are no place of its underside.
        let below = corners(0.5, 0.0, 0.5).map(|p| (p, Vec3::Y, -3.0));
        let crate_box = Box3d::cube(0.5);
        assert_are(&touches(&crate_box.at(&over(3.5)), &floor, near), &below);
        assert_are(
            &touches(&crate_box.at(&over(3.5)), &slab.at(&FLOOR_AT), near),
            &below,
        );
        // A game's own ball, which is its support function alone, has GJK's place, which is up to
        // 2.1e-3 to the side, over 20,000 heights nudged by a tenth.
        let got = touches(&Round(0.5).at(&over(0.625)), &floor, near);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].point.length() < 5e-3, "{got:?}");
        assert!((got[0].normal - Vec3::Y).length() < 1e-4, "{got:?}");
        assert!((got[0].depth + 0.125).abs() < 1e-5, "{got:?}");
    }
}

#[test]
fn scaled_mirrored_and_far_away_it_is_the_same() {
    let floor = box_poly(FLOOR.half_size);
    // A wedge that is no mirror image of itself, lying on its bottom.
    let wedge = Poly3d::new([
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 2.0),
        Vec3::new(0.0, 1.0, 0.0),
    ]);
    for (scale, far) in [(1.0, 0.0), (2.0, 0.0), (0.5, 1000.0)] {
        let offset = Vec3::splat(far);
        let at = Transform3d::from_translation(offset - Vec3::Y * 0.125 * scale).with_scale(scale);
        let floor_at = Transform3d::from_translation(offset + FLOOR_AT * scale).with_scale(scale);
        let found = touches(&wedge.at(&at), &floor.at(&floor_at), 0.0);
        assert_eq!(found.len(), 3, "{found:?}");
        for corner in [Vec3::ZERO, Vec3::X, Vec3::Z * 2.0] {
            let at = offset + corner * scale;
            let is_there = |touch: &Touch| (touch.point - at).length() < 2e-4 * (1.0 + far / 500.0);
            assert!(found.iter().any(is_there), "{found:?} has none at {at}");
        }
    }
    // Mirrored through the origin, it hangs from a ceiling.
    let at = Transform3d::from_translation(Vec3::Y * 0.125).with_scale(-1.0);
    let ceiling = Vec3::Y;
    let want = [Vec3::ZERO, Vec3::NEG_X, Vec3::NEG_Z * 2.0].map(|p| (p, Vec3::NEG_Y, 0.125));
    assert_are(&touches(&wedge.at(&at), &floor.at(&ceiling), 0.0), &want);
}

/// A game's own ball, by its support function alone.
struct Round(f32);

impl Shape for Round {
    fn support(&self, dir: Vec3) -> Vec3 {
        self.0 * dir.normalize_or_zero()
    }
}

/// A game's own transformation, which lifts a shape by so much and says no more of itself.
struct Lifted(f32);

impl Transformation3d for Lifted {
    fn apply_to_origin(&self) -> Vec3 {
        Vec3::Y * self.0
    }
    fn apply(&self, point: Vec3) -> Vec3 {
        point + Vec3::Y * self.0
    }
    fn support_direction(&self, dir: Vec3) -> Vec3 {
        dir
    }
}

#[test]
fn a_shape_without_faces_that_auburn_knows_touches_once() {
    let floor = FLOOR.at(&FLOOR_AT);
    let (round, at) = (Round(0.5), Vec3::new(1.0, 0.4, 0.0));
    let below = [(Vec3::new(1.0, 0.0, 0.0), Vec3::Y, 0.1)];
    assert_are(&touches(&round.at(&at), &floor, 0.0), &below);
    let at = Vec3::new(1.0, 0.6, 0.0);
    let below = [(Vec3::new(1.0, 0.0, 0.0), Vec3::Y, -0.1)];
    assert_are(&touches(&round.at(&at), &floor, 0.2), &below);
    assert_eq!(touches(&round.at(&at), &floor, 0.05), []);
    // A flat polyhedron: a sheet that lies on the floor, somewhere on it.
    let sheet = Poly3d::new(corners(1.0, 0.0, 1.0));
    let found = touches(&sheet.at(&Vec3::new(0.0, -0.01, 0.0)), &floor, 0.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!((found[0].normal - Vec3::Y).length() < 1e-4 && (found[0].depth - 0.01).abs() < 1e-5);
    assert!(found[0].point.abs().max_element() < 1.0001);
    // A crate under a transformation that doesn't say how it turns and scales.
    let found = touches(&Box3d::cube(0.5).at(&Lifted(0.49)), &floor, 0.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!((found[0].normal - Vec3::Y).length() < 1e-4 && (found[0].depth - 0.01).abs() < 1e-5);
}

/// A game's own capsule, by its support function alone.
struct Pill(Capsule);

impl Shape for Pill {
    fn support(&self, dir: Vec3) -> Vec3 {
        self.0.support(dir)
    }
}

/// A game's own capsule whose end is beside an end of a segment touches it there, however little it is
/// in it. Deeper than a rounding, but by less than its `cast` can tell, it was at the segment's other end.
#[test]
fn a_capsule_by_its_support_points_touches_a_segment_at_the_end_it_is_beside() {
    let end = Vec3::new(0.5, -2.5, -2.5);
    let segment = Segment::new(end + Vec3::new(0.0, 4.0, 4.0), end);
    let pill = Pill(Capsule {
        a: Vec3::new(1.0, -1.5, -2.0),
        b: Vec3::new(-2.0, 1.5, 1.0),
        radius: 1.5,
    });
    let out = Vec3::new(0.0, -1.0, 1.0).normalize();
    for depth in (0..200).map(|k| k as f32 * 1e-6) {
        let at = end + out * (1.5 - depth) - pill.0.b;
        let found = touches(&pill.at(&at), &segment.at(&Vec3::ZERO), 0.0);
        for touch in &found {
            let off = (touch.point - end).length();
            assert!(off < 1e-2, "{depth} deep: {off} off, {touch:?}");
            assert!((touch.depth - depth).abs() < 1e-4, "{depth}: {touch:?}");
        }
        assert!(found.len() == 1 || depth < 1e-4, "{depth} deep: {found:?}");
    }
}

#[test]
fn shapes_held_in_an_enum_touch_as_their_own_types() {
    let at = Transform3d::from_translation(Vec3::new(0.3, 0.45, 0.2))
        .with_rotation(Quat::from_rotation_y(0.4));
    let floor = FLOOR.at(&FLOOR_AT);
    let own = touches(&Box3d::cube(0.5).at(&at), &floor, 0.01);
    assert_eq!(own.len(), 4);
    assert_eq!(touches(&Shape3d::cube(0.5).at(&at), &floor, 0.01), own);
    let any = Shape3d::box3d(FLOOR.half_size);
    assert_eq!(
        touches(&Shape3d::cube(0.5).at(&at), &any.at(&FLOOR_AT), 0.01),
        own
    );
}
