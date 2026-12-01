//! Casts between the built-in shapes, worked out by hand: the pairs that had no casts before
//! every pair went through one generic cast.

use auburn3d::prelude::*;

fn near(got: Option<(f32, f32)>, want: (f32, f32)) -> bool {
    got.is_some_and(|(a, b)| (a - want.0).abs() < 1e-4 && (b - want.1).abs() < 1e-4)
}

#[test]
fn vec3() {
    let (ball, cube) = (Ball::new(1.0), Box3d::cube(1.0));
    let (a, b) = (Vec3::new(-5.0, 0.0, 0.0), Vec3::new(0.0, 0.5, 0.5));
    let got = ball
        .at(&a)
        .toi_and_exit(&cube.at(&b), Vec3::new(2.0, 0.0, 0.0));
    assert!(near(got, (1.5, 3.5)), "{got:?}");
}

#[test]
fn scale_translate3d() {
    // The cube is scaled to a half size of 2, mirrored, and the ball to a radius of 0.5.
    let (ball, cube) = (Ball::new(1.0), Box3d::cube(1.0));
    let a = ScaleTranslate3d::new(Vec3::new(-5.0, 0.0, 0.0), 0.5);
    let b = ScaleTranslate3d::new(Vec3::ZERO, -2.0);
    let got = ball.at(&a).toi_and_exit(&cube.at(&b), Vec3::X);
    assert!(near(got, (2.5, 7.5)), "{got:?}");
}

#[test]
fn mixed_transformations() {
    // A point placed by a `Vec3` against a cube turned 45° about z by a `Transform3d`: its
    // edge is at x = -√2.
    let cube = Box3d::cube(1.0);
    let a = Vec3::new(-5.0, 0.0, 0.0);
    let b =
        Transform3d::from_rotation(auburn3d::Quat::from_rotation_z(std::f32::consts::FRAC_PI_4));
    let s = std::f32::consts::SQRT_2;
    let got = Point.at(&a).toi_and_exit(&cube.at(&b), Vec3::X);
    assert!(near(got, (5.0 - s, 5.0 + s)), "{got:?}");
    let got = cube.at(&b).toi_and_exit(&Point.at(&a), Vec3::NEG_X);
    assert!(near(got, (5.0 - s, 5.0 + s)), "{got:?}");
}

#[cfg(feature = "bevy")]
#[test]
fn bevy_transform_stretches_a_ball() {
    // A unit ball stretched to an ellipsoid with half axes 2, 1 and 1.
    use bevy::prelude::Transform;
    let ball = Ball::new(1.0);
    let tr = Transform::from_scale(Vec3::new(2.0, 1.0, 1.0));
    let got = Point
        .at(&Vec3::new(-5.0, 0.0, 0.0))
        .toi_and_exit(&ball.at(&tr), Vec3::X);
    assert!(near(got, (3.0, 7.0)), "{got:?}");
    let got = Point
        .at(&Vec3::new(0.0, -5.0, 0.0))
        .toi_and_exit(&ball.at(&tr), Vec3::Y);
    assert!(near(got, (4.0, 6.0)), "{got:?}");
}

/// A shape of the user's own, with only a support function.
struct Octahedron;

impl Shape for Octahedron {
    fn support(&self, dir: Vec3) -> Vec3 {
        let a = dir.abs();
        if a.x >= a.y && a.x >= a.z {
            Vec3::new(dir.x.signum(), 0.0, 0.0)
        } else if a.y >= a.z {
            Vec3::new(0.0, dir.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, dir.z.signum())
        }
    }
}

#[test]
fn a_shape_with_only_a_support_function() {
    let (a, b) = (Vec3::new(-5.0, 0.0, 0.0), Vec3::ZERO);
    let got = Octahedron
        .at(&a)
        .toi_and_exit(&Box3d::cube(1.0).at(&b), Vec3::X);
    assert!(near(got, (3.0, 7.0)), "{got:?}");
    let got = Ball::new(1.0)
        .at(&b)
        .toi_and_exit(&Octahedron.at(&a), Vec3::NEG_X);
    assert!(near(got, (3.0, 7.0)), "{got:?}");
}

/// A ball against a box, through a face, an edge or a corner. Its centre touches the box
/// rounded by its radius, whose edges are cylinders and whose corners are balls. Each case is
/// checked both ways round, and turned, for `toi` and for `toi_and_exit`, whose exit is when a
/// ball cast back from past the box first touches it.
mod ball_box {
    use super::*;
    use auburn3d::Quat;

    /// `toi` of a ball of `radius` at `p`, moving at `vel`, against a box of half size `half`
    /// at the origin, is `want`, and `toi_and_exit` enters then and leaves as the time
    /// reversed has it: also with the box moving, and with both turned. Gives
    /// `toi_and_exit`'s answer.
    #[track_caller]
    fn check(radius: f32, p: Vec3, half: Vec3, vel: Vec3, want: f32) -> (f32, f32) {
        let (ball, cube) = (Ball::new(radius), Box3d::new(half));
        let close = |got: Option<f32>| got.is_some_and(|t| (t - want).abs() < 1e-4);
        let got = ball.at(&p).toi(&cube.at(&Vec3::ZERO), vel);
        assert!(close(got), "toi {got:?}, want {want}");
        let got = cube.at(&Vec3::ZERO).toi(&ball.at(&p), -vel);
        assert!(close(got), "toi with the box moving {got:?}, want {want}");
        let rot = Quat::from_axis_angle(Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7);
        let at = Vec3::new(3.0, -1.0, 2.0);
        let turned = |pos: Vec3| Transform3d {
            translation: at + rot * pos,
            rotation: rot,
            scale: 1.0,
        };
        let got = ball
            .at(&turned(p))
            .toi(&cube.at(&turned(Vec3::ZERO)), rot * vel);
        assert!(close(got), "toi turned {got:?}, want {want}");

        // Cast back from well past the box, it first touches it when it last did going forward.
        let past = 100.0;
        let back = ball.at(&(p + vel * past)).toi(&cube.at(&Vec3::ZERO), -vel);
        let exit = past - back.expect("it touches the box on its way back");
        let span = |got: Option<(f32, f32)>| {
            got.is_some_and(|(entry, out)| (entry - want).abs() < 1e-4 && (out - exit).abs() < 1e-4)
        };
        let got = ball.at(&p).toi_and_exit(&cube.at(&Vec3::ZERO), vel);
        assert!(span(got), "toi_and_exit {got:?}, want ({want}, {exit})");
        let moving_box = cube.at(&Vec3::ZERO).toi_and_exit(&ball.at(&p), -vel);
        assert!(
            span(moving_box),
            "toi_and_exit with the box moving {moving_box:?}, want ({want}, {exit})"
        );
        let turned = ball
            .at(&turned(p))
            .toi_and_exit(&cube.at(&turned(Vec3::ZERO)), rot * vel);
        assert!(
            span(turned),
            "toi_and_exit turned {turned:?}, want ({want}, {exit})"
        );
        got.unwrap()
    }

    #[test]
    fn through_a_face() {
        let (p, vel) = (Vec3::new(-5.0, 0.3, -0.2), Vec3::X);
        let (_, exit) = check(1.0, p, Vec3::ONE, vel, 3.0);
        assert!((exit - 7.0).abs() < 1e-4, "{exit}");
    }

    #[test]
    fn through_an_edge() {
        // The centre touches the cylinder around the edge at x = y = -1 when it is 1 from it,
        // and leaves the one around the edge at x = y = 1 the same way.
        let (p, vel) = (Vec3::new(-5.0, -5.0, 0.5), Vec3::new(1.0, 1.0, 0.0));
        let s = std::f32::consts::FRAC_1_SQRT_2;
        let (_, exit) = check(1.0, p, Vec3::ONE, vel, 4.0 - s);
        assert!((exit - (6.0 + s)).abs() < 1e-4, "{exit}");
    }

    #[test]
    fn through_a_corner() {
        let (p, vel) = (Vec3::splat(-5.0), Vec3::ONE);
        let s = 1.0 / 3.0_f32.sqrt();
        let (_, exit) = check(1.0, p, Vec3::ONE, vel, 4.0 - s);
        assert!((exit - (6.0 + s)).abs() < 1e-4, "{exit}");
    }

    #[test]
    fn from_inside_out_over_an_edge() {
        // Half a radius above the top face, the centre leaves the cylinder around the edge at
        // x = y = 1 where (x - 1)² + 0.5² = 1.
        let (p, vel) = (Vec3::new(0.5, 1.5, 0.0), Vec3::X);
        let (_, exit) = check(1.0, p, Vec3::ONE, vel, 0.0);
        assert!((exit - (0.5 + 0.75_f32.sqrt())).abs() < 1e-4, "{exit}");
    }

    #[test]
    fn from_a_corner_past_a_face_to_another_corner() {
        // In the ball at the corner (1, 1, 1) at first, the centre goes on in front of the face
        // at x = 1, and leaves through the ball at the corner (1, -1, -1).
        let (p, vel) = (Vec3::splat(1.5), Vec3::new(0.1, -1.0, -1.0));
        let (_, exit) = check(1.0, p, Vec3::ONE, vel, 0.0);
        // Where (0.75 + 0.1 u)² + 2 u² = 1, with u = t - 2.5.
        let u = (-0.15 + (0.15_f32 * 0.15 + 4.0 * 2.01 * 0.4375).sqrt()) / (2.0 * 2.01);
        assert!((exit - (2.5 + u)).abs() < 1e-4, "{exit}");
    }

    #[test]
    fn along_an_edge_to_its_far_end() {
        // Beside the edge at x = y = 1 of a box 0.2 thick along z, and moving down it, the
        // centre reaches the cylinder around the edge only below the box, so it first touches
        // the ball at the edge's lower end, (1, 1, -0.1): where (1 - t)² + 0.5² + (0.15 - 2t)²
        // = 1, at t = (2.6 - √1.31) / 10.
        let (p, vel) = (Vec3::new(2.0, 1.5, 0.05), Vec3::new(-1.0, 0.0, -2.0));
        let half = Vec3::new(1.0, 1.0, 0.1);
        check(1.0, p, half, vel, (2.6 - 1.31_f32.sqrt()) / 10.0);
    }

    #[test]
    fn by_a_corner_to_the_far_end_of_an_edge() {
        // Past the corner (0.1, 1, 1) of a box 0.2 thick along x, the centre crosses it without
        // touching, and first touches the ball at the far end of the edge along x, (-0.1, 1, 1):
        // where (1.2 - t)² + 2 (u - 0.2 t)² = 1, with u the start's distance from the edge
        // along y and z.
        let u = std::f32::consts::FRAC_1_SQRT_2 + 0.242;
        let (p, vel) = (
            Vec3::new(1.1, 1.0 + u, 1.0 + u),
            Vec3::new(-1.0, -0.2, -0.2),
        );
        let half = Vec3::new(0.1, 1.0, 1.0);
        // The smaller root of 1.08 t² - (2.4 + 0.8 u) t + 1.44 + 2 u² - 1.
        let (a, b, c) = (1.08_f32, -(2.4 + 0.8 * u), 0.44 + 2.0 * u * u);
        let want = (-b - (b * b - 4.0 * a * c).sqrt()) / (2.0 * a);
        assert!((1.2..1.3).contains(&want), "{want}");
        check(1.0, p, half, vel, want);
    }

    #[test]
    fn by_a_corner_to_the_middle_of_an_edge() {
        // Past the corner (1, 1, 1), the centre touches the cylinder around the edge along x
        // where it is 1/√2 from the edge along both y and z, at x = 0.14.
        let (p, vel) = (Vec3::new(2.0, 1.8, 1.8), Vec3::new(-1.0, -0.05, -0.05));
        let want = (0.8 - std::f32::consts::FRAC_1_SQRT_2) / 0.05;
        check(1.0, p, Vec3::ONE, vel, want);
    }

    #[test]
    fn at_rest() {
        let (ball, cube) = (Ball::new(1.0), Box3d::cube(1.0));
        let z = Vec3::ZERO;
        // Beside an edge, nearer than the widened box's side but further than the radius.
        let apart = Vec3::new(1.8, 1.8, 0.0);
        assert_eq!(ball.at(&apart).toi(&cube.at(&z), z), None);
        assert_eq!(
            ball.at(&Vec3::new(1.7, 1.7, 0.0)).toi(&cube.at(&z), z),
            Some(0.0)
        );
        // Moving away from the edge.
        assert_eq!(ball.at(&apart).toi(&cube.at(&z), Vec3::ONE), None);
    }
}
