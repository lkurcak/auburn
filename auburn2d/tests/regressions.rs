//! Minimal reproducers for known bugs, grouped by the backlog item that fixes them.
//!
//! Each `#[ignore]` reason names the item's `BACKLOG.md` details file. The item un-ignores its
//! tests when it lands and moves them under "Fixed bugs". The randomized suite
//! (`tests/randomized`) covers the same bugs more broadly.

use auburn2d::prelude::*;
use auburn2d::transformation::Transformation2d;
use glam::DVec2;
use std::f32::consts::FRAC_PI_2;
use std::fmt::Debug;

fn near(got: Option<f32>, want: f32) -> bool {
    got.is_some_and(|t| (t - want).abs() < 1e-3)
}

fn near_span(got: Option<(f32, f32)>, want: (f32, f32)) -> bool {
    got.is_some_and(|(a, b)| (a - want.0).abs() < 1e-3 && (b - want.1).abs() < 1e-3)
}

fn square_poly(half: f32) -> Poly2d {
    Poly2d::from(Box2d::square(half))
}

/// Draws numbers from -1 to 1, the same ones each time, by a xorshift.
fn drawn() -> impl FnMut() -> f32 {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        ((state >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

// Fixed bugs.

/// Ball–Poly2d casts used conservative advancement, which stopped at t = 1, stalled once the
/// shapes' projections along the motion overlapped, stepped exit times by 0.01 and never went
/// below 0. They are a GJK ray cast now.
#[test]
fn ball_poly_cast_past_t_one() {
    let (a, b) = (Vec2::ZERO, Vec2::new(10.0, 0.0));
    let ball = Ball::new(1.0);
    // Ball against a Box2d of the same shape gives 8.
    assert!(near(
        ball.at(&a).toi(&Box2d::square(1.0).at(&b), Vec2::X),
        8.0
    ));
    let r = ball.at(&a).toi(&square_poly(1.0).at(&b), Vec2::X);
    assert!(near(r, 8.0), "{r:?}");
}

#[test]
fn ball_poly_cast_hits_corner() {
    // The ball meets the square's corner (2, 0.5) after traveling 2 - √0.75.
    let (a, b, vel) = (Vec2::ZERO, Vec2::new(3.0, 1.5), Vec2::new(2.0, 0.0));
    let (ball, square) = (Ball::new(1.0), square_poly(1.0));
    let want = (2.0 - 0.75f32.sqrt()) / 2.0;
    let r = ball.at(&a).toi(&square.at(&b), vel);
    assert!(near(r, want), "toi {r:?}, want {want}");
    let r = ball.at(&a).toi_and_exit(&square.at(&b), vel);
    assert!(
        r.is_some_and(|(entry, _)| (entry - want).abs() < 1e-3),
        "toi_and_exit {r:?}"
    );
}

#[test]
fn ball_poly_exit_both_ways() {
    // The ball overlaps the square now: it leaves at 2.5 moving right, and at 1.5 moving left.
    let (a, b, vel) = (Vec2::ZERO, Vec2::new(0.5, 0.0), Vec2::X);
    let (ball, square) = (Ball::new(1.0), square_poly(1.0));
    let r = ball.at(&a).toi_and_exit(&square.at(&b), vel);
    assert!(near_span(r, (0.0, 2.5)), "toi_and_exit {r:?}");
    let r = ball.at(&a).toi_and_exit(&square.at(&b), -vel);
    assert!(near_span(r, (0.0, 1.5)), "left {r:?}");
    let r = square.at(&b).toi_and_exit(&ball.at(&a), vel);
    assert!(near_span(r, (0.0, 1.5)), "reversed {r:?}");
}

/// Bevy's `Transform` went through `Transform2d`, keeping only its largest scale, z included.
/// It now acts on the plane z = 0 with its own x and y scale.
#[cfg(feature = "bevy")]
mod bevy_transform {
    use super::*;
    use bevy::prelude::{Quat, Transform, Vec3};

    #[test]
    fn uneven_scale_box() {
        // Box2d(1) under scale (1, 3, 1) covers x in [-1, 1] and y in [-3, 3].
        let t = Transform::from_scale(Vec3::new(1.0, 3.0, 1.0));
        let inside = Transform::from_xyz(0.0, 2.5, 0.0);
        let outside = Transform::from_xyz(2.5, 0.0, 0.0);
        assert!(Point.at(&inside).collides(&Box2d::square(1.0).at(&t)));
        assert!(!Point.at(&outside).collides(&Box2d::square(1.0).at(&t)));
    }

    #[test]
    fn z_scale_does_not_leak_into_2d() {
        let t = Transform::from_scale(Vec3::new(1.0, 1.0, 5.0));
        let outside = Transform::from_xyz(2.5, 0.0, 0.0);
        assert!(!Point.at(&outside).collides(&Box2d::square(1.0).at(&t)));
    }

    #[test]
    fn mirrored_triangle() {
        let triangle = Poly2d::new([
            Vec2::new(0.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(0.0, 1.0),
        ]);
        let t = Transform::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        let inside = Transform::from_xyz(-1.5, 0.2, 0.0);
        assert!(Point.at(&inside).collides(&triangle.at(&t)));
    }

    #[test]
    fn uneven_scale_ball() {
        // Ball(1) under scale (1, 4, 1): an ellipse. Its support along (1, 1) is the point
        // maximizing x + y.
        let t = Transform::from_scale(Vec3::new(1.0, 4.0, 1.0));
        let ball = Ball::new(1.0);
        let s = ball.at(&t).support(Vec2::ONE);
        let want = Vec2::new(1.0, 16.0) / 17f32.sqrt();
        assert!((s - want).length() < 1e-4, "{s:?}, want {want:?}");
        // 0.36 + 0.36 < 1 is inside; 0.64 + 0.4225 > 1 is outside.
        assert!(Point.at(&Vec2::new(0.6, 2.4)).collides(&ball.at(&t)));
        assert!(!Point.at(&Vec2::new(0.8, 2.6)).collides(&ball.at(&t)));
    }

    #[test]
    fn z_translation_does_not_move_2d_shapes() {
        let a = Transform::from_xyz(0.0, 0.0, 10.0);
        let b = Transform::from_xyz(1.5, 0.0, -3.0);
        let square = Box2d::square(1.0);
        assert!(square.at(&a).collides(&square.at(&b)));
        let pen = square.at(&a).penetrates(&square.at(&b)).unwrap();
        assert!((pen - Vec2::new(-0.5, 0.0)).length() < 1e-4, "{pen:?}");
    }

    /// A rotation off the z axis shows the shape as a 2D camera does, seen down the z axis.
    #[test]
    fn rotation_off_the_z_axis_projects() {
        // 60° about y halves the square's width.
        let t = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_3));
        let square = Box2d::square(1.0);
        assert!(Point.at(&Vec2::new(0.4, 0.9)).collides(&square.at(&t)));
        assert!(!Point.at(&Vec2::new(0.6, 0.0)).collides(&square.at(&t)));
        // A half turn about y mirrors x.
        let triangle = Poly2d::new([
            Vec2::new(0.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(0.0, 1.0),
        ]);
        let t = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI));
        assert!(Point.at(&Vec2::new(-1.5, 0.2)).collides(&triangle.at(&t)));
        assert!(!Point.at(&Vec2::new(1.5, 0.2)).collides(&triangle.at(&t)));
    }

    /// `Transform2d` has one scale, so the conversion keeps it exactly only when x and y agree.
    #[test]
    fn into_transform2d() {
        let scale = |x, y, z| Transform2d::from(Transform::from_scale(Vec3::new(x, y, z))).scale;
        assert_eq!(scale(2.0, 2.0, 7.0), 2.0);
        // A half turn.
        assert_eq!(scale(-1.0, -1.0, 1.0), -1.0);
        // Uneven: the larger magnitude, which covers a ball.
        assert_eq!(scale(1.0, -3.0, 9.0), 3.0);
    }

    /// Into bevy's `Transform`, as 3D's converts into it, a `Transform2d` places a shape where
    /// it does, and comes back as it was. A negative scale is a half turn, and stays one.
    #[test]
    fn from_transform2d() {
        let near_half_turn = std::f32::consts::PI - 2.0 * f32::EPSILON;
        for angle in [0.0, 0.5, 2.0, near_half_turn, std::f32::consts::PI, -1.0] {
            for scale in [1.0, 2.5, -1.0] {
                let at = Vec2::new(3.0, -1.0);
                let ours = Transform2d::from_translation(at)
                    .with_angle(angle)
                    .with_scale(scale);
                let bevy = Transform::from(ours);
                assert_eq!(bevy.translation, at.extend(0.0));
                assert_eq!(bevy.scale, Vec3::new(scale, scale, 1.0));
                for p in [Vec2::new(1.0, 0.0), Vec2::new(-0.5, 2.0)] {
                    let off = (bevy.apply(p) - ours.apply(p)).length();
                    assert!(off < 1e-5, "{angle}, {scale}: off by {off}");
                }
                let back = Transform2d::from(bevy);
                assert_eq!((back.translation, back.scale), (at, scale));
                let (cos, sin) = back.rotation.to_cos_sin();
                let (want_cos, want_sin) = ours.rotation.to_cos_sin();
                let off = Vec2::new(cos - want_cos, sin - want_sin).length();
                assert!(off < 1e-6, "{angle}, {scale}: turned back by {off}");
            }
        }
    }
}

/// `Poly2d::regular` went clockwise, and the Point–Poly2d casts at rest checked for a
/// counter-clockwise polygon, so a point at the center of a hexagon wasn't in it. No `Poly2d`
/// query depends on the winding now, and `regular` goes counter-clockwise.
#[test]
fn point_at_regular_polygon_center() {
    let hexagon = Poly2d::regular(6, 1.0);
    let z = Vec2::ZERO;
    assert!(Point.at(&z).collides(&hexagon.at(&z)));
    assert_eq!(Point.at(&z).toi(&hexagon.at(&z), Vec2::ZERO), Some(0.0));
    assert_eq!(Point.at(&z).toi(&hexagon.at(&z), Vec2::X), Some(0.0));
}

#[test]
fn regular_polygons_are_counter_clockwise() {
    let p = Poly2d::regular(6, 1.0).points;
    let twice_area: f32 = (0..p.len())
        .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]))
        .sum();
    assert!(twice_area > 0.0, "{p:?}");
}

#[test]
fn clockwise_polygons_cast() {
    // The square [-1, 1]², clockwise, at (3, 0).
    let corners = [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)];
    let cw = Poly2d::new(corners.map(|(x, y)| Vec2::new(x, y)));
    let (z, c) = (Vec2::ZERO, Vec2::new(3.0, 0.0));
    assert_eq!(Point.at(&c).toi(&cw.at(&c), Vec2::ZERO), Some(0.0));
    assert!(near(Point.at(&z).toi(&cw.at(&c), Vec2::X), 2.0));
    let r = Box2d::square(1.0).at(&z).toi(&cw.at(&c), Vec2::X);
    assert!(near(r, 1.0), "box {r:?}");
    let r = cw.at(&z).toi(&square_poly(1.0).at(&c), Vec2::X);
    assert!(near(r, 1.0), "poly {r:?}");
    let t = Transform2d::from_translation(c);
    let r = Point.at(&t).toi_and_exit(&cw.at(&t), Vec2::ZERO);
    assert_eq!(r, Some((0.0, f32::INFINITY)), "Transform2d");
}

/// The Poly2d casts had absolute tolerances: a point 4e-4 outside a square of half size 1e-3
/// was in it, a velocity below 1e-5 was at rest, and one within about a degree of an edge of
/// a polygon of size 1e-4 ran along it. They have no tolerances now.
#[test]
fn small_polygon_excludes_nearby_point() {
    // A square of half size 1e-3, and a point 4e-4 outside its right edge.
    let square = square_poly(1e-3);
    let z = Vec2::ZERO;
    let p = Vec2::new(1.4e-3, 0.0);
    assert_eq!(Point.at(&p).toi(&square.at(&z), Vec2::ZERO), None);
}

#[test]
fn small_polygon_casts() {
    let (z, square) = (Vec2::ZERO, square_poly(1e-4));
    // 3e-4 to go at 5e-6.
    let r = Point
        .at(&z)
        .toi(&square.at(&Vec2::new(4e-4, 0.0)), Vec2::new(5e-6, 0.0));
    assert!(near(r, 60.0), "point {r:?}");
    // 5e-6 apart along y and closing at 4e-7, so they meet when x allows: from 80 to 120.
    let b = Vec2::new(1e-3, 2.05e-4);
    let r = square
        .at(&z)
        .toi_and_exit(&square.at(&b), Vec2::new(1e-5, 4e-7));
    assert!(near_span(r, (80.0, 120.0)), "poly {r:?}");
}

/// How far `p` is outside the hull of `points`, in `f64`, by brute force: as far as from the
/// nearest of the segments between two of them, or not at all, if no line through two of them
/// that has the rest on one side has `p` on the other.
fn outside(p: DVec2, points: &[DVec2]) -> f64 {
    let mut nearest = f64::INFINITY;
    // Fewer than three are a segment, with no inside.
    let mut cut_off = points.len() < 3;
    for (i, &a) in points.iter().enumerate() {
        for &b in &points[i + 1..] {
            let along = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            nearest = nearest.min((a + (b - a) * along - p).length());
            let side = |q: DVec2| (b - a).perp_dot(q - a);
            let (lo, hi) = points.iter().fold((0.0_f64, 0.0_f64), |(lo, hi), &q| {
                (lo.min(side(q)), hi.max(side(q)))
            });
            cut_off |= (lo > -1e-9 && side(p) < 0.0) || (hi < 1e-9 && side(p) > 0.0);
        }
    }
    if cut_off { nearest } else { 0.0 }
}

fn wide(v: Vec2) -> DVec2 {
    DVec2::new(v.x.into(), v.y.into())
}

/// `points`, in a shape's frame, where `t` puts them, in `f64`.
fn placed(points: &[Vec2], t: &Transform2d) -> Vec<DVec2> {
    let (cos, sin) = t.rotation.to_cos_sin();
    let (cos, sin) = (f64::from(cos), f64::from(sin));
    let place = |p: &Vec2| {
        let p = wide(*p) * f64::from(t.scale);
        wide(t.translation) + DVec2::new(cos * p.x - sin * p.y, sin * p.x + cos * p.y)
    };
    points.iter().map(place).collect()
}

/// A box's corners, in its frame.
fn corners(half: Vec2) -> [Vec2; 4] {
    [
        half,
        half * Vec2::new(-1.0, 1.0),
        -half,
        half * Vec2::new(1.0, -1.0),
    ]
}

/// The furthest that a cast's point is outside either shape, in `f64`, once `a` has moved at
/// `vel` for the hit's time, over 200 starts each with `a` nudged by up to 0.01 and by up to 1
/// along each axis, drawn by a xorshift: `cast` takes the nudge and gives `a`'s corners where
/// it starts and the hit, if it hits, and `b` is `b`'s corners.
fn furthest_outside(
    vel: Vec2,
    b: &[DVec2],
    cast: impl Fn(Vec2) -> (Vec<DVec2>, Option<CastHit>),
) -> f64 {
    let mut draw = drawn();
    let mut furthest = 0.0_f64;
    for nudge in [0.01, 1.0] {
        for _ in 0..200 {
            let (a, hit) = cast(Vec2::new(draw(), draw()) * nudge);
            let Some(hit) = hit else { continue };
            let moved = wide(vel) * f64::from(hit.time);
            let a: Vec<DVec2> = a.iter().map(|&q| q + moved).collect();
            let p = wide(hit.point);
            furthest = furthest.max(outside(p, &a)).max(outside(p, b));
        }
    }
    furthest
}

/// A cast's time is good to a rounding of how far the shape came, so the polygons' test picked
/// the slab it enters last among those it enters within that, and found the sides that face
/// each other with the shapes a rounding of the path from where they touch. From 1000 away, a
/// polygon whose corner lands on another's side took the normal of its own side beside the
/// corner, 1.1e-3 rad from the other's, and the two then missed each other: the point was the
/// other's corner, 0.04 from where they touch, and 0.03 outside the moving polygon on 18% of
/// 2000 nudges of it by 0.01 (the fifteenth review, by the randomized suite's `far` test with
/// the contact held). The contact is taken again from where the polygon is the shapes' size
/// short of that: of 2000 nudges each by 0.01 and by 1, the furthest point is 2.2e-4 outside
/// either shape, so the test allows 2e-3.
#[test]
fn polygons_touch_on_both_from_far_away() {
    let points_a = [
        Vec2::new(1.335_985_2, 0.868_279_7),
        Vec2::new(-1.345_182_2, -1.158_307_3),
        Vec2::new(-0.586_995_9, -1.986_068),
        Vec2::new(1.676_389_2, -1.071_920_2),
    ];
    let points_b = [
        Vec2::new(-1.004_086_4, -0.095_273_11),
        Vec2::new(-0.518_175_24, -0.626_955),
        Vec2::new(-0.179_284_86, -0.779_391_8),
        Vec2::new(-0.058_673_44, 0.231_778_71),
    ];
    let (a, b) = (
        Poly2d::new(points_a.to_vec()),
        Poly2d::new(points_b.to_vec()),
    );
    let start = Vec2::new(-510.391_24, -860.466_8);
    let tb = Vec2::new(-0.369_560_72, -0.404_159_07);
    let vel = Vec2::new(3.922_586, 6.627_981_7);
    let still = |p: Vec2| at(p.x, p.y, 1.0, 0.0, 1.0);
    let furthest = furthest_outside(vel, &placed(&points_b, &still(tb)), |nudge| {
        let ta = start + nudge;
        (
            placed(&points_a, &still(ta)),
            a.at(&ta).cast(&b.at(&tb), vel),
        )
    });
    assert!(furthest < 2e-3, "{furthest}");
}

/// The same, for two boxes turned different ways from 1e5 away: the point was 1.4 outside the
/// box at rest, and past 0.1 on every one of 2000 nudges of the other by 0.01 and by 1. Now
/// the furthest of them is 8.1e-3, where a rounding of the path is 1.2e-2, so the test allows
/// 0.05.
#[test]
fn turned_boxes_touch_on_both_from_far_away() {
    let half_a = Vec2::new(1.990_397_8, 0.181_418_66);
    let half_b = Vec2::new(0.450_379_4, 1.003_915);
    let (a, b) = (Box2d::new(half_a), Box2d::new(half_b));
    let start = Vec2::new(99_024.445, -13_924.069);
    let tb = at(
        -1.418_209_1,
        -0.069_092_27,
        -0.806_513,
        0.591_216_3,
        1.839_608_2,
    );
    let vel = Vec2::new(-7.353_210_4, 1.033_932_9);
    let furthest = furthest_outside(vel, &placed(&corners(half_b), &tb), |nudge| {
        let p = start + nudge;
        let ta = at(p.x, p.y, 0.590_610_8, 0.806_956_6, 2.020_184);
        (
            placed(&corners(half_a), &ta),
            a.at(&ta).cast(&b.at(&tb), vel),
        )
    });
    assert!(furthest < 0.05, "{furthest}");
}

/// The same, for a polygon from 6,300 away, 2,000 times their size, whose sides are 2e-5 rad off a
/// right angle with the other's. Where the far test has the two touch, their sides that face each
/// other miss, and the two are in each other by more than they were moved apart by for their nearest
/// points, as a rounding of that path is: the point was the middle of the other's side, 2.2 off the
/// moving one.
#[test]
fn polygons_that_miss_by_a_rounding_touch_on_both_from_far_away() {
    let half_a = Vec2::new(0.027_932_376, 0.020_517_126);
    let half_b = Vec2::new(1.122_595_5, 1.628_224_5);
    let (a, b) = (
        Poly2d::from(Box2d::new(half_a)),
        Poly2d::from(Box2d::new(half_b)),
    );
    let start = Vec2::new(5_873.516, 2_231.846_4);
    let turn = -0.690_877_14;
    let ta = Transform2d::from_translation(start).with_angle(turn + 1.570_773_7);
    let tb = Transform2d::from_translation(Vec2::ZERO).with_angle(turn);
    let vel = Vec2::new(-0.795_902_25, -0.302_168_04);
    let hit = a.at(&ta).cast(&b.at(&tb), vel).unwrap();
    let moved = wide(vel) * f64::from(hit.time);
    let a: Vec<DVec2> = (placed(&corners(half_a), &ta).iter())
        .map(|&p| p + moved)
        .collect();
    let b = placed(&corners(half_b), &tb);
    let p = wide(hit.point);
    // A rounding of its path is 7.5e-4.
    let off = outside(p, &a).max(outside(p, &b));
    assert!(off < 2e-3, "{off}");
}

/// Boxes that graze a corner of each other from 6 to 60 times their size away, within a few
/// roundings of their paths, each by sides at least 0.3 rad from the path. The far cast has them
/// touch, and the one from nearby, which takes the contact again, has an eighth of them miss: the
/// far one's contact stays then, and is a few roundings of the path off at most.
#[test]
fn turned_boxes_that_graze_from_far_away_touch_on_both() {
    let mut draw = drawn();
    let (mut hits, mut furthest) = (0, 0.0_f64);
    for _ in 0..20_000 {
        let mut half = || Vec2::new(1.05 + draw(), 1.05 + draw());
        let (half_a, half_b) = (half(), half());
        let angle = draw() * std::f32::consts::PI;
        let mut off_path = || {
            // An eighth of a turn off the path, give or take 0.48 rad, so that no side is within
            // 0.3 rad of it.
            let turn = angle + std::f32::consts::FRAC_PI_4 + 0.48 * draw();
            Transform2d::from_translation(Vec2::ZERO).with_angle(turn)
        };
        let (mut ta, tb) = (off_path(), off_path());
        let (along, across) = (Vec2::from_angle(angle), Vec2::from_angle(angle).perp());
        let size = half_a.length() + half_b.length();
        let far = size * 33.0 * (1.02 + 0.8 * draw());
        // Beside the path, `b`'s furthest corner and `a`'s on the other side of it pass each other.
        let reach = |half: Vec2, t: &Transform2d, dir: Vec2| {
            (placed(&corners(half), t).iter())
                .map(|p| p.dot(wide(dir)))
                .fold(f64::NEG_INFINITY, f64::max)
        };
        let beside = reach(half_b, &tb, across) + reach(half_a, &ta, -across);
        let rounding = far * f32::EPSILON;
        ta.translation = across * (beside as f32 + 2.0 * rounding * draw()) - along * far;
        let (a, b) = (Box2d::new(half_a), Box2d::new(half_b));
        let Some(hit) = a.at(&ta).cast(&b.at(&tb), along) else {
            continue;
        };
        hits += 1;
        let moved = wide(along) * f64::from(hit.time);
        let a: Vec<DVec2> = (placed(&corners(half_a), &ta).iter())
            .map(|&p| p + moved)
            .collect();
        let (b, p) = (placed(&corners(half_b), &tb), wide(hit.point));
        furthest = furthest.max(outside(p, &a).max(outside(p, &b)) / f64::from(rounding));
    }
    assert!(hits > 5_000, "{hits}");
    assert!(furthest < 8.0, "{furthest} roundings");
}

/// The same, for two segments from 1e5 away, which touch where they cross: the point was 0.23
/// off the moving one, and past 0.1 on 47% of 2000 nudges of it by 0.01 (the randomized
/// suite's `far` test at 1000 times the cases, with the contact held). Now the furthest of
/// them, and of 2000 by 1, is 1.1e-2, so the test allows 0.05.
#[test]
fn segments_touch_on_both_from_far_away() {
    let ends_a = [
        Vec2::new(-1.410_606_7, 0.433_994_77),
        Vec2::new(0.421_777_76, 0.433_994_77),
    ];
    let ends_b = [
        Vec2::new(0.319_459_6, 0.190_143_6),
        Vec2::new(-0.534_774_07, -0.284_514_3),
    ];
    let a = Segment::new(ends_a[0], ends_a[1]);
    let b = Segment::new(ends_b[0], ends_b[1]);
    let start = Vec2::new(90_493.51, -42_556.598);
    let tb = Vec2::new(-1.135_677_7, -2.744_497);
    let vel = Vec2::new(-6.610_928_5, 3.108_675_7);
    let still = |p: Vec2| at(p.x, p.y, 1.0, 0.0, 1.0);
    let furthest = furthest_outside(vel, &placed(&ends_b, &still(tb)), |nudge| {
        let ta = start + nudge;
        (placed(&ends_a, &still(ta)), a.at(&ta).cast(&b.at(&tb), vel))
    });
    assert!(furthest < 0.05, "{furthest}");
}

/// A box whose side lies 5.8e-6 rad from the side of another that it lands on, past its end: `a`
/// enters the slabs across both sides within a rounding of each other. Where `b`'s came out the
/// last, `a` faced it by its corner, 0.37 past the end of `b`'s side, and the point was the middle
/// of the two: of 2000 nudges of `a` by 0.01, up to 0.19 outside `b`, and past 1e-3 on 188, and by
/// 1, up to 0.20. It is the end of `b`'s side now, and the furthest of 2000 each is 2.9e-6, so the
/// test allows 1e-4.
#[test]
fn a_box_touches_a_side_its_own_lies_along_on_both() {
    let half_a = Vec2::new(1.008_015_2, 0.656_871_2);
    let half_b = Vec2::new(1.660_279, 1.373_875_6);
    let (a, b) = (Box2d::new(half_a), Box2d::new(half_b));
    let start = Vec2::new(-4.838_716, 12.498_462);
    let tb = at(0.885_836_54, 1.719_927_5, 0.970_427, 0.241_394_85, 1.0);
    let vel = Vec2::new(2.160_112_6, -4.605_339_5);
    let furthest = furthest_outside(vel, &placed(&corners(half_b), &tb), |nudge| {
        let p = start + nudge;
        let ta = at(p.x, p.y, 0.970_425_55, 0.241_400_51, 1.0);
        (
            placed(&corners(half_a), &ta),
            a.at(&ta).cast(&b.at(&tb), vel),
        )
    });
    assert!(furthest < 1e-4, "{furthest}");
}

/// The same, at rest, for a box in the side of a capsule, whose core is a box of no width: the
/// point was up to 0.061 outside the box once it was out, and past 1e-3 on 167 of 2000 nudges of it
/// by 0.01, and the furthest is 1.7e-6 now.
#[test]
fn a_box_in_a_capsules_side_it_lies_along_touches_it_on_both() {
    let half = Vec2::new(0.204_817_18, 1.516_243_6);
    let ends = [Vec2::X * -0.639_227_15, Vec2::X * 0.639_227_15];
    let radius = 0.914_121_45;
    let (a, b) = (Box2d::new(half), Capsule::new(ends[0], ends[1], radius));
    let tb = at(1.289_682_5, -0.527_65, -0.299_181_64, -0.954_196_16, 1.0);
    let core = placed(&ends, &tb);
    let mut draw = drawn();
    let mut furthest = 0.0_f64;
    for _ in 0..400 {
        let p = Vec2::new(-0.874_717_1, 0.489_507_7) + Vec2::new(draw(), draw()) * 0.01;
        let ta = at(p.x, p.y, -0.299_187_1, -0.954_194_5, 1.0);
        let (a, b) = (a.at(&ta), b.at(&tb));
        let (hit, out) = (a.cast(&b, Vec2::ZERO), a.penetrates(&b));
        let (hit, out) = (hit.expect("they overlap"), out.expect("they overlap"));
        let moved: Vec<DVec2> = placed(&corners(half), &ta)
            .iter()
            .map(|&q| q + wide(out))
            .collect();
        let p = wide(hit.point);
        furthest = furthest
            .max(outside(p, &moved))
            .max(outside(p, &core) - f64::from(radius));
    }
    assert!(furthest < 1e-4, "{furthest}");
}

/// How much further apart than touching `a` and `b` are along `normal`, out of `b`, by their half
/// sizes and radii: a box that doesn't turn, a ball, or an upright capsule, each at its place. As
/// they touch, it is 0 along the contact's normal, and less along any other.
fn gap(a: (Vec2, Vec2, f32), b: (Vec2, Vec2, f32), normal: Vec2) -> f32 {
    let ((p, half_a, r), (q, half_b, s)) = (a, b);
    (p - q).dot(normal) - (half_a + half_b).dot(normal.abs()) - (r + s)
}

/// The least [`gap`] along the normal of a cast from where another had `a` touch `b`, over 2000
/// starts of `a` drawn around `b`: the second goes into `b` by a tenth of its speed at least, and
/// along it by the rest, so it hits at once.
fn least_gap_from_touching<A: Shape, B: Shape>(
    (a, half_a, r): (A, Vec2, f32),
    (b, half_b, s): (B, Vec2, f32),
) -> f32 {
    let mut draw = drawn();
    let mut least = 0.0_f32;
    let mut touched = 0;
    for _ in 0..2000 {
        let q = Vec2::new(draw(), draw());
        let reach = half_a + half_b + r + s;
        let p = q + Vec2::new(draw(), draw()) * (reach + 2.0);
        let vel = q + Vec2::new(draw(), draw()) * reach - p;
        let (first, b) = (a.at(&p).cast(&b.at(&q), vel), b.at(&q));
        let Some(first) = first.filter(|hit| hit.time > 0.0) else {
            continue;
        };
        touched += 1;
        let p = p + vel * first.time;
        let vel = first.normal.perp() * draw() - first.normal * (0.55 + 0.45 * draw());
        let hit = a.at(&p).cast(&b, vel).expect("it goes into `b`");
        assert!(hit.time < 1e-4, "{hit:?}, {first:?}");
        least = least.min(gap((p, half_a, r), (q, half_b, s), hit.normal));
    }
    assert!(touched > 500, "{touched}");
    least
}

/// How far segments `a` and `b`, each by its ends, are apart, in `f64`: from an end of one to the
/// other, or 0 where they cross.
fn segments_apart([a, b]: [DVec2; 2], [c, d]: [DVec2; 2]) -> f64 {
    let from = |p: DVec2, [a, b]: [DVec2; 2]| {
        let e = b - a;
        let squared = e.length_squared().max(f64::MIN_POSITIVE);
        let along = ((p - a).dot(e) / squared).clamp(0.0, 1.0);
        (p - a - e * along).length()
    };
    let splits = |[a, b]: [DVec2; 2], [c, d]: [DVec2; 2]| {
        (b - a).perp_dot(c - a) * (b - a).perp_dot(d - a) < 0.0
    };
    if splits([a, b], [c, d]) && splits([c, d], [a, b]) {
        return 0.0;
    }
    let ends = [
        from(a, [c, d]),
        from(b, [c, d]),
        from(c, [a, b]),
        from(d, [a, b]),
    ];
    ends.into_iter().fold(f64::INFINITY, f64::min)
}

/// A segment from `half` one way along `axis` to `half` the other, rounded by `radius`: a ball or a
/// point where it has no length.
fn rounded_segment(axis: Vec2, half: f32, radius: f32) -> Shape2d {
    let end = axis * half;
    match (half > 0.0, radius > 0.0) {
        (false, false) => Shape2d::Point(Point),
        (false, true) => Shape2d::Ball(Ball::new(radius)),
        (true, false) => Shape2d::Segment(Segment::new(-end, end)),
        (true, true) => Shape2d::Capsule(Capsule::new(-end, end, radius)),
    }
}

/// Shapes that touch but for a rounding, an end of one on a side or an end of the other, and then move
/// along each other, square on to the normal there, as a game's do that takes what leads into a wall off
/// its velocity and goes on from where a `cast` stopped. They near each other by a rounding alone, and
/// when they touch, one rounding over another, came out as any time: of a million of each pair here, 1 to
/// 3% of the hits were with the two apart, by up to 250, where the shapes are about 1, but for a capsule
/// against a segment or a capsule, and two segments, 12% of whose hits had the other one's normal, which
/// cut up to 4.2 into them. Now none is over 4.1e-5 apart, and the line across a normal, which a graze has
/// to the root of a rounding, goes no more than 1.9e-3 into either, so the test allows 1e-4 and 1e-2.
/// Found by the randomized suite, as its `touching` tests go on from a cast.
#[test]
fn shapes_that_go_on_along_each_other_hit_only_where_they_touch() {
    let mut draw = drawn();
    // Half its length and its radius, about which each is drawn.
    let (point, ball) = ((0.0, 0.0), (0.0, 1.0));
    let (segment, capsule) = ((1.0, 0.0), (1.0, 1.0));
    for (one, other) in [
        (ball, point),
        (ball, ball),
        (ball, segment),
        (capsule, point),
        (capsule, ball),
        (capsule, segment),
        (capsule, capsule),
        (point, segment),
        (segment, segment),
    ] {
        let mut hits = 0;
        for i in 0..2000 {
            let mut way = || Vec2::new(draw(), draw()).normalize();
            let (n, at, u, v) = (way(), way() * 5.0, way(), way());
            let mut size = |(half, radius)| (half * (1.1 + draw()), radius * (1.1 + draw()));
            let ((half_a, r), (half_b, s)) = (size(one), size(other));
            let out = |way: Vec2| way * way.dot(n).signum();
            // `a`'s lower end touches a side of `b`, or its upper end, across `n`.
            let u = out(u);
            let (v, on_b) = if i % 2 == 0 {
                (n.perp(), half_b * draw())
            } else {
                (out(v), half_b)
            };
            let from = at + v * on_b + n * (r + s) + u * half_a;
            let off = n * 10.0_f32.powf(-6.0 + 3.0 * draw()) * draw().signum();
            let vel = (n.perp() * draw().signum() + off) * (1.1 + draw());
            let (a, b) = (rounded_segment(u, half_a, r), rounded_segment(v, half_b, s));
            let (a, b) = (a.at(&from), b.at(&at));
            let (toi, span, hit) = (a.toi(&b, vel), a.toi_and_exit(&b, vel), a.cast(&b, vel));

            let ends = |at: Vec2, end: Vec2| [wide(at) - wide(end), wide(at) + wide(end)];
            let moved = |t: f32| ends(from, u * half_a).map(|end| end + wide(vel) * f64::from(t));
            let of_b = ends(at, v * half_b);
            let (entry, exit) = span.unzip();
            for t in [toi, entry, exit, hit.map(|hit| hit.time)]
                .into_iter()
                .flatten()
            {
                let apart = segments_apart(moved(t), of_b) - f64::from(r) - f64::from(s);
                assert!(
                    apart < 1e-4,
                    "{apart} apart at {t}: {a:?} at {vel}, {b:?}: {hit:?}, {span:?}"
                );
            }
            let Some(hit) = hit else { continue };
            hits += 1;
            let (p, n) = (wide(hit.point), wide(hit.normal));
            let a_cut = moved(hit.time).map(|end| (p - end).dot(n) + f64::from(r));
            let b_cut = of_b.map(|end| (end - p).dot(n) + f64::from(s));
            let cut = a_cut.into_iter().chain(b_cut).fold(0.0, f64::max);
            assert!(cut < 1e-2, "cut by {cut}: {a:?} at {vel}, {b:?}: {hit:?}");
        }
        assert!(hits > 400, "{hits} hits of {one:?} and {other:?}");
    }
}

/// Rays at the corner where one wall ends and the next starts, as a level's do, go through one of them.
/// How far along each a ray met it was over that wall's own cross product, and 3.4% of these went
/// between the two. Now each finds which side of the path the corner is on, by the same numbers.
#[test]
fn no_ray_goes_between_two_walls_that_share_a_corner() {
    let mut draw = drawn();
    for _ in 0..10_000 {
        let mut way = || Vec2::new(draw(), draw());
        let (corner, from, at) = (way() * 3.0, way() * 10.0, way() * 5.0);
        let vel = (corner - (from - at)) * (1.1 + draw());
        // A wall to either side of the path.
        let mut aside = |sign: f32| {
            let turn = Vec2::from_angle(sign * (1.5 + 1.3 * draw()));
            corner + turn.rotate(vel.normalize()) * (1.1 + draw())
        };
        let walls = [
            Segment::new(aside(1.0), corner),
            Segment::new(corner, aside(-1.0)),
        ];
        let hits = walls.map(|wall| Point.at(&from).toi(&wall.at(&at), vel));
        assert_ne!(hits, [None; 2], "{walls:?} at {at}, from {from} at {vel}");
    }
}

/// A ball or an upright capsule that a cast leaves touching a box is outside the box rounded by its
/// radius, but by a rounding, and can be in the box widened by it. Cast again from there, as a game
/// that moves by its own casts does, it entered the widened box at 0 along both axes, and took x's
/// side for the tie: a wall's normal on a flat floor, on 1 in 18 of a ball's casts.
#[test]
fn a_ball_on_a_floor_casts_onto_it_from_where_a_cast_left_it() {
    let half = Vec2::new(1.872_113_8, 0.729_570_6);
    let (ball, floor) = (Ball::new(0.593_396_37), Box2d::new(half));
    let at = Vec2::new(-0.798_077, -0.712_891_8);
    let floor_at = Vec2::new(-0.009_120_226, -2.035_858_9);
    let (a, b) = (ball.at(&at), floor.at(&floor_at));
    for vel in [Vec2::new(1.0, -1.0), Vec2::new(-1.0, -0.1), Vec2::NEG_Y] {
        let hit = a.cast(&b, vel).unwrap();
        assert_eq!((hit.time, hit.normal), (0.0, Vec2::Y), "{hit:?}");
        let below = Vec2::new(at.x, floor_at.y + half.y);
        assert!((hit.point - below).length() < 1e-6, "{hit:?}");
        let hit = b.cast(&a, -vel).unwrap();
        assert_eq!((hit.time, hit.normal), (0.0, Vec2::NEG_Y), "{hit:?}");
    }

    let block = (Box2d::new(half), half, 0.0);
    let ball = (Ball::new(0.6), Vec2::ZERO, 0.6);
    let end = Vec2::Y * 0.5;
    let capsule = (Capsule::new(-end, end, 0.3), end, 0.3);
    let end = Vec2::X * 1.3;
    let segment = (Segment::new(-end, end), end, 0.0);
    for (pair, least) in [
        ("ball-box", least_gap_from_touching(ball, block)),
        ("box-ball", least_gap_from_touching(block, ball)),
        ("ball-segment", least_gap_from_touching(ball, segment)),
        ("ball-capsule", least_gap_from_touching(ball, capsule)),
        ("capsule-box", least_gap_from_touching(capsule, block)),
        ("box-capsule", least_gap_from_touching(block, capsule)),
        ("capsule-segment", least_gap_from_touching(capsule, segment)),
        ("capsule-capsule", least_gap_from_touching(capsule, capsule)),
    ] {
        assert!(least > -1e-4, "{pair}: {least}");
    }
}

/// The same, as a game has it: a ball and a capsule run along a flat floor by their own casts, three
/// a step at most, under gravity. Stopped by a wall that isn't there, they lost steps.
#[test]
fn a_walk_along_a_floor_by_casts_loses_no_step() {
    fn walk(shape: impl Shape, bottom: f32, draw: &mut impl FnMut() -> f32) -> f32 {
        let dt = 1.0 / 60.0;
        let half = Vec2::new(20.0, 0.75 + 0.25 * draw());
        let (floor, at) = (Box2d::new(half), Vec2::new(draw(), draw()));
        let speed = 4.0 + 3.0 * draw();
        let mut p = at + Vec2::new(draw(), half.y + bottom + 0.01);
        let (mut worst, mut fall) = (1.0_f32, 0.0);
        for _ in 0..60 {
            let (from, mut left) = (p, dt);
            let mut vel = Vec2::new(speed, fall - 10.0 * dt);
            for _ in 0..3 {
                let hit = shape.at(&p).cast(&floor.at(&at), vel);
                // What it touches but doesn't go into doesn't stop it.
                let stops = |hit: &CastHit| hit.time < left && vel.dot(hit.normal) < 0.0;
                let Some(hit) = hit.filter(stops) else {
                    p += vel * left;
                    break;
                };
                p += vel * hit.time;
                left -= hit.time;
                vel -= hit.normal * vel.dot(hit.normal);
            }
            fall = vel.y;
            worst = worst.min((p.x - from.x) / (speed * dt));
        }
        worst
    }
    let mut draw = drawn();
    let (mut ball, mut capsule) = (1.0_f32, 1.0_f32);
    let end = Vec2::Y * 0.6;
    for _ in 0..200 {
        let r = 0.5 + 0.3 * draw();
        ball = ball.min(walk(Ball::new(r), r, &mut draw));
        let upright = Capsule::new(-end, end, r);
        capsule = capsule.min(walk(upright, end.y + r, &mut draw));
    }
    assert!(ball > 0.99 && capsule > 0.99, "{ball}, {capsule}");
}

/// `move_and_slide` takes the same casts for a shape grown by its skin. On a block of ground 1000
/// times its size, rounding outdoes the step back that keeps it clear of the skin, and by a wall's
/// normal it slid on down through the ground: of 1000 runs of ten moves each, 18 of the ball's, 83
/// of the box's and 12 of the capsule's ended inside.
#[test]
fn moves_on_a_block_1000_times_their_size_stay_out_of_it() {
    fn deepest((shape, half, radius): (impl Shape, Vec2, f32)) -> f32 {
        let mut draw = drawn();
        let mut deepest = 0.0_f32;
        for _ in 0..1000 {
            let size = Vec2::new(1.1 + draw(), 1.1 + draw()) * 1000.0;
            let (ground, at) = (Box2d::new(size), Vec2::new(draw(), draw()) * 1000.0);
            let above = size.y + half.y + radius + 0.5 + 0.5 * draw();
            // Further from the ends of the ground, at least 50, than it goes, 15 at most.
            let mut p = at + Vec2::new(0.5 * draw() * size.x, above);
            for _ in 0..10 {
                let vel = Vec2::new(draw(), draw() - 1.0) * 5.0;
                p += shape
                    .at(&p)
                    .move_and_slide([ground.at(&at)], vel, 0.3)
                    .moved;
            }
            deepest = deepest.min(gap((p, half, radius), (at, size, 0.0), Vec2::Y));
        }
        deepest
    }
    let (half, end) = (Vec2::new(0.4, 0.9), Vec2::Y * 0.6);
    let ball = deepest((Ball::new(0.47), Vec2::ZERO, 0.47));
    let square = deepest((Box2d::new(half), half, 0.0));
    let capsule = deepest((Capsule::new(-end, end, 0.3), end, 0.3));
    // Two positions next to each other are up to 2.4e-4 apart there.
    let least = ball.min(square).min(capsule);
    assert!(least > -5e-3, "{ball}, {square}, {capsule}");
}

/// How far a cast's contact is, at most, from the one that the same cast has from nearby: the
/// angle between their normals, and how far apart their points are. Over 200 starts each with
/// `a` nudged from `start` by up to 0.01 and by up to 1 along each axis, drawn by a xorshift:
/// `cast` casts `a` from where it is put, at `vel`, and from nearby is `ahead` later on the same
/// path, worked out in `f64`.
fn furthest_from_nearby(
    start: Vec2,
    vel: Vec2,
    ahead: f64,
    cast: impl Fn(Vec2) -> Option<CastHit>,
) -> (f32, f32) {
    let mut draw = drawn();
    let (mut turned, mut off) = (0.0_f32, 0.0_f32);
    for nudge in [0.01, 1.0] {
        for _ in 0..200 {
            let far = start + Vec2::new(draw(), draw()) * nudge;
            let near = wide(far) + wide(vel) * ahead;
            let near = Vec2::new(near.x as f32, near.y as f32);
            if let (Some(far), Some(near)) = (cast(far), cast(near)) {
                turned = turned.max(far.normal.angle_to(near.normal).abs());
                off = off.max(far.point.distance(near.point));
            }
        }
    }
    (turned, off)
}

/// Through the support functions, a cast measured each point of the shapes' set from where the
/// moving one started, so each was good only to a rounding of how far that is, which turned the
/// set's sides by as much over their length, and moved the point along one by that times the
/// radius. From 1e4 away, a ball that lands on a polygon had its normal up to 5.6e-3 rad off, over
/// 2000 nudges each by 0.01 and by 1, and its point 2.2e-2. The contact is taken again from the
/// set's length short of that: the furthest is 4.9e-4 rad, within `angle_to`'s own rounding, and
/// 1.3e-4. Found, as the one below, by the randomized suite's `far` test, once it held the contact
/// of rounded shapes.
#[test]
fn a_ball_touches_a_polygon_from_far_away_as_from_nearby() {
    let b = Poly2d::new(vec![
        Vec2::new(-0.623_210_85, 1.648_084_6),
        Vec2::new(-0.650_964_3, 1.428_657_5),
        Vec2::new(0.073_924_646, -0.889_062_2),
        Vec2::new(0.144_954_09, 0.628_234_2),
    ]);
    let tb = at(
        2.851_881,
        -2.477_787_5,
        -0.141_361_64,
        0.989_958,
        0.611_854_9,
    );
    let start = Vec2::new(-1_062.86, -9_945.792);
    let vel = Vec2::new(0.395_785_33, 3.694_077);
    let (turned, off) = furthest_from_nearby(start, vel, 2689.0, |p| {
        let ta = at(p.x, p.y, 0.191_735_95, -0.981_446_5, 2.546_221);
        Ball::new(1.502_805_2).at(&ta).cast(&b.at(&tb), vel)
    });
    assert!(turned < 1.5e-3 && off < 1e-3, "{turned} rad, {off}");
}

/// The same, for a game's own ball that lands on a segment's side: the point was up to 2.9e-2 along
/// it from where they touch, and is 3.4e-4.
#[test]
fn a_round_touches_a_segment_from_far_away_as_from_nearby() {
    let b = Segment::new(
        Vec2::new(-0.710_294_5, -0.196_717_59),
        Vec2::new(0.178_069_23, -0.875_842_2),
    );
    let tb = Vec2::new(1.151_426_3, 1.123_457_9);
    let start = Vec2::new(2_488.92, 9_686.127);
    let vel = Vec2::new(-1.085_88, -4.227_165_7);
    let (turned, off) = furthest_from_nearby(start, vel, 2290.0, |p| {
        Round(0.949_555).at(&p).cast(&b.at(&tb), vel)
    });
    assert!(turned < 1.5e-3 && off < 2e-3, "{turned} rad, {off}");
}

/// The slab across `a`'s long side is the last that `a` enters, by a rounding, where `a`'s corner
/// meets `b`'s side, which runs at 2.2e-5 rad to it: over its 24,000, too far from it to face `a`
/// with it, so that `b`'s corner faced `a`'s side alone, 163 past its end. The middle of the two,
/// as it was, put the point 82 outside `a` (the randomized suite's `cast::transform2d_huge`, at
/// 1000 times the cases).
#[test]
fn huge_polygons_whose_facing_side_and_corner_miss_cast_onto_both() {
    let a = Poly2d::new(vec![
        Vec2::new(5934.767, 2239.6716),
        Vec2::new(-13159.943, 5706.6675),
        Vec2::new(15711.013, -4841.2393),
    ]);
    let at = Transform2d::from_translation(Vec2::new(-23024.39, -13676.305))
        .with_rotation(Rotation2d::from_cos_sin(-0.9979412, 0.06413531))
        .with_scale(2.1142242);
    let b = Poly2d::new(vec![
        Vec2::new(71.58447, 10283.43),
        Vec2::new(3207.4517, 11573.193),
        Vec2::new(6665.256, 11091.561),
        Vec2::new(12409.233, 1035.6145),
        Vec2::new(11894.432, -2315.816),
        Vec2::new(11129.582, -4177.51),
        Vec2::new(1699.5271, -7778.7876),
        Vec2::new(-3548.1191, 38.97644),
    ]);
    let b_at = Transform2d::from_translation(Vec2::new(23562.277, -9761.113))
        .with_rotation(Rotation2d::from_cos_sin(0.84450966, 0.5355403))
        .with_scale(2.5701013);
    let vel = Vec2::new(64707.39, 6235.999);
    let hit = a.at(&at).cast(&b.at(&b_at), vel).unwrap();
    assert!((hit.time - 0.5229792).abs() < 1e-6, "{hit:?}");
    // Within a rounding of each, at shapes some 60,000 across.
    let moved = at.with_translation(at.translation + vel * hit.time);
    let ball = Ball::new(0.5);
    let near = ball.at(&hit.point);
    assert!(near.collides(&a.at(&moved)), "off a: {hit:?}");
    assert!(near.collides(&b.at(&b_at)), "off b: {hit:?}");
}

/// At rest, the way out of a capsule's rounded end for a segment's end is 6e-4 rad off, as the depth
/// changes only by the square of that, 7.8e-7, so the capsule's core and the segment, moved back to
/// touch along it, miss each other by that times the radius, 2.5e-3. The point is the middle of
/// their nearest points, 1.3e-3 from each: `b`'s, as 3D takes, was 2.5e-3 outside the segment (the
/// randomized suite's `cast::vec2_and_transform2d_at_rest`, at 1000 times the cases).
#[test]
fn a_segment_in_a_capsule_casts_at_rest_onto_both() {
    let a = Segment::new(
        Vec2::new(-0.32254538, -2.4521658),
        Vec2::new(-0.32254538, 1.5326006),
    );
    let at = Vec2::new(-1.9759809, 2.7799873);
    let b = Capsule::new(
        Vec2::new(-0.07301688, -0.39236277),
        Vec2::new(-0.07301688, -0.78811294),
        1.8946034,
    );
    let b_at = Transform2d::from_translation(Vec2::new(-0.47407293, -1.4740638))
        .with_rotation(Rotation2d::from_cos_sin(0.7464223, 0.6654726))
        .with_scale(2.2628088);
    let hit = a.at(&at).cast(&b.at(&b_at), Vec2::ZERO).unwrap();
    let moved = at + hit.normal * a.at(&at).penetrates(&b.at(&b_at)).unwrap().length();
    let ball = Ball::new(2e-3);
    let near = ball.at(&hit.point);
    assert!(near.collides(&a.at(&moved)), "off a: {hit:?}");
    assert!(near.collides(&b.at(&b_at)), "off b: {hit:?}");
}

/// `Poly2d::area` was `unimplemented!()`.
#[test]
fn poly2d_area() {
    assert!((square_poly(1.0).area() - 4.0).abs() < 1e-6);
    let hexagon = 1.5 * 3f32.sqrt();
    assert!((Poly2d::regular(6, 1.0).area() - hexagon).abs() < 1e-5);
    let far: Vec<_> = square_poly(1.0)
        .points
        .iter()
        .rev()
        .map(|&p| p + Vec2::new(1e4, -1e4))
        .collect();
    assert!((Poly2d::new(far).area() - 4.0).abs() < 1e-6);
}

/// An empty `Poly2d`, as from `Default`, panicked in `support`. It is a point at its origin
/// now, like a polygon with one vertex there.
#[test]
fn empty_poly2d_is_a_point_at_its_origin() {
    let empty = Poly2d::default();
    let (z, c) = (Vec2::ZERO, Vec2::new(3.0, 0.0));
    assert_eq!(empty.area(), 0.0);
    assert!(!Point.at(&z).collides(&empty.at(&c)));
    assert!(
        Ball::new(1.0)
            .at(&Vec2::new(2.5, 0.0))
            .collides(&empty.at(&c))
    );
    assert!(near(Point.at(&z).toi(&empty.at(&c), Vec2::X), 3.0));
    let r = Box2d::square(1.0).at(&z).toi(&empty.at(&c), Vec2::X);
    assert!(near(r, 2.0), "box {r:?}");
    let r = empty.at(&c).toi(&square_poly(1.0).at(&z), Vec2::NEG_X);
    assert!(near(r, 2.0), "poly {r:?}");
    let (tz, tc) = (Transform2d::IDENTITY, Transform2d::from_translation(c));
    let r = Point.at(&tz).toi(&empty.at(&tc), Vec2::X);
    assert!(near(r, 3.0), "Transform2d {r:?}");
}

/// `Poly2d::new` took any points. Debug builds check that they go once around a convex
/// polygon now.
#[test]
#[cfg(debug_assertions)]
fn poly2d_new_checks_convexity_in_debug_builds() {
    let panics = |points: Vec<Vec2>| std::panic::catch_unwind(|| Poly2d::new(points)).is_err();
    let arrowhead = [(0.0, 2.0), (-1.0, 0.0), (0.0, 0.5), (1.0, 0.0)];
    assert!(panics(arrowhead.map(|(x, y)| Vec2::new(x, y)).to_vec()));
    let pentagon = Poly2d::regular(5, 1.0).points;
    assert!(
        panics([0, 2, 4, 1, 3].map(|i| pentagon[i]).to_vec()),
        "star"
    );
    // Either way round, nearly flat, on a line, or fewer than three points.
    let mut cw = square_poly(1.0).points.to_vec();
    cw.reverse();
    assert!(!panics(cw));
    assert!(!panics(Poly2d::regular(1000, 1e-3).points.to_vec()));
    assert!(!panics(vec![Vec2::ZERO, Vec2::X, 2.0 * Vec2::X]));
    assert!(!panics(vec![Vec2::ZERO, Vec2::X]));
    assert!(!panics(vec![]));
}

/// Point–Ball and Ball–Ball casts over all of time divided by a zero velocity and gave NaN.
/// At rest, overlapping shapes now overlap forever, as the `cast` module's docs say.
#[test]
fn casts_at_rest_are_not_nan() {
    let (p, inside, far) = (Vec2::ZERO, Vec2::new(0.5, 0.0), Vec2::new(5.0, 0.0));
    let ball = Ball::new(1.0);
    let forever = Some((0.0, f32::INFINITY));
    let r = Point.at(&p).toi_and_exit(&ball.at(&inside), Vec2::ZERO);
    assert_eq!(r, forever, "overlapping");
    assert_eq!(
        Point.at(&p).toi_and_exit(&ball.at(&inside), -Vec2::ZERO),
        forever
    );
    assert_eq!(
        ball.at(&p).toi_and_exit(&ball.at(&inside), Vec2::ZERO),
        forever
    );
    assert_eq!(Point.at(&p).toi_and_exit(&ball.at(&far), Vec2::ZERO), None);
    assert_eq!(ball.at(&p).toi_and_exit(&ball.at(&far), Vec2::ZERO), None);
    let (t1, t2) = (
        Transform2d::from_translation(p),
        Transform2d::from_translation(inside),
    );
    let r = ball.at(&t1).toi_and_exit(&ball.at(&t2), Vec2::ZERO);
    assert_eq!(r, forever, "Transform2d");
}

/// Point–Point casts were always `None`. Points touch where they coincide, as with `collides`.
#[test]
fn point_point_casts() {
    let (a, b) = (Vec2::new(1.0, 2.0), Vec2::new(4.0, 6.0));
    // Straight at b, which is 5 away along (0.6, 0.8).
    let vel = Vec2::new(0.6, 0.8);
    assert!(near(Point.at(&a).toi(&Point.at(&b), vel), 5.0));
    assert!(near_span(
        Point.at(&a).toi_and_exit(&Point.at(&b), vel),
        (5.0, 5.0)
    ));
    assert!(near(Point.at(&b).toi(&Point.at(&a), -vel), 5.0));
    assert_eq!(Point.at(&a).toi(&Point.at(&b), -vel), None, "b is behind");
    assert_eq!(Point.at(&a).toi(&Point.at(&b), Vec2::X), None, "missing");
    assert_eq!(Point.at(&a).toi(&Point.at(&b), Vec2::ZERO), None);
    assert_eq!(Point.at(&a).toi(&Point.at(&a), Vec2::ZERO), Some(0.0));
    let (ta, tb) = (
        Transform2d::from_translation(a),
        Transform2d::from_translation(b),
    );
    assert!(near(Point.at(&ta).toi(&Point.at(&tb), vel), 5.0));
}

/// `Transform2d` ball casts scaled radii twice, by the wrong collider's scale, or by a
/// negative scale, and `toi_and_exit` gave no exit when starting inside. They now cast the
/// world-space balls, of radius `r * |scale|`, with the exact `Vec2` casts.
#[test]
fn transform2d_ball_ball_scale_applies_once() {
    // Ball(1) at 0 against Ball(1) scaled by 2 at (5, 0): a gap of 2.
    let a = Transform2d::from_translation(Vec2::ZERO);
    let b = Transform2d::from_translation(Vec2::new(5.0, 0.0)).with_scale(2.0);
    let ball = Ball::new(1.0);
    assert!(!ball.at(&a).collides(&ball.at(&b)));
    assert!(near(ball.at(&a).toi(&ball.at(&b), Vec2::X), 2.0));
}

#[test]
fn transform2d_ball_point_uses_the_ball_scale() {
    // Ball(1) scaled by 2 at 0, point at (3, 0) with its own scale.
    let ball = Transform2d::from_translation(Vec2::ZERO).with_scale(2.0);
    let point = Transform2d::from_translation(Vec2::new(3.0, 0.0)).with_scale(0.5);
    let r = Ball::new(1.0).at(&ball).toi(&Point.at(&point), Vec2::X);
    assert!(near(r, 1.0), "{r:?}");
    let r = Point.at(&point).toi(&Ball::new(1.0).at(&ball), Vec2::NEG_X);
    assert!(near(r, 1.0), "{r:?}");
}

#[test]
fn transform2d_toi_and_exit_exits_when_starting_inside() {
    let t = Transform2d::from_translation(Vec2::ZERO);
    let r = Point.at(&t).toi_and_exit(&Ball::new(1.0).at(&t), Vec2::X);
    assert!(near_span(r, (0.0, 1.0)), "{r:?}");
}

#[test]
fn transform2d_negative_scale_casts() {
    // Scale -1 at 0, the other at (5, 0): a gap of 3.
    let a = Transform2d::from_translation(Vec2::ZERO).with_scale(-1.0);
    let b = Transform2d::from_translation(Vec2::new(5.0, 0.0));
    let (ball, square) = (Ball::new(1.0), Box2d::square(1.0));
    let r = ball.at(&a).toi(&ball.at(&b), Vec2::X);
    assert!(near(r, 3.0), "ball-ball {r:?}");
    let r = square.at(&a).toi(&square.at(&b), Vec2::X);
    assert!(near(r, 3.0), "box-box {r:?}");
    let r = ball.at(&a).toi(&square.at(&b), Vec2::X);
    assert!(near(r, 3.0), "ball-box {r:?}");
}

/// EPA refined a near-circle evenly, so it ran out of iterations before the tiny differences
/// between directions showed, and returned its last edge, pointing anywhere. It now returns
/// the shortest support distance it has seen.
#[test]
fn deep_near_concentric_balls_separate() {
    let (a, b) = (Vec2::new(0.1655, 0.1422), Vec2::ZERO);
    let (small, large) = (Ball::new(0.7204), Ball::new(4.7942));
    let p = small.at(&a).penetrates(&large.at(&b)).unwrap();
    let depth = (0.7204 + 4.7942) - (a - b).length();
    let left = (0.7204 + 4.7942) - (a + p - b).length();
    assert!(
        (p.length() - depth).abs() < 1e-3 && left.abs() < 1e-3,
        "p = {p:?} for a depth of {depth} leaves {left} of overlap"
    );
}

#[test]
fn concentric_balls_penetrate_by_full_depth() {
    let z = Vec2::ZERO;
    let p = Ball::new(1.0)
        .at(&z)
        .penetrates(&Ball::new(2.0).at(&z))
        .unwrap();
    assert!((p.length() - 3.0).abs() < 1e-3, "{p:?}");
}

#[test]
fn coincident_boxes_penetrate_by_full_depth() {
    let z = Vec2::ZERO;
    let rect = Box2d::new(Vec2::new(2.0, 1.0));
    let p = rect.at(&z).penetrates(&rect.at(&z)).unwrap();
    assert!((p.length() - 2.0).abs() < 1e-3, "{p:?}");
}

/// GJK compared a cubic triple product with an absolute `1e-10`, so small shapes collided
/// across a gap, depending on the order.
#[test]
fn small_balls_apart_in_both_directions() {
    // 0.022 apart with radii 0.01: a gap of 0.002.
    let ball = Ball::new(0.01);
    let (a, b) = (Vec2::new(0.00123, -0.0007), Vec2::new(0.016786, -0.016256));
    assert!(!ball.at(&a).collides(&ball.at(&b)));
    assert!(!ball.at(&b).collides(&ball.at(&a)));
}

#[test]
fn no_false_positives_at_small_scale() {
    // Balls with a gap of a tenth of their radius, in 360 directions.
    for r in [0.01f32, 0.001] {
        for i in 0..360 {
            let dir = Rotation2d::from_angle((i as f32).to_radians()) * Vec2::X;
            let a = Vec2::new(0.123 * r, -0.07 * r);
            let b = a + dir * (2.2 * r);
            let ball = Ball::new(r);
            assert!(!ball.at(&a).collides(&ball.at(&b)), "r = {r}, {i}°");
        }
    }
}

/// The same scenes at every scale give the same answers, scaled.
#[test]
fn scale_invariance() {
    // Rotated and scaled, so `Collider::support` maps every direction.
    let placed = |p: Vec2| {
        Transform2d::from_translation(p)
            .with_rotation(Rotation2d::from_angle(0.3))
            .with_scale(2.0)
    };
    for k in [1e-6f32, 1e-3, 1.0, 1e3, 1e6] {
        let (ball, square) = (Ball::new(k), Box2d::square(k));
        let z = Vec2::ZERO;
        for i in 0..24 {
            let dir = Rotation2d::from_angle((15.0 * i as f32).to_radians()) * Vec2::X;
            let (apart, overlapping) = (dir * (2.2 * k), dir * (1.8 * k));
            let msg = format!("k = {k}, {i}");
            assert!(!ball.at(&z).collides(&ball.at(&apart)), "{msg}");
            assert!(!ball.at(&apart).collides(&ball.at(&z)), "{msg}");
            assert!(ball.at(&z).collides(&ball.at(&overlapping)), "{msg}");
            // Scaled by 2, so 0.4k apart and overlapping by 0.4k.
            let c = Vec2::new(0.5 * k, -0.25 * k);
            let (pa, pb) = (placed(c), placed(c + dir * (4.4 * k)));
            assert!(!ball.at(&pa).collides(&ball.at(&pb)), "{msg}");
            assert!(!ball.at(&pb).collides(&ball.at(&pa)), "{msg}");
            assert!(
                ball.at(&pa)
                    .collides(&ball.at(&placed(c + dir * (3.6 * k)))),
                "{msg}"
            );
        }
        // Squares overlapping by 0.2k along x, and 0.2k apart.
        let p = square
            .at(&z)
            .penetrates(&square.at(&Vec2::new(1.8 * k, 0.3 * k)));
        assert!(
            p.is_some_and(|p| (p - Vec2::new(-0.2 * k, 0.0)).length() < 1e-4 * k),
            "k = {k}: {p:?}"
        );
        let apart = Vec2::new(2.2 * k, 0.3 * k);
        assert!(!square.at(&z).collides(&square.at(&apart)), "k = {k}");
    }
}

/// Coincident points touch, as they do in 3D.
#[test]
fn coincident_points_touch() {
    for p in [Vec2::ZERO, Vec2::new(3.0, -2.0)] {
        assert!(Point.at(&p).collides(&Point.at(&p)), "{p}");
        assert_eq!(
            Point.at(&p).penetrates(&Point.at(&p)),
            Some(Vec2::ZERO),
            "{p}"
        );
        let dot = Ball::new(0.0);
        assert!(dot.at(&p).collides(&dot.at(&p)), "{p}");
        assert!(Point.at(&p).collides(&dot.at(&p)), "{p}");
        assert!(!Point.at(&p).collides(&Point.at(&(p + Vec2::X))), "{p}");
    }
}

/// Far from the origin, `Collider::support` blurred GJK's short search directions. They are
/// now as long as the shapes, which is enough at 1e4.
#[test]
fn far_from_origin_ball_contains_point() {
    // 0.69 apart with radius 0.94, near (1e4, -1e4).
    let ball = Ball::new(0.942_961_9);
    let (p, c) = (
        Vec2::new(9997.541, -9997.661),
        Vec2::new(9998.233, -9997.66),
    );
    assert!(Point.at(&p).collides(&ball.at(&c)));
    assert!(ball.at(&c).collides(&Point.at(&p)));
    assert!(ball.at(&c).penetrates(&Point.at(&p)).is_some());
}

/// `Collider::support` mapped directions through the inverse transformation, adding and then
/// subtracting its translation, so far from the origin short directions came out as zero.
#[test]
fn far_from_origin_support_keeps_short_directions() {
    let c = Vec2::new(1e4, -1e4);
    let ball = Ball::new(1.0);
    for len in [1e-4f32, 1e-8] {
        let d = Vec2::X * len;
        let want = c + Vec2::X;
        let got = [
            ball.at(&c).support(d),
            ball.at(&ScaleTranslate2d::from_translation(c)).support(d),
            ball.at(&Transform2d::from_translation(c)).support(d),
        ];
        for (i, s) in got.into_iter().enumerate() {
            assert!((s - want).length() < 1e-2, "{len}, {i}: {s}");
        }
    }

    // Turned and scaled by 2.
    let t = Transform2d::from_translation(c)
        .with_angle(0.3)
        .with_scale(2.0);
    for i in 0..8 {
        let d = Rotation2d::from_angle(i as f32 * 0.8) * Vec2::X * 1e-4;
        let s = ball.at(&t).support(d);
        let want = c + 2.0 * d.normalize();
        assert!((s - want).length() < 1e-2, "ball {i}: {s}, want {want}");
        let corners = [
            Vec2::ONE,
            Vec2::new(1.0, -1.0),
            Vec2::NEG_ONE,
            Vec2::new(-1.0, 1.0),
        ];
        let corner = corners
            .into_iter()
            .max_by(|a, b| {
                (t.rotation * *a)
                    .dot(d)
                    .total_cmp(&(t.rotation * *b).dot(d))
            })
            .unwrap();
        let (s, want) = (Box2d::square(1.0).at(&t).support(d), t.apply(corner));
        assert!((s - want).length() < 1e-2, "square {i}: {s}, want {want}");
    }
}

/// A user-defined transformation with uneven scale, which `Transformation2d` allows.
#[derive(Debug, Clone, Copy)]
struct Stretch {
    t: Vec2,
    s: Vec2,
}

impl Transformation2d for Stretch {
    fn apply_to_origin(&self) -> Vec2 {
        self.t
    }
    fn apply(&self, p: Vec2) -> Vec2 {
        p * self.s + self.t
    }
    fn support_direction(&self, dir: Vec2) -> Vec2 {
        dir * self.s
    }
}

/// `Collider::support` went through `inverse`, which is right only for uniform scale. Such
/// types now implement `Transformation2d::support_direction`.
#[test]
fn uneven_scale_support() {
    // Ball(1) stretched to an ellipse with semi-axes 1 and 4. Its support along (1, 1) is
    // the point maximizing x + y.
    let e = Stretch {
        t: Vec2::ZERO,
        s: Vec2::new(1.0, 4.0),
    };
    let s = Ball::new(1.0).at(&e).support(Vec2::ONE);
    let want = Vec2::new(1.0, 16.0) / 17f32.sqrt();
    assert!((s - want).length() < 1e-4, "{s:?}, want {want:?}");
}

/// `penetrates` went through EPA for every pair. EPA stops at a tolerance on the depth, and on
/// a curve the direction's error is about its square root: up to about 3e-3 rad. Points,
/// balls, boxes and polygons have exact formulas now.
#[test]
fn curved_penetration_is_exact() {
    let check = |p: Option<Vec2>, want: Vec2, what: &str| {
        assert!(
            p.is_some_and(|p| (p - want).length() < 1e-5),
            "{what}: {p:?}, not {want:?}"
        );
    };
    let (ball, square) = (Ball::new(1.0), Box2d::square(1.0));
    let poly = square_poly(1.0);
    let z = Vec2::ZERO;
    for k in 0..32 {
        // All the way round, for balls and points.
        let dir = Vec2::from_angle(0.1 + k as f32 * std::f32::consts::TAU / 32.0);
        let (near, nearer) = (dir * 1.5, dir * 0.5);
        check(
            ball.at(&z).penetrates(&ball.at(&near)),
            -nearer,
            "ball-ball",
        );
        check(
            Point.at(&nearer).penetrates(&ball.at(&z)),
            nearer,
            "point-ball",
        );
        check(
            ball.at(&z).penetrates(&Point.at(&nearer)),
            -nearer,
            "ball-point",
        );
        // Out of the corner at (1, 1): a radius from it, half of it deep.
        let dir = Vec2::from_angle(0.1 + k as f32 * (std::f32::consts::FRAC_PI_2 - 0.2) / 31.0);
        let out = dir * 0.5;
        let center = Vec2::ONE + out;
        check(ball.at(&center).penetrates(&square.at(&z)), out, "ball-box");
        check(
            square.at(&z).penetrates(&ball.at(&center)),
            -out,
            "box-ball",
        );
        check(
            ball.at(&center).penetrates(&poly.at(&z)),
            out,
            "ball-polygon",
        );
        check(
            poly.at(&z).penetrates(&ball.at(&center)),
            -out,
            "polygon-ball",
        );
    }
}

/// A ball of a game's own, with only a support function, so that its casts go through the
/// support functions, where it is curved.
struct Round(f32);

impl Shape for Round {
    fn support(&self, dir: Vec2) -> Vec2 {
        dir.normalize_or_zero() * self.0
    }
}

/// A capsule of a game's own, the same way.
struct Pill(Capsule);

impl Shape for Pill {
    fn support(&self, dir: Vec2) -> Vec2 {
        let c = self.0;
        let end = if dir.dot(c.b - c.a) >= 0.0 { c.b } else { c.a };
        end + dir.normalize_or_zero() * c.radius
    }
}

fn at(x: f32, y: f32, cos: f32, sin: f32, scale: f32) -> Transform2d {
    Transform2d {
        translation: Vec2::new(x, y),
        rotation: Rotation2d::from_cos_sin(cos, sin),
        scale,
    }
}

/// From 1e4 away, the support points are rounded to 1e-3. Newton's method on where they are,
/// for a game's own curved shape, stopped where the support point jumped back across a side,
/// taking it for flat, and the point was left 3e-2 or more from where the shapes touched: here,
/// at a polygon's corner, beyond the side the normal was left on; along a `Pill`'s side, which
/// GJK's normal missed by 1e-3 rad; and, from 1e4 across, round a `Pill`'s end 25 from its side.
/// Found by the randomized suites' `far` and `huge` tests at 100 times the cases.
#[test]
fn a_round_touches_where_it_does_from_far_away() {
    let poly = Poly2d::new(vec![
        Vec2::new(0.230_010_39, 0.337_210_5),
        Vec2::new(0.341_079_6, -0.036_782_235),
        Vec2::new(-0.289_660_66, -0.831_921_94),
        Vec2::new(-1.177_236_4, -0.028_373_57),
        Vec2::new(-1.108_076_1, 0.158_748_75),
        Vec2::new(-0.772_062_54, 0.511_679_53),
        Vec2::new(-0.590_387_2, 0.592_488_35),
    ]);
    let cases = [
        (
            Round(1.858_190_4)
                .at(&at(
                    9_999.009,
                    -10_001.42,
                    -0.315_976_53,
                    -0.948_767_07,
                    2.760_154_2,
                ))
                .cast(
                    &poly.at(&at(
                        10_002.542,
                        -9_997.21,
                        -0.391_033_7,
                        0.920_376_3,
                        1.039_806_8,
                    )),
                    Vec2::new(6.959_45, 0.0),
                ),
            Vec2::new(10_002.215, -9_998.016),
            5e-3,
        ),
        (
            Round(1.738_990_1)
                .at(&at(
                    9_998.677,
                    -10_001.645_5,
                    0.691_249_6,
                    -0.722_616,
                    2.982_911_6,
                ))
                .cast(
                    &Pill(Capsule::new(
                        Vec2::new(0.030_281_007, 0.490_756_24),
                        Vec2::new(-0.201_246_56, 0.307_287_13),
                        0.104_609_34,
                    ))
                    .at(&at(
                        9_997.583,
                        -9_997.388,
                        0.907_719_55,
                        -0.419_577_36,
                        1.0,
                    )),
                    Vec2::new(-1.398_943_5, 2.439_728_7),
                ),
            Vec2::new(9_997.583, -9_997.119),
            5e-3,
        ),
        (
            Round(2_323.354_5)
                .at(&at(
                    -18_609.367,
                    24_510.773,
                    0.834_648_25,
                    0.550_783_46,
                    1.797_411,
                ))
                .cast(
                    &Pill(Capsule::new(
                        Vec2::new(3_484.558, -2_808.111_8),
                        Vec2::new(-12_526.684, -2_808.111_8),
                        12_344.601,
                    ))
                    .at(&at(20_982.21, -9_304.816, 1.0, 0.0, 2.570_935_7)),
                    Vec2::new(42_485.125, -30_376.848),
                ),
            Vec2::new(-11_419.155, 15_212.279),
            1.0,
        ),
    ];
    for (i, (hit, want, slack)) in cases.into_iter().enumerate() {
        let off = hit.map(|hit| hit.point.distance(want));
        assert!(
            off.is_some_and(|off| off < slack),
            "{i}: {hit:?}, {off:?} off"
        );
    }
}

/// Where a `Pill`'s end touched a `Round` round from its side, by less than the probe back, which
/// jumped across the side, Newton's method on where the support points are stopped: it found
/// that the ray's point wasn't past the side's far end, and the side's normal further off than
/// its own. The point was 2.3e-3 from where they touched. Found by the randomized suites at
/// 1000 times the cases.
#[test]
fn a_pill_touches_a_round_short_of_its_side() {
    let a = Pill(Capsule::new(
        Vec2::new(-0.526_656, -1.002_647_8),
        Vec2::new(0.982_322_63, 0.006_762_981_4),
        0.555_759_4,
    ));
    let ta = at(-1.920_994_2, -1.198_900_9, 0.0, 1.0, 0.591_122_15);
    let tb = at(
        1.833_070_8,
        0.517_553_3,
        -0.994_264_66,
        0.106_946_87,
        2.757_951_7,
    );
    let hit = a.at(&ta).cast(
        &Round(1.082_637_3).at(&tb),
        Vec2::new(7.786_795, 3.671_045_3),
    );
    let want = Vec2::new(-0.651_780_4, -1.138_008);
    let off = hit.map(|hit| hit.point.distance(want));
    assert!(off.is_some_and(|off| off < 1e-4), "{hit:?}, {off:?} off");
}

/// A game's own shape was asked for its support points in the world, each rounded where it was,
/// by 1e-3 at 1e4 from the origin, which
/// turned 7% of its ways out by more than 1e-2 rad, up to 0.51, before Newton's method on the turn
/// brought most of them back. It is measured from its own origin now, so where the
/// shapes' places are exact, as here, so is every answer but the point, which is in the world.
#[test]
fn a_round_far_from_the_origin_answers_as_near_it() {
    let mut draw = drawn();
    let far = Vec2::new(8_192.0, -8_192.0);
    let (round, square) = (Round(0.8), Box2d::new(Vec2::new(0.7, 1.1)));
    let pill = Pill(Capsule::new(Vec2::new(-0.8, 0.3), Vec2::new(0.9, 0.2), 0.6));
    let mut hits = 0;
    for i in 0..500 {
        let mut place = || {
            // To a 1024th, which `f32` holds as far away as `far`.
            let p = Vec2::new(draw(), draw()) * 1.5;
            let t = Transform2d {
                translation: (p * 1024.0).round() / 1024.0,
                rotation: Rotation2d::from_angle(draw() * 3.0),
                scale: 1.5 + draw(),
            };
            let away = Transform2d {
                translation: t.translation + far,
                ..t
            };
            [t, away]
        };
        let ([t, t_away], [u, u_away]) = (place(), place());
        let vel = Vec2::new(draw(), draw());
        macro_rules! check {
            ($a:expr, $b:expr) => {
                let near = ($a.at(&t), $b.at(&u));
                let away = ($a.at(&t_away), $b.at(&u_away));
                let what = concat!(stringify!($a), " and ", stringify!($b));
                assert_eq!(
                    near.0.collides(&near.1),
                    away.0.collides(&away.1),
                    "{i}: {what}"
                );
                assert_eq!(
                    near.0.penetrates(&near.1),
                    away.0.penetrates(&away.1),
                    "{i}: {what}"
                );
                let [near, away] =
                    [near.0.cast(&near.1, vel), away.0.cast(&away.1, vel)].map(|hit| {
                        hits += usize::from(hit.is_some());
                        hit.map(|hit| (hit.time, hit.normal))
                    });
                assert_eq!(near, away, "{i}: {what}");
            };
        }
        check!(round, square);
        check!(round, pill);
        check!(pill, square);
    }
    assert!(hits > 1500, "{hits} hits");
}

/// The casts of points and balls square the speed, which underflows below about 1e-19 and
/// overflows above about 1e19. Those go in units of the velocity's largest component instead,
/// and a velocity too small for its reciprocal to be finite is at rest.
#[test]
fn ball_casts_at_any_speed() {
    let (z, ball) = (Vec2::ZERO, Ball::new(1.0));
    let (head_on, beside) = (Vec2::new(-3.0, 0.0), Vec2::new(-3.0, 1.5));
    for speed in [1e-30_f32, 1e-20, 1.0, 1e20, 1e30] {
        for dir in [Vec2::X, Vec2::new(1.0, 0.01).normalize()] {
            let vel = dir * speed;
            // How far it goes before it is `radius` from the center.
            let reach = |radius: f32| 3.0 * dir.x - (radius * radius - 9.0 * dir.y * dir.y).sqrt();
            let toi = Point.at(&head_on).toi(&ball.at(&z), vel);
            let distance = toi.map(|t| t * speed);
            assert!(
                distance.is_some_and(|d| (d - reach(1.0)).abs() < 1e-5),
                "{vel}: {toi:?}"
            );
            let hit = ball.at(&head_on).cast(&ball.at(&z), vel);
            let distance = hit.map(|hit| hit.time * speed);
            assert!(
                distance.is_some_and(|d| (d - reach(2.0)).abs() < 1e-5),
                "{vel}: {hit:?}"
            );
            assert!(
                (hit.unwrap().normal - Vec2::NEG_X).length() < 1e-2,
                "{hit:?}"
            );
            // Past it, a half beside, it misses.
            assert_eq!(Point.at(&beside).toi(&ball.at(&z), vel), None, "{vel}");
        }
    }
    let at_rest = Vec2::new(1e-40, 0.0);
    assert_eq!(Point.at(&head_on).toi(&ball.at(&z), at_rest), None);
    assert_eq!(ball.at(&head_on).cast(&ball.at(&z), at_rest), None);
}

/// A polygon with only a support function, as a game's own is.
struct Hull(Poly2d);

impl Shape for Hull {
    fn support(&self, dir: Vec2) -> Vec2 {
        self.0.support(dir)
    }
}

/// A game's own hull, by its points, some of them in it.
struct Points(Vec<Vec2>);

impl Shape for Points {
    fn support(&self, dir: Vec2) -> Vec2 {
        let furthest = (self.0.iter()).max_by(|p, q| p.dot(dir).total_cmp(&q.dot(dir)));
        *furthest.expect("a hull has points")
    }
}

/// A thin hull 17 long across another: EPA's way out is 2e-5 longer than the shortest, as it is good
/// to 1e-5 of their size. A cast settles its normal by how far the two reach along it, from one
/// corner's side to the next, past the one where that no longer gets less.
#[test]
fn the_normal_out_of_a_long_thin_hull_is_the_shortest_way() {
    let a = Points(vec![
        Vec2::new(2.880_724_4, 0.177_211),
        Vec2::new(-6.644_623_3, 0.119_543_64),
        Vec2::new(-2.317_772_2, -0.181_109_41),
        Vec2::new(-3.074_232_6, -0.175_652_25),
        Vec2::new(-2.356_243_6, -0.180_872_3),
        Vec2::new(8.544_707, -0.022_688_687),
        Vec2::new(-8.281_765, 0.051_250_6),
    ]);
    let b = Points(vec![
        Vec2::new(1.721_906_9, -0.219_337_06),
        Vec2::new(-1.235_480_7, 0.411_679_4),
        Vec2::new(1.877_709_6, -0.028_130_004),
        Vec2::new(-1.866_032_2, -0.066_930_72),
    ]);
    let ta =
        Transform2d::from_translation(Vec2::new(2.330_944, -2.463_769_2)).with_angle(-1.040_168_8);
    let tb = Transform2d::from_translation(Vec2::ZERO);
    let (in_a, in_b) = (placed(&a.0, &ta), placed(&b.0, &tb));
    // How far `a` goes along a unit vector until it is out of `b`, and the least of that across the
    // line through any two points of either, which the shortest way out is.
    let most = |points: &[DVec2], dir: DVec2| {
        (points.iter().map(|p| p.dot(dir))).fold(f64::NEG_INFINITY, f64::max)
    };
    let depth = |normal: DVec2| most(&in_b, normal) + most(&in_a, -normal);
    let sides = [&in_a, &in_b].into_iter().flat_map(|points| {
        (points.iter()).flat_map(|&p| points.iter().map(move |&q| (q - p).perp()))
    });
    let shortest = sides
        .filter(|across| *across != DVec2::ZERO)
        .map(|across| depth(across.normalize()))
        .fold(f64::INFINITY, f64::min);
    for vel in [Vec2::X, Vec2::NEG_Y, Vec2::new(-0.6, 0.8)] {
        let hit = a.at(&ta).cast(&b.at(&tb), vel).unwrap();
        assert_eq!(hit.time, 0.0);
        let long = depth(wide(hit.normal).normalize()) - shortest;
        assert!(long < 2e-6, "{long} longer than {shortest}");
    }
}

/// The way out of shapes that only touch went along a ray through their middles, where GJK and EPA
/// found none, each the mean of its support points along x and y: on this triangle, all of them the two
/// ends of the side that the point is on, so that the ray ran along it. A move by nothing went up to
/// 2.8 out, and the normal of a cast was up to 90° off. Where the point is a rounding outside, it was
/// that rounding's way.
#[test]
fn a_triangle_that_touches_a_point_stays_and_the_point_hits_its_side() {
    // The first two corners are the furthest along both axes, and the side between them is on the
    // line x + y = 0.
    let ends = [Vec2::new(2.0, -2.0), Vec2::new(-2.0, 2.0)];
    let triangle = Poly2d::new(vec![ends[0], Vec2::ONE, ends[1]]);
    let (hull, origin) = (Hull(triangle.clone()), Vec2::ZERO);
    let (vel, normal) = (Vec2::new(0.5, 1.0), -Vec2::ONE.normalize());
    for i in 1..2000 {
        let on = ends[0].lerp(ends[1], i as f32 / 2000.0);
        let moves = [
            triangle
                .at(&origin)
                .move_and_slide([Point.at(&on)], Vec2::ZERO, 0.0),
            Point
                .at(&on)
                .move_and_slide([triangle.at(&origin)], Vec2::ZERO, 0.0),
        ];
        for slide in moves {
            // Out by the skin: 1/256 of the triangle's half size, 2, and 1/16 of that more.
            assert!(slide.moved.length() < 1.07 * 2.0 / 256.0, "{on}: {slide:?}");
        }
        let own = Point
            .at(&on)
            .cast(&hull.at(&origin), vel)
            .expect("they touch");
        assert!((own.normal - normal).length() < 1e-3, "{on}: {own:?}");
        assert!((own.point - on).length() < 1e-4, "{on}: {own:?}");
        let known = Point
            .at(&on)
            .cast(&triangle.at(&origin), vel)
            .expect("they touch");
        assert!((known.normal - normal).length() < 1e-3, "{on}: {known:?}");
    }
}

/// A point that a cast left on this triangle's side went through it as it moved on, 0.48 deep, from 72
/// of these 20,000 places.
#[test]
fn a_point_on_a_triangles_side_does_not_go_through_it() {
    let ends = [
        Vec2::new(-1.999_344, -2.244_402_6),
        Vec2::new(0.932_995_56, 2.842_692_9),
    ];
    let triangle = Poly2d::new(vec![ends[0], ends[1], Vec2::new(-1.768_667_3, 2.276_913)]);
    let at = Vec2::new(1.662_729_3, 0.953_513_6);
    let out = Vec2::new(0.866_371_45, -0.499_4);
    let vel = Vec2::new(-1.180_494_4, 2.757_976_3);
    for i in 1..20_000 {
        let from = at + ends[0].lerp(ends[1], i as f32 / 20_000.0) + 5.0 * out;
        let on = from
            - out
                * Point
                    .at(&from)
                    .toi(&triangle.at(&at), -out)
                    .expect("it hits");
        let slide = Point.at(&on).move_and_slide([triangle.at(&at)], vel, 0.2);
        // Along the side, whose end is further than it goes, or past it.
        let deep = (at + ends[0] - on - slide.moved).dot(out);
        assert!(deep < 1e-5, "{on}: {deep} deep, {slide:?}");
    }
}

/// How far the shortest way out of a shape goes was where a ray cast back along it meets the shape. From a
/// corner the way runs along a side, so by a rounding the ray met that side anywhere, or nothing, and a
/// move by nothing took what was at the corner through the shape, a segment at a box's 1 time in 100 here. So
/// was the point of a `cast` at a stretched shape's up to 2.6 from the corner, 1 time in 75. Both are where
/// the shape reaches furthest along the way out now.
#[test]
fn what_is_at_a_corner_is_not_moved_through_the_shape() {
    let mut draw = drawn();
    for _ in 0..20_000 {
        let half = Vec2::new(draw(), draw()).abs() + 0.1;
        let corners = corners(half);
        let turned = Transform2d {
            translation: Vec2::new(draw(), draw()) * 3.0,
            rotation: Rotation2d::from_angle(draw() * 3.2),
            scale: 1.0,
        };
        let stretched = Stretch {
            t: turned.translation,
            s: Vec2::new(draw(), draw()).abs() + 0.3,
        };
        let vel = Vec2::new(draw(), draw());
        // A box, a game's own, and a built-in shape stretched as a game's own transformation does.
        stays_at(Box2d::new(half).at(&turned), turned.apply(corners[0]), vel);
        let own = Hull(Poly2d::new(corners));
        stays_at(own.at(&turned), turned.apply(corners[0]), vel);
        let corners = corners.map(|corner| turned.rotation * corner);
        let built_in = Poly2d::new(corners);
        stays_at(built_in.at(&stretched), stretched.apply(corners[0]), vel);
    }
}

/// A point at a `corner` of `b`, and a segment from there on, away from `b`'s origin, which is its middle:
/// a move by nothing leaves them there, and a cast that finds them touching has them touch there.
fn stays_at<S: Shape, T: Transformation2d>(b: Collider<'_, S, T>, corner: Vec2, vel: Vec2) {
    let away = Segment::new(Vec2::ZERO, corner - b.transformation.apply_to_origin());
    let (point, segment) = (Point.at(&corner), away.at(&corner));
    let moves = [
        point.move_and_slide([b], Vec2::ZERO, 0.0),
        segment.move_and_slide([b], Vec2::ZERO, 0.0),
    ];
    for slide in moves {
        assert!(slide.moved.length() < 1e-5, "{corner}: {slide:?}");
    }
    for hit in [point.cast(&b, vel), segment.cast(&b, vel)] {
        if let Some(hit) = hit.filter(|hit| hit.time == 0.0) {
            let off = (hit.point - corner).length();
            assert!(off < 1e-5, "{corner}: {hit:?}");
        }
    }
}

/// Two flat shapes touch for one moment as they pass through each other, and two axes square on to both had
/// that moment a rounding apart, so that the later entry came after the sooner exit. At random turns, a box
/// of no width went through a segment it lay along on 60% of casts, and on 31% where their own axes were a
/// quarter turn apart, as two polygons of two points did. The ray cast through the support functions had it
/// so for a shape that flew straight on: a move took a segment through another on 20%.
#[test]
fn flat_shapes_do_not_pass_through_each_other() {
    let mut draw = drawn();
    for scene in 0..1_000 {
        let angle = draw() * 3.2;
        let at = |translation: Vec2, angle: f32| Transform2d {
            translation,
            rotation: Rotation2d::from_angle(angle),
            scale: 1.0,
        };
        let ta = at(Vec2::new(draw(), draw()) * 3.0, angle);
        let (along, normal) = (ta.rotation * Vec2::X, ta.rotation * Vec2::Y);
        // Down onto the other, which it meets less than 1 from its middle: straight, or at a slant.
        let height = 2.5 + 1.5 * draw();
        let to = ta.translation - normal * height + along * (0.3 * draw());
        let slant = if scene % 2 == 0 { 0.0 } else { 0.2 * draw() };
        let meet = Meeting {
            vel: along * slant - normal * height * (2.0 + draw()),
            height,
            normal,
        };
        let end = Vec2::X * (1.5 + 0.5 * draw());
        // The other lies along its own x, or along its own y.
        let others = [
            (Vec2::X, at(to, angle)),
            (Vec2::Y, at(to, angle + FRAC_PI_2)),
        ];
        for (axis, tb) in others {
            let end_b = axis * (1.5 + 0.5 * draw());
            let flat = Box2d::new(end_b);
            meet.each(Segment::new(-end_b, end_b).at(&tb), &ta, end);
            meet.each(flat.at(&tb), &ta, end);
            meet.each(Poly2d::new([-end_b, end_b]).at(&tb), &ta, end);
            meet.each(Poly2d::from(flat).at(&tb), &ta, end);
            meet.each(Line(end_b).at(&tb), &ta, end);
        }
    }
}

/// A game's own shape, from `-self.0` to `self.0`.
#[derive(Debug)]
struct Line(Vec2);

impl Shape for Line {
    fn support(&self, dir: Vec2) -> Vec2 {
        self.0 * 1.0f32.copysign(self.0.dot(dir))
    }
}

/// How a flat shape moves onto another, which lies along it, `height` below it along `normal`: at `vel`.
struct Meeting {
    vel: Vec2,
    height: f32,
    normal: Vec2,
}

impl Meeting {
    /// Each shape of no width from `-end` to `end`, and a point, where `ta` puts it, stops at `b`.
    fn each<B: Shape + Debug>(&self, b: Collider<'_, B, Transform2d>, ta: &Transform2d, end: Vec2) {
        let flat = Box2d::new(end);
        self.stops(Point.at(ta), b);
        self.stops(Ball::new(0.0).at(ta), b);
        self.stops(Segment::new(-end, end).at(ta), b);
        self.stops(Capsule::new(-end, end, 0.0).at(ta), b);
        self.stops(flat.at(ta), b);
        self.stops(Poly2d::new([-end, end]).at(ta), b);
        self.stops(Poly2d::from(flat).at(ta), b);
        self.stops(Line(end).at(ta), b);
        // No thicker than a rounding.
        self.stops(Box2d::new(end + Vec2::Y * 1e-7).at(ta), b);
    }

    /// Every cast of `a` hits `b` as they meet, either way round, and a move of it doesn't go through `b`.
    fn stops<A: Shape + Debug, B: Shape + Debug>(
        &self,
        a: Collider<'_, A, Transform2d>,
        b: Collider<'_, B, Transform2d>,
    ) {
        let &Self {
            vel,
            height,
            normal,
        } = self;
        let want = -height / vel.dot(normal);
        let casts = [(a.cast(&b, vel), normal), (b.cast(&a, -vel), -normal)];
        let times = [a.toi(&b, vel), b.toi(&a, -vel)];
        let spans = [a.toi_and_exit(&b, vel), b.toi_and_exit(&a, -vel)];
        // Along the path, to the casts' tolerance.
        let near = |time: f32| (time - want).abs() * vel.length() < 1e-4;
        let right = casts.iter().all(|(hit, normal)| {
            hit.is_some_and(|hit| near(hit.time) && hit.normal.distance(*normal) < 3e-5)
        }) && times.iter().all(|time| time.is_some_and(near))
            && (spans.iter())
                .all(|span| span.is_some_and(|(entry, exit)| near(entry) && near(exit)));
        assert!(
            right,
            "{a:?}, {b:?}, {vel}: {casts:?}, {times:?}, {spans:?}, not {want}, {normal}"
        );
        let slide = a.move_and_slide([b], vel, 1.0);
        let left = height + slide.moved.dot(normal);
        assert!(left > -1e-4, "{a:?}, {b:?}, {vel}: {slide:?}");
    }
}
