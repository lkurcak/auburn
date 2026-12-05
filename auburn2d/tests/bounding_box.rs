//! A collider's bounding box: exact for each built-in shape, under each transformation, and
//! through the support function for a shape or a transformation of the game's own. The
//! randomized suite checks the built-in shapes against an exact one, in `f64`.

use auburn2d::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6};

/// Whether two boxes are the same, within rounding.
fn near((min, max): (Vec2, Vec2), (want_min, want_max): (Vec2, Vec2)) -> bool {
    (min - want_min).abs().max_element() < 1e-5 && (max - want_max).abs().max_element() < 1e-5
}

#[test]
fn a_point_a_ball_and_a_box_at_a_position() {
    let at = Vec2::new(3.0, -2.0);
    assert_eq!(Point.at(&at).bounding_box(), (at, at));
    let ball = Ball::new(1.5).at(&at).bounding_box();
    assert_eq!(ball, (Vec2::new(1.5, -3.5), Vec2::new(4.5, -0.5)));
    let rect = Box2d::new(Vec2::new(1.0, 0.5)).at(&at).bounding_box();
    assert_eq!(rect, (Vec2::new(2.0, -2.5), Vec2::new(4.0, -1.5)));
}

#[test]
fn a_segment_a_polygon_and_a_capsule() {
    let at = Vec2::ONE;
    let wall = Segment::new(Vec2::new(2.0, -1.0), Vec2::new(-1.0, 3.0));
    assert_eq!(
        wall.at(&at).bounding_box(),
        (Vec2::new(0.0, 0.0), Vec2::new(3.0, 4.0))
    );
    let triangle = Poly2d::new([Vec2::ZERO, Vec2::new(2.0, 0.0), Vec2::new(0.0, 1.0)]);
    assert_eq!(
        triangle.at(&at).bounding_box(),
        (Vec2::new(1.0, 1.0), Vec2::new(3.0, 2.0))
    );
    let capsule = Capsule::new(Vec2::new(-1.0, 0.0), Vec2::new(1.0, 2.0), 0.5);
    assert_eq!(
        capsule.at(&at).bounding_box(),
        (Vec2::new(-0.5, 0.5), Vec2::new(2.5, 3.5))
    );
}

#[test]
fn turned_and_scaled() {
    // A box of half size (2, 1), scaled by 2 and turned by 30°, at (1, 1): each half side
    // reaches as far as its turned length along each axis.
    let t = Transform2d::from_translation(Vec2::ONE)
        .with_angle(FRAC_PI_6)
        .with_scale(2.0);
    let (cos, sin) = (FRAC_PI_6.cos(), FRAC_PI_6.sin());
    let reach = Vec2::new(4.0 * cos + 2.0 * sin, 4.0 * sin + 2.0 * cos);
    let got = Box2d::new(Vec2::new(2.0, 1.0)).at(&t).bounding_box();
    assert!(near(got, (Vec2::ONE - reach, Vec2::ONE + reach)), "{got:?}");

    // A ball, turned, is the same ball.
    let got = Ball::new(1.0).at(&t).bounding_box();
    assert!(near(got, (Vec2::splat(-1.0), Vec2::splat(3.0))), "{got:?}");

    // A capsule along x, turned by a quarter turn, stands up.
    let lying = Capsule::new(Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), 0.5);
    let got = lying.at(&Transform2d::from_angle(FRAC_PI_2)).bounding_box();
    assert!(
        near(got, (Vec2::new(-0.5, -1.5), Vec2::new(0.5, 1.5))),
        "{got:?}"
    );

    // Mirrored, a segment's ends swap.
    let mirrored = ScaleTranslate2d::new(Vec2::ZERO, -2.0);
    let got = Segment::new(Vec2::new(1.0, 0.0), Vec2::new(2.0, 1.0))
        .at(&mirrored)
        .bounding_box();
    assert_eq!(got, (Vec2::new(-4.0, -2.0), Vec2::new(-2.0, 0.0)));
    let got = Box2d::new(Vec2::new(2.0, 1.0)).at(&mirrored).bounding_box();
    assert_eq!(got, (Vec2::new(-4.0, -2.0), Vec2::new(4.0, 2.0)));
}

#[test]
fn shape2d_as_the_shape_it_holds() {
    let at = Transform2d::from_translation(Vec2::new(1.0, -1.0)).with_angle(0.3);
    let shapes = [
        Shape2d::point(),
        Shape2d::ball(1.0),
        Shape2d::box2d(Vec2::new(1.0, 2.0)),
        Shape2d::segment(Vec2::ZERO, Vec2::ONE),
        Shape2d::capsule(Vec2::ZERO, Vec2::ONE, 0.5),
    ];
    let own = [
        Point.at(&at).bounding_box(),
        Ball::new(1.0).at(&at).bounding_box(),
        Box2d::new(Vec2::new(1.0, 2.0)).at(&at).bounding_box(),
        Segment::new(Vec2::ZERO, Vec2::ONE).at(&at).bounding_box(),
        Capsule::new(Vec2::ZERO, Vec2::ONE, 0.5)
            .at(&at)
            .bounding_box(),
    ];
    for (shape, own) in shapes.iter().zip(own) {
        assert_eq!(shape.at(&at).bounding_box(), own, "{shape:?}");
    }
}

/// A shape of the game's own, with only a support function: a square turned by 45°.
struct Diamond;

impl Shape for Diamond {
    fn support(&self, dir: Vec2) -> Vec2 {
        if dir.x.abs() >= dir.y.abs() {
            Vec2::new(dir.x.signum(), 0.0)
        } else {
            Vec2::new(0.0, dir.y.signum())
        }
    }
}

#[test]
fn a_shape_with_only_a_support_function() {
    let got = Diamond.at(&Vec2::new(1.0, 2.0)).bounding_box();
    assert_eq!(got, (Vec2::new(0.0, 1.0), Vec2::new(2.0, 3.0)));
    // Turned back by 45°, it is a square of half size √2/2.
    let got = Diamond
        .at(&Transform2d::from_angle(FRAC_PI_4))
        .bounding_box();
    let reach = Vec2::splat(0.5f32.sqrt());
    assert!(near(got, (-reach, reach)), "{got:?}");
}

/// A transformation of the game's own, which shears along x: `(x + y, y)`. It has no
/// `rotation_and_scale`.
struct Shear;

impl Transformation2d for Shear {
    fn apply_to_origin(&self) -> Vec2 {
        Vec2::ZERO
    }
    fn apply(&self, p: Vec2) -> Vec2 {
        Vec2::new(p.x + p.y, p.y)
    }
    fn support_direction(&self, dir: Vec2) -> Vec2 {
        Vec2::new(dir.x, dir.x + dir.y)
    }
}

#[test]
fn a_transformation_of_the_games_own() {
    // The box's corner (1, 1) goes to (2, 1).
    let got = Box2d::square(1.0).at(&Shear).bounding_box();
    assert_eq!(got, (Vec2::new(-2.0, -1.0), Vec2::new(2.0, 1.0)));
    // The ball is an ellipse, which reaches along x as far as the length of the shear's first
    // row, (1, 1).
    let got = Ball::new(1.0).at(&Shear).bounding_box();
    let reach = Vec2::new(2f32.sqrt(), 1.0);
    assert!(near(got, (-reach, reach)), "{got:?}");
    // Segments and polygons take their vertices where it puts them.
    let got = Segment::new(Vec2::ZERO, Vec2::Y).at(&Shear).bounding_box();
    assert_eq!(got, (Vec2::ZERO, Vec2::ONE));
    let got = Capsule::new(Vec2::ZERO, Vec2::Y, 1.0)
        .at(&Shear)
        .bounding_box();
    assert!(near(got, (-reach, Vec2::ONE + reach)), "{got:?}");
}

/// A bevy `Transform` can stretch a ball into an ellipse, whose box reaches as far as its rim.
#[cfg(feature = "bevy")]
#[test]
fn a_stretched_ball() {
    use bevy::prelude::{Quat, Transform, Vec3};

    let wide = Transform::from_scale(Vec3::new(2.0, 1.0, 1.0));
    let got = Ball::new(1.0).at(&wide).bounding_box();
    assert_eq!(got, (Vec2::new(-2.0, -1.0), Vec2::new(2.0, 1.0)));

    // Turned by a quarter turn, it stands up.
    let tall = wide.with_rotation(Quat::from_rotation_z(FRAC_PI_2));
    let got = Ball::new(1.0).at(&tall).bounding_box();
    assert!(
        near(got, (Vec2::new(-1.0, -2.0), Vec2::new(1.0, 2.0))),
        "{got:?}"
    );

    // Turned by 45°, it reaches √(2² + 1²)/√2 along both.
    let leaning = wide.with_rotation(Quat::from_rotation_z(FRAC_PI_4));
    let got = Ball::new(1.0).at(&leaning).bounding_box();
    let reach = Vec2::splat(2.5f32.sqrt());
    assert!(near(got, (-reach, reach)), "{got:?}");

    // As its support function has it.
    let support = |dir: Vec2| Ball::new(1.0).at(&leaning).support(dir);
    let by_support = (
        Vec2::new(support(Vec2::NEG_X).x, support(Vec2::NEG_Y).y),
        Vec2::new(support(Vec2::X).x, support(Vec2::Y).y),
    );
    assert!(near(got, by_support), "{got:?}, {by_support:?}");

    // A capsule's ends, widened by the ellipse.
    let capsule = Capsule::new(Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), 1.0);
    let got = capsule.at(&tall).bounding_box();
    assert!(
        near(got, (Vec2::new(-1.0, -4.0), Vec2::new(1.0, 4.0))),
        "{got:?}"
    );
}
