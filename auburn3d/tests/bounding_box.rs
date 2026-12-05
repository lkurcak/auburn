//! A collider's bounding box: exact for each built-in shape, under each transformation, and
//! through the support function for a shape or a transformation of the game's own. The
//! randomized suite checks the built-in shapes against an exact one, in `f64`.

use auburn3d::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6};

/// Whether two boxes are the same, within rounding.
fn near((min, max): (Vec3, Vec3), (want_min, want_max): (Vec3, Vec3)) -> bool {
    (min - want_min).abs().max_element() < 1e-5 && (max - want_max).abs().max_element() < 1e-5
}

#[test]
fn a_point_a_ball_and_a_box_at_a_position() {
    let at = Vec3::new(3.0, -2.0, 1.0);
    assert_eq!(Point.at(&at).bounding_box(), (at, at));
    let ball = Ball::new(1.5).at(&at).bounding_box();
    assert_eq!(
        ball,
        (Vec3::new(1.5, -3.5, -0.5), Vec3::new(4.5, -0.5, 2.5))
    );
    let cuboid = Box3d::new(Vec3::new(1.0, 0.5, 2.0)).at(&at).bounding_box();
    assert_eq!(
        cuboid,
        (Vec3::new(2.0, -2.5, -1.0), Vec3::new(4.0, -1.5, 3.0))
    );
}

#[test]
fn a_segment_and_a_capsule() {
    let at = Vec3::ONE;
    let beam = Segment::new(Vec3::new(2.0, -1.0, 0.0), Vec3::new(-1.0, 3.0, 1.0));
    assert_eq!(
        beam.at(&at).bounding_box(),
        (Vec3::new(0.0, 0.0, 1.0), Vec3::new(3.0, 4.0, 2.0))
    );
    let capsule = Capsule::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 0.0), 0.5);
    assert_eq!(
        capsule.at(&at).bounding_box(),
        (Vec3::new(-0.5, 0.5, 0.5), Vec3::new(2.5, 3.5, 1.5))
    );
}

#[test]
fn a_polyhedron() {
    let at = Vec3::ONE;
    let tetrahedron = Poly3d::new([
        Vec3::ZERO,
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, -3.0),
    ]);
    assert_eq!(
        tetrahedron.at(&at).bounding_box(),
        (Vec3::new(1.0, 1.0, -2.0), Vec3::new(3.0, 2.0, 1.0))
    );
    // A box's corners, turned and scaled, reach as far as the box.
    let t = Transform3d::from_translation(Vec3::ONE)
        .with_rotation(Quat::from_axis_angle(
            Vec3::new(1.0, -2.0, 3.0).normalize(),
            1.1,
        ))
        .with_scale(2.0);
    let cuboid = Box3d::new(Vec3::new(2.0, 1.0, 3.0));
    let got = Poly3d::from(cuboid).at(&t).bounding_box();
    let want = cuboid.at(&t).bounding_box();
    assert!(near(got, want), "{got:?}, want {want:?}");
}

#[test]
fn turned_and_scaled() {
    // A box of half size (2, 1, 3), scaled by 2 and turned by 30° about z, at (1, 1, 1): each
    // half side reaches as far as its turned length along each axis.
    let t = Transform3d::from_translation(Vec3::ONE)
        .with_rotation(Quat::from_rotation_z(FRAC_PI_6))
        .with_scale(2.0);
    let (cos, sin) = (FRAC_PI_6.cos(), FRAC_PI_6.sin());
    let reach = Vec3::new(4.0 * cos + 2.0 * sin, 4.0 * sin + 2.0 * cos, 6.0);
    let got = Box3d::new(Vec3::new(2.0, 1.0, 3.0)).at(&t).bounding_box();
    assert!(near(got, (Vec3::ONE - reach, Vec3::ONE + reach)), "{got:?}");

    // A ball, turned, is the same ball.
    let got = Ball::new(1.0).at(&t).bounding_box();
    assert!(near(got, (Vec3::splat(-1.0), Vec3::splat(3.0))), "{got:?}");

    // A capsule along x, turned by a quarter turn about z, stands up.
    let lying = Capsule::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.5);
    let up = Transform3d::from_rotation(Quat::from_rotation_z(FRAC_PI_2));
    let got = lying.at(&up).bounding_box();
    let want = (Vec3::new(-0.5, -1.5, -0.5), Vec3::new(0.5, 1.5, 0.5));
    assert!(near(got, want), "{got:?}");

    // Mirrored, a segment's ends swap.
    let mirrored = ScaleTranslate3d::new(Vec3::ZERO, -2.0);
    let got = Segment::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 1.0, -1.0))
        .at(&mirrored)
        .bounding_box();
    assert_eq!(got, (Vec3::new(-4.0, -2.0, 0.0), Vec3::new(-2.0, 0.0, 2.0)));
    let got = Box3d::new(Vec3::new(2.0, 1.0, 3.0))
        .at(&mirrored)
        .bounding_box();
    assert_eq!(got, (Vec3::new(-4.0, -2.0, -6.0), Vec3::new(4.0, 2.0, 6.0)));
}

/// A shape of the game's own, with only a support function: a cube's corners' octahedron.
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
    let got = Octahedron.at(&Vec3::new(1.0, 2.0, 3.0)).bounding_box();
    assert_eq!(got, (Vec3::new(0.0, 1.0, 2.0), Vec3::new(2.0, 3.0, 4.0)));
    // Turned by 45° about z, its corners on x and y reach √2/2 along both.
    let turned = Transform3d::from_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let got = Octahedron.at(&turned).bounding_box();
    let reach = Vec3::new(0.5f32.sqrt(), 0.5f32.sqrt(), 1.0);
    assert!(near(got, (-reach, reach)), "{got:?}");
}

/// A transformation of the game's own, which shears along x: `(x + y, y, z)`. It has no
/// `rotation_and_scale`.
struct Shear;

impl Transformation3d for Shear {
    fn apply_to_origin(&self) -> Vec3 {
        Vec3::ZERO
    }
    fn apply(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.x + p.y, p.y, p.z)
    }
    fn support_direction(&self, dir: Vec3) -> Vec3 {
        Vec3::new(dir.x, dir.x + dir.y, dir.z)
    }
}

#[test]
fn a_transformation_of_the_games_own() {
    // The cube's corner (1, 1, 1) goes to (2, 1, 1).
    let got = Box3d::cube(1.0).at(&Shear).bounding_box();
    assert_eq!(got, (Vec3::new(-2.0, -1.0, -1.0), Vec3::new(2.0, 1.0, 1.0)));
    // The ball is an ellipsoid, which reaches along x as far as the length of the shear's first
    // row, (1, 1, 0).
    let got = Ball::new(1.0).at(&Shear).bounding_box();
    let reach = Vec3::new(2f32.sqrt(), 1.0, 1.0);
    assert!(near(got, (-reach, reach)), "{got:?}");
    // A segment takes its ends where it puts them.
    let got = Segment::new(Vec3::ZERO, Vec3::Y).at(&Shear).bounding_box();
    assert_eq!(got, (Vec3::ZERO, Vec3::new(1.0, 1.0, 0.0)));
    let got = Capsule::new(Vec3::ZERO, Vec3::Y, 1.0)
        .at(&Shear)
        .bounding_box();
    assert!(
        near(got, (-reach, Vec3::new(1.0, 1.0, 0.0) + reach)),
        "{got:?}"
    );
}

/// A bevy `Transform` can stretch a ball into an ellipsoid, whose box reaches as far as its
/// surface.
#[cfg(feature = "bevy")]
#[test]
fn a_stretched_ball() {
    use bevy::math::EulerRot;
    use bevy::prelude::Transform;

    let wide = Transform::from_scale(Vec3::new(2.0, 1.0, 0.5));
    let got = Ball::new(1.0).at(&wide).bounding_box();
    assert_eq!(got, (Vec3::new(-2.0, -1.0, -0.5), Vec3::new(2.0, 1.0, 0.5)));

    // Turned by a quarter turn about z, it stands up.
    let tall = wide.with_rotation(Quat::from_rotation_z(FRAC_PI_2));
    let got = Ball::new(1.0).at(&tall).bounding_box();
    let want = (Vec3::new(-1.0, -2.0, -0.5), Vec3::new(1.0, 2.0, 0.5));
    assert!(near(got, want), "{got:?}");

    // Turned by 45° about z, it reaches √(2² + 1²)/√2 along x and y.
    let leaning = wide.with_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let got = Ball::new(1.0).at(&leaning).bounding_box();
    let reach = Vec3::new(2.5f32.sqrt(), 2.5f32.sqrt(), 0.5);
    assert!(near(got, (-reach, reach)), "{got:?}");

    // As its support function has it, turned any way.
    let turned = wide.with_rotation(Quat::from_euler(EulerRot::XYZ, 0.3, -0.7, 1.1));
    let got = Ball::new(1.0).at(&turned).bounding_box();
    let support = |dir: Vec3| Ball::new(1.0).at(&turned).support(dir);
    let by_support = (
        Vec3::new(
            support(Vec3::NEG_X).x,
            support(Vec3::NEG_Y).y,
            support(Vec3::NEG_Z).z,
        ),
        Vec3::new(support(Vec3::X).x, support(Vec3::Y).y, support(Vec3::Z).z),
    );
    assert!(near(got, by_support), "{got:?}, {by_support:?}");

    // A capsule's ends, widened by the ellipsoid.
    let capsule = Capsule::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 1.0);
    let got = capsule.at(&tall).bounding_box();
    let want = (Vec3::new(-1.0, -4.0, -0.5), Vec3::new(1.0, 4.0, 0.5));
    assert!(near(got, want), "{got:?}");
}
