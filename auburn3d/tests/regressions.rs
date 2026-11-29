//! Minimal reproducers for known bugs, grouped by the backlog item that fixes them.
//!
//! Each `#[ignore]` reason names the item's `BACKLOG.md` details file. The item un-ignores its
//! tests when it lands and moves them under "Fixed bugs". The randomized suite
//! (`tests/randomized`) covers the same bugs more broadly.

use auburn3d::prelude::*;

fn near(got: Option<f32>, want: f32) -> bool {
    got.is_some_and(|t| (t - want).abs() < 1e-3)
}

fn near_span(got: Option<(f32, f32)>, want: (f32, f32)) -> bool {
    got.is_some_and(|(a, b)| (a - want.0).abs() < 1e-3 && (b - want.1).abs() < 1e-3)
}

const X5: Vec3 = Vec3::new(5.0, 0.0, 0.0);

// Known bugs.

/// The GJK ray cast stalls short of the set for two boxes turned different ways, and takes what
/// it reached for the exit: 0.4796, 0.06 further along the path than where they part. Found by
/// the randomized suite at 1000 times the cases.
#[test]
#[ignore = "backlog/ray-cast-near-miss.md"]
fn turned_boxes_part_where_they_do() {
    let a = Box3d::new(Vec3::new(0.402_245_94, 1.393_772_2, 1.127_872_1));
    let ta = Transform3d {
        pos: Vec3::new(-1.616_545_6, 0.069_453_72, -0.310_398_58),
        rot: auburn3d::Quat::from_xyzw(-0.613_367_86, 0.302_434_15, -0.639_594_14, 0.351_045_3),
        scale: 1.0,
    };
    let b = Box3d::new(Vec3::new(1.112_700_8, 1.079_027_8, 0.782_723_37));
    let tb = Transform3d {
        pos: Vec3::new(-2.247_762_7, 0.770_112_04, -2.384_212_7),
        rot: auburn3d::Quat::from_xyzw(0.0, 0.0, 0.707_106_77, 0.707_106_77),
        scale: 1.0,
    };
    let vel = Vec3::new(-6.136_607_6, -0.0, 0.0);
    let r = a.at(&ta).toi_and_exit(&b.at(&tb), vel);
    assert!(near_span(r, (0.0, 0.469_951)), "{r:?}");
}

/// The same stall, for two turned boxes that overlap now: the exit's ray cast stops 0.0125 from
/// the set, which is 11.7 across, and the cast gives `None`.
#[cfg(feature = "bevy")]
#[test]
#[ignore = "backlog/ray-cast-near-miss.md"]
fn turned_boxes_that_overlap_part() {
    use bevy::prelude::{Quat, Transform};
    let a = Box3d::new(Vec3::new(1.526_616_1, 1.875_923_4, 1.510_261));
    let ta = Transform {
        translation: Vec3::new(2.822_753_4, -0.938_939_6, 0.992_677),
        rotation: Quat::from_xyzw(0.252_292_63, -0.131_222_3, 0.806_131_66, -0.518_922_9),
        scale: Vec3::splat(1.750_676_4),
    };
    let b = Box3d::new(Vec3::new(0.216_372_68, 0.718_185_37, 1.242_573_1));
    let tb = Transform {
        translation: Vec3::new(2.943_335_5, -1.357_085_8, -0.443_443_54),
        rotation: Quat::from_xyzw(-0.440_467, -0.880_017_6, 0.037_786_048, 0.173_580_53),
        scale: Vec3::ONE,
    };
    let vel = Vec3::new(0.0, 0.0, -9.437_617);
    let r = a.at(&ta).toi_and_exit(&b.at(&tb), vel);
    assert!(near_span(r, (0.0, 0.656_837)), "{r:?}");
}

// Fixed bugs.

/// The generic cast stalled short of a box that a point's path misses by 0.0029, and took it
/// for a graze: what it reached was within its stall tolerance, 1e-3 of the box's size. It
/// gave up on the first step that got no nearer, which rounding can make of one that does.
/// Points against boxes have an exact cast, so this calls `shape_cast` itself.
#[test]
fn shape_cast_near_miss() {
    let point = Vec3::new(-1.8623064, -0.6821871, -2.0441236);
    let cube = Box3d::new(Vec3::new(1.5448021, 1.4674568, 0.23566282));
    let tr = Transform3d {
        pos: Vec3::new(-0.5543475, -0.4805994, 2.0603495),
        rot: auburn3d::Quat::from_xyzw(-0.53891766, -0.26493365, 0.40215093, 0.69112414),
        scale: 1.0,
    };
    let vel = Vec3::new(4.1491265, 0.48336107, 10.507398);
    let got = auburn3d::algorithm::shape_cast(|_| point, |dir| cube.at(&tr).support(dir), vel);
    assert_eq!(got, None);
    // The exact cast gets it right, either way along the line.
    assert_eq!(Point.at(&point).toi_and_exit(&cube.at(&tr), vel), None);
    assert_eq!(Point.at(&point).toi_and_exit(&cube.at(&tr), -vel), None);
}

/// 3D casts involving boxes used conservative advancement, which stopped at t = 1, stalled once
/// the shapes' projections along the motion overlapped, stepped exit times by 0.01 and never
/// went below 0. They are a GJK ray cast now.
#[test]
fn box_casts_past_t_one() {
    let z = Vec3::ZERO;
    let cube = Box3d::cube(1.0);
    let r = cube
        .at(&z)
        .toi(&cube.at(&Vec3::new(10.0, 0.0, 0.0)), Vec3::X);
    assert!(near(r, 8.0), "toi {r:?}");
    let r = cube.at(&z).toi_and_exit(
        &cube.at(&Vec3::new(3.0, 0.0, 0.0)),
        Vec3::new(2.0, 0.0, 0.0),
    );
    assert!(near_span(r, (0.5, 2.5)), "toi_and_exit {r:?}");
    // Overlapping, they part at 1.5 moving right and at 0.5 moving left.
    let (b, vel) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0));
    let r = cube.at(&z).toi_and_exit(&cube.at(&b), vel);
    assert!(near_span(r, (0.0, 1.5)), "overlapping {r:?}");
    let r = cube.at(&z).toi_and_exit(&cube.at(&b), -vel);
    assert!(near_span(r, (0.0, 0.5)), "overlapping, moving left {r:?}");
}

#[test]
fn box_cast_does_not_stall() {
    let (a, b) = (
        Vec3::new(0.734_034_06, -1.500_807_9, -0.983_083_25),
        Vec3::new(-2.359_465, 2.231_857_3, -2.132_815_8),
    );
    let ba = Box3d::new(Vec3::new(1.888_601_7, 1.540_556_1, 1.050_958_3));
    let bb = Box3d::new(Vec3::new(1.635_752_7, 1.587_372, 1.962_005_4));
    let vel = Vec3::new(-8.827_759, 8.827_759, -8.827_759);
    let r = ba.at(&a).toi(&bb.at(&b), vel);
    assert!(near(r, 0.0685), "{r:?}");
}

#[test]
fn box_ball_toi_and_exit() {
    let r = Box3d::cube(1.0)
        .at(&Vec3::ZERO)
        .toi_and_exit(&Ball::new(1.0).at(&X5), X5);
    assert!(near_span(r, (0.6, 1.4)), "{r:?}");
}

/// Ball–Point casts over all of time never went below 0, so a ball over a point exited at the
/// wrong time, and one past it hit it.
#[test]
fn ball_point_casts_from_inside_and_past() {
    let z = Vec3::ZERO;
    let ball = Ball::new(1.0);
    let (inside, behind) = (Vec3::new(0.5, 0.0, 0.0), Vec3::new(-3.0, 0.0, 0.0));
    let inside = Point.at(&inside);
    let r = ball.at(&z).toi_and_exit(&inside, Vec3::X);
    assert!(near_span(r, (0.0, 1.5)), "{r:?}");
    let r = ball.at(&z).toi_and_exit(&inside, Vec3::NEG_X);
    assert!(near_span(r, (0.0, 0.5)), "{r:?}");
    let behind = Point.at(&behind);
    let r = ball.at(&z).toi_and_exit(&behind, Vec3::X);
    assert_eq!(r, None, "contact in the past");
    let r = ball.at(&z).toi_and_exit(&behind, Vec3::NEG_X);
    assert!(near_span(r, (2.0, 4.0)), "{r:?}");
}

/// At zero velocity, Ball–Point casts solved a linear equation that has no solution and gave
/// `None` for overlapping shapes.
#[test]
fn overlap_at_rest() {
    let z = Vec3::ZERO;
    let ball = Ball::new(1.0);
    let r = ball
        .at(&z)
        .toi(&Point.at(&Vec3::new(0.5, 0.0, 0.0)), Vec3::ZERO);
    assert_eq!(r, Some(0.0));
    let r = ball.at(&z).toi(&ball.at(&Vec3::X), Vec3::ZERO);
    assert_eq!(r, Some(0.0));
    let r = ball.at(&z).toi_and_exit(&ball.at(&Vec3::X), Vec3::ZERO);
    assert_eq!(r, Some((0.0, f32::INFINITY)));
    let r = ball.at(&z).toi(&ball.at(&X5), Vec3::ZERO);
    assert_eq!(r, None);
    let r = ball.at(&z).toi_and_exit(&ball.at(&X5), Vec3::ZERO);
    assert_eq!(r, None);
}

/// Ball–Point casts took a velocity with a squared length below 1e-10 as linear motion.
#[test]
fn slow_cast() {
    let z = Vec3::ZERO;
    let ball = Ball::new(1.0);
    let r = ball.at(&z).toi(
        &ball.at(&Vec3::new(3.0, 0.0, 0.0)),
        Vec3::new(1e-6, 0.0, 0.0),
    );
    assert!(r.is_some_and(|t| (t - 1e6).abs() < 1e3), "{r:?}");
}

/// Point–Point `toi_and_exit` gave an exit of infinity. A point passes through another in no time.
#[test]
fn point_point_exit() {
    let z = Vec3::ZERO;
    assert!(near_span(
        Point.at(&z).toi_and_exit(&Point.at(&X5), Vec3::X),
        (5.0, 5.0)
    ));
    assert_eq!(Point.at(&z).toi_and_exit(&Point.at(&X5), -Vec3::X), None);
    let r = Point.at(&z).toi_and_exit(&Point.at(&z), Vec3::ZERO);
    assert_eq!(r, Some((0.0, f32::INFINITY)));
}

/// GJK searched along an edge's perpendicular in its triangle's plane rather than from the
/// edge to the origin, so it cycled through the same edges and triangles and missed.
#[test]
fn ball_box_shallow_overlap() {
    let ball = Ball::new(1.831_465_7);
    let cube = Box3d::new(Vec3::new(1.752_178_4, 1.970_524_4, 1.287_569_6));
    let (a, b) = (
        Vec3::new(-0.940_023_4, -0.721_455_6, 1.826_620_1),
        Vec3::new(1.542_484_3, 1.137_287_1, -1.097_314_2),
    );
    // About 0.0395 deep.
    assert!(ball.at(&a).collides(&cube.at(&b)));
    assert!(cube.at(&b).collides(&ball.at(&a)));
    let p = ball.at(&a).penetrates(&cube.at(&b));
    assert!(
        p.is_some_and(|p| (p.length() - 0.0395).abs() < 1e-3),
        "{p:?}"
    );
    let p = cube.at(&b).penetrates(&ball.at(&a));
    assert!(
        p.is_some_and(|p| (p.length() - 0.0395).abs() < 1e-3),
        "{p:?}"
    );
}

/// EPA oriented faces by which side of them the origin was on, so a face through the origin
/// pointed inwards and the polytope folded onto itself.
#[test]
fn ball_point_penetration_depth() {
    let (a, b) = (
        Vec3::new(2.008_430_5, 1.023_615_4, -2.408_577_4),
        Vec3::new(2.746_634_5, 0.946_395_9, -2.165_105_3),
    );
    let p = Ball::new(1.804_701_3).at(&a).penetrates(&Point.at(&b));
    assert!(
        p.is_some_and(|p| (p.length() - 1.02356).abs() < 1e-2),
        "{p:?}"
    );
}

#[test]
fn box_box_penetration_depth() {
    let (a, b) = (
        Vec3::new(-0.052_579_165, 2.863_538_7, 2.765_394_7),
        Vec3::new(-0.422_937_87, 2.543_839_5, 1.649_674_9),
    );
    let ba = Box3d::new(Vec3::new(1.278_554_9, 1.694_450_7, 0.182_445_94));
    let bb = Box3d::new(Vec3::new(0.850_196_7, 0.184_416_8, 1.903_317_3));
    let p = bb.at(&b).penetrates(&ba.at(&a));
    assert!(
        p.is_some_and(|p| (p.length() - 0.97004).abs() < 1e-2),
        "{p:?}"
    );
}

/// Round shapes need more EPA iterations than boxes. Where it stops short, the answer is the
/// shortest boundary vector it found, so concentric balls get their full depth.
#[test]
fn ball_ball_penetration() {
    let (a, b) = (
        Vec3::new(-1.640_698_3, -0.115_837_81, 2.472_049_7),
        Vec3::new(-2.496_988_8, -1.151_876_4, 0.250_179_77),
    );
    let p = Ball::new(1.301_190_9)
        .at(&a)
        .penetrates(&Ball::new(1.995_153_3).at(&b));
    assert!(
        p.is_some_and(|p| (p.length() - 0.69955).abs() < 1e-2),
        "{p:?}"
    );
    let z = Vec3::ZERO;
    let p = Ball::new(1.0)
        .at(&z)
        .penetrates(&Ball::new(1.0).at(&Vec3::X));
    assert!(
        p.is_some_and(|p| (p - Vec3::NEG_X).length() < 1e-2),
        "{p:?}"
    );
    let p = Ball::new(1.0).at(&z).penetrates(&Ball::new(2.0).at(&z));
    assert!(
        p.is_some_and(|p| (p.length() - 3.0).abs() < 2e-2),
        "concentric {p:?}"
    );
}

#[test]
/// GJK exited early on an absolute `first_point.length_squared() < 1e-10`.
fn tiny_shapes_apart() {
    let z = Vec3::ZERO;
    // A gap of 8e-6.
    let ball = Ball::new(1e-6);
    assert!(!ball.at(&z).collides(&ball.at(&Vec3::new(1e-5, 0.0, 0.0))));
    assert!(!Point.at(&z).collides(&Point.at(&Vec3::new(5e-6, 0.0, 0.0))));
    // A gap of 3e-6.
    let cube = Box3d::cube(1e-6);
    assert!(!cube.at(&z).collides(&cube.at(&Vec3::new(0.0, 0.0, 5e-6))));
}

/// The same scenes at every scale give the same answers, scaled.
#[test]
fn scale_invariance() {
    // Rotated and scaled, so `Collider::support` maps every direction.
    let placed = |p: Vec3| {
        let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
        Transform3d::from_rotation(auburn3d::Quat::from_axis_angle(axis, 0.7))
            .with_translation(p)
            .with_scale(2.0)
    };
    let dirs = [
        Vec3::X,
        Vec3::NEG_Y,
        Vec3::new(1.0, 1.0, 1.0).normalize(),
        Vec3::new(-0.3, 0.8, -0.5).normalize(),
    ];
    for k in [1e-6f32, 1e-3, 1.0, 1e3, 1e6] {
        let (ball, cube) = (Ball::new(k), Box3d::cube(k));
        let z = Vec3::ZERO;
        for (i, dir) in dirs.into_iter().enumerate() {
            let (apart, overlapping) = (dir * (2.2 * k), dir * (1.8 * k));
            let msg = format!("k = {k}, {i}");
            assert!(!ball.at(&z).collides(&ball.at(&apart)), "{msg}");
            assert!(!ball.at(&apart).collides(&ball.at(&z)), "{msg}");
            assert!(ball.at(&z).collides(&ball.at(&overlapping)), "{msg}");
            // Scaled by 2, so 0.4k apart and overlapping by 0.4k.
            let c = Vec3::new(0.5 * k, -0.25 * k, 0.75 * k);
            let (pa, pb) = (placed(c), placed(c + dir * (4.4 * k)));
            assert!(!ball.at(&pa).collides(&ball.at(&pb)), "{msg}");
            assert!(!ball.at(&pb).collides(&ball.at(&pa)), "{msg}");
            assert!(
                ball.at(&pa)
                    .collides(&ball.at(&placed(c + dir * (3.6 * k)))),
                "{msg}"
            );
        }
        // Cubes overlapping by 0.2k along x, and 0.2k apart.
        let p = cube
            .at(&z)
            .penetrates(&cube.at(&Vec3::new(1.8 * k, 0.3 * k, -0.4 * k)));
        assert!(
            p.is_some_and(|p| (p - Vec3::new(-0.2 * k, 0.0, 0.0)).length() < 1e-4 * k),
            "k = {k}: {p:?}"
        );
        let apart = Vec3::new(2.2 * k, 0.3 * k, -0.4 * k);
        assert!(!cube.at(&z).collides(&cube.at(&apart)), "k = {k}");
    }
}

/// Coincident points touch, as they do in 2D.
#[test]
fn coincident_points_touch() {
    for p in [Vec3::ZERO, Vec3::new(3.0, -2.0, 1.0)] {
        assert!(Point.at(&p).collides(&Point.at(&p)), "{p}");
        assert_eq!(
            Point.at(&p).penetrates(&Point.at(&p)),
            Some(Vec3::ZERO),
            "{p}"
        );
        let dot = Ball::new(0.0);
        assert!(dot.at(&p).collides(&dot.at(&p)), "{p}");
        assert!(Point.at(&p).collides(&dot.at(&p)), "{p}");
        assert!(!Point.at(&p).collides(&Point.at(&(p + Vec3::X))), "{p}");
    }
}

/// The reversed 3D casts swapped entry and exit.
#[test]
fn reversed_toi_and_exit_keeps_entry_first() {
    let z = Vec3::ZERO;
    let ball = Ball::new(1.0);
    let r = Point.at(&z).toi_and_exit(&ball.at(&X5), Vec3::X);
    assert!(near_span(r, (4.0, 6.0)), "point-ball {r:?}");
    let r = ball.at(&z).toi_and_exit(&ball.at(&X5), Vec3::X);
    assert!(near_span(r, (3.0, 7.0)), "ball-ball {r:?}");
}

/// `Collider::support` mapped directions through the inverse transformation, adding and then
/// subtracting its translation, so far from the origin short directions came out as zero.
#[test]
fn far_from_origin_support_keeps_short_directions() {
    use auburn3d::transformation::pos3d::Pos3d;
    let c = Vec3::new(1e4, -1e4, 1e4);
    let ball = Ball::new(1.0);
    for len in [1e-4f32, 1e-8] {
        let d = Vec3::X * len;
        let want = c + Vec3::X;
        let got = [
            ball.at(&c).support(d),
            ball.at(&Pos3d(c)).support(d),
            ball.at(&ScaleTranslate3d::from_translation(c)).support(d),
            ball.at(&Transform3d::from_translation(c)).support(d),
        ];
        for (i, s) in got.into_iter().enumerate() {
            assert!((s - want).length() < 1e-2, "{len}, {i}: {s}");
        }
    }

    // Turned and scaled by 2.
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    let t = Transform3d::from_rotation(auburn3d::Quat::from_axis_angle(axis, 0.7))
        .with_translation(c)
        .with_scale(2.0);
    let dirs = [
        Vec3::X,
        Vec3::NEG_Y,
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(-0.3, 0.8, -0.5),
    ];
    for (i, d) in dirs.into_iter().enumerate() {
        let d = d.normalize() * 1e-4;
        let s = ball.at(&t).support(d);
        let want = c + 2.0 * d.normalize();
        assert!((s - want).length() < 1e-2, "ball {i}: {s}, want {want}");
        let local = t.rot.inverse() * d;
        let corner = Vec3::ONE.copysign(local);
        let (s, want) = (Box3d::cube(1.0).at(&t).support(d), t.apply(corner));
        assert!((s - want).length() < 1e-2, "cube {i}: {s}, want {want}");
    }
}

/// GJK searched perpendicular to a line through the origin and, on a flat Minkowski
/// difference, could find only points it already had, so it gave up and missed.
#[test]
fn points_on_flat_boxes() {
    for (axis, half) in [
        (0, Vec3::new(0.0, 1.0, 1.0)),
        (1, Vec3::new(1.0, 0.0, 1.0)),
        (2, Vec3::new(1.0, 1.0, 0.0)),
    ] {
        let flat = Box3d::new(half);
        for at in [Vec3::ZERO, Vec3::new(3.0, -2.0, 5.0)] {
            for offset in [
                Vec3::ZERO,
                Vec3::new(0.5, 0.5, 0.5),
                Vec3::new(-0.25, 0.75, -0.5),
            ] {
                let p = at + offset * half;
                let msg = format!("axis {axis}, at {at}, point {p}");
                assert!(Point.at(&p).collides(&flat.at(&at)), "{msg}");
                assert!(flat.at(&at).collides(&Point.at(&p)), "{msg}");
            }
        }
    }
}

/// `Collider::support` went through `inverse`, which collapses bevy's per-axis scale to its
/// largest, while `apply` keeps it.
#[cfg(feature = "bevy")]
mod bevy_transform {
    use super::*;
    use auburn3d::transformation::Transform3d;
    use bevy::prelude::{EulerRot, Quat, Transform};

    #[test]
    fn uneven_scale_ball() {
        // Ball(1) under scale (1, 4, 1): an ellipsoid. Its support along (1, 1, 0) is the
        // point maximising x + y.
        let t = Transform::from_scale(Vec3::new(1.0, 4.0, 1.0));
        let ball = Ball::new(1.0);
        let s = ball.at(&t).support(Vec3::new(1.0, 1.0, 0.0));
        let want = Vec3::new(1.0, 16.0, 0.0) / 17f32.sqrt();
        assert!((s - want).length() < 1e-3, "{s:?}, want {want:?}");
        // 0.36 + 0.36 < 1 is inside; 0.64 + 0.4225 > 1 is outside.
        assert!(Point.at(&Vec3::new(0.6, 2.4, 0.0)).collides(&ball.at(&t)));
        assert!(!Point.at(&Vec3::new(0.8, 2.6, 0.0)).collides(&ball.at(&t)));
    }

    #[test]
    fn mirrored_box() {
        let t = Transform::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        let cube = Box3d::cube(1.0);
        assert!(Point.at(&Vec3::new(0.5, 0.0, 0.0)).collides(&cube.at(&t)));
        let s = cube.at(&t).support(Vec3::X);
        assert!((s.x - 1.0).abs() < 1e-5, "{s:?}");
    }

    #[test]
    fn uneven_scale_box() {
        let t = Transform::from_scale(Vec3::new(1.0, 4.0, 1.0));
        assert!(
            Point
                .at(&Vec3::new(0.5, 3.5, 0.0))
                .collides(&Box3d::cube(1.0).at(&t))
        );
    }

    /// `inverse` went through `Transform3d`, keeping only the largest scale.
    #[test]
    fn inverse_undoes_a_mirror_and_an_uneven_scale() {
        let p = Vec3::new(0.3, -1.7, 2.2);
        for t in [
            Transform::from_xyz(1.0, 2.0, 3.0)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.7, -0.4, 1.9))
                .with_scale(Vec3::new(-2.0, 2.0, 2.0)),
            Transform::from_xyz(-4.0, 0.5, 0.0)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(1.0, 3.0, 0.5)),
        ] {
            let back = Transformation3d::inverse(&t).apply(t.apply(p));
            assert!((back - p).length() < 1e-5, "{t:?}: {back:?}, want {p:?}");
        }
    }

    /// `Transform3d` has one scale, so the conversion keeps it exactly only when every axis
    /// agrees.
    #[test]
    fn into_transform3d() {
        let scale = |x, y, z| Transform3d::from(Transform::from_scale(Vec3::new(x, y, z))).scale;
        assert_eq!(scale(-2.0, -2.0, -2.0), -2.0);
        // Uneven: the largest magnitude, which covers a ball.
        assert_eq!(scale(-1.0, -1.0, 0.5), 1.0);
        assert_eq!(scale(1.0, -4.0, 1.0), 4.0);
    }
}

/// `penetrates` went through EPA for every pair, which stopped at its cap of 64 iterations on
/// these two balls, off by 7%. Points, balls and boxes have exact formulas now.
#[test]
fn turned_balls_penetrate_exactly() {
    // Pair 678 of the turned benchmarks.
    let at = |pos: [f32; 3], rot: [f32; 4]| Transform3d {
        pos: Vec3::from_array(pos),
        rot: auburn3d::Quat::from_array(rot),
        scale: 1.0,
    };
    let ta = at(
        [5.422267, -1.1981211, -5.8299394],
        [-0.59898335, -0.17183474, -0.7819134, 0.01741162],
    );
    let tb = at(
        [5.3515234, -1.2901306, -5.6765985],
        [-0.21941993, -0.013420136, -0.25052252, -0.942822],
    );
    let (a, b) = (Ball::new(1.4826869), Ball::new(1.0987806));
    let d = ta.pos - tb.pos;
    let want = d.normalize() * (a.radius + b.radius - d.length());
    let p = a.at(&ta).penetrates(&b.at(&tb));
    assert!(
        p.is_some_and(|p| (p - want).length() < 1e-5),
        "{p:?}, not {want:?}"
    );
    let p = b.at(&tb).penetrates(&a.at(&ta));
    assert!(
        p.is_some_and(|p| (p + want).length() < 1e-5),
        "{p:?}, not {:?}",
        -want
    );
}

// Degenerate shapes that work today.

#[test]
fn flat_boxes() {
    let z = Vec3::ZERO;
    let flat = Box3d::new(Vec3::new(1.0, 1.0, 0.0));
    assert!(flat.at(&z).collides(&flat.at(&Vec3::new(0.5, 0.5, 0.0))));
    assert!(Point.at(&z).collides(&flat.at(&z)));
}
