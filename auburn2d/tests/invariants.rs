use auburn2d::prelude::*;
use std::fmt::Debug;

const POINTS: [Vec2; 14] = [
    Vec2::ZERO,
    Vec2::X,
    Vec2::Y,
    Vec2::ONE,
    Vec2::NEG_X,
    Vec2::NEG_Y,
    Vec2::new(1.0, 2.0),
    Vec2::new(-1.0, -2.0),
    Vec2::new(1.0, -2.0),
    Vec2::new(-1.0, 2.0),
    Vec2::new(0.5, 0.5),
    Vec2::new(-0.5, -0.5),
    Vec2::new(0.5, -0.5),
    Vec2::new(-0.5, 0.5),
];

fn close(got: Vec2, want: Vec2) -> bool {
    (got - want).length() < 1e-5 * (1.0 + want.length())
}

/// What the queries call: `apply_to_origin` is `apply` at the origin, and `support_direction`
/// is the transpose of the linear part, so `support_direction(d) · p` equals
/// `d · (apply(p) - apply_to_origin())`.
fn test_transformation<T: Transformation2d + Debug>(t: &T) {
    assert_eq!(t.apply_to_origin(), t.apply(Vec2::ZERO), "{t:?}");

    let samples = [
        Vec2::X,
        Vec2::NEG_Y,
        Vec2::new(1.0, 2.0),
        Vec2::new(-0.5, 0.25),
        Vec2::new(3.0, -4.0),
    ];
    for d in samples {
        for p in samples {
            let got = t.support_direction(d).dot(p);
            let want = d.dot(t.apply(p) - t.apply_to_origin());
            let tolerance = 1e-5 * (1.0 + want.abs());
            assert!(
                (got - want).abs() < tolerance,
                "{t:?}, {d}, {p}: {got} != {want}"
            );
        }
    }
}

/// A type's own `inverse` undoes it and is undone by it, and inverts back to it.
fn test_inverse<T: Transformation2d + Debug>(t: &T, inverse: impl Fn(&T) -> T) {
    let back = inverse(t);
    let again = inverse(&back);
    for p in POINTS {
        assert!(close(back.apply(t.apply(p)), p), "{t:?}, {p}: {back:?}");
        assert!(close(t.apply(back.apply(p)), p), "{t:?}, {p}: {back:?}");
        assert!(close(again.apply(p), t.apply(p)), "{t:?}, {p}: {again:?}");
    }
}

/// A type's own `compose` applies `b`, then `a`.
fn test_compose<T: Transformation2d + Debug>(ts: &[T], compose: impl Fn(&T, &T) -> T) {
    for a in ts {
        for b in ts {
            let ab = compose(a, b);
            for p in POINTS {
                assert!(
                    close(ab.apply(p), a.apply(b.apply(p))),
                    "{a:?} after {b:?}, {p}: {ab:?}"
                );
            }
        }
    }
}

#[test]
fn vec2() {
    let transformations = [
        Vec2::ZERO,
        Vec2::X,
        Vec2::Y,
        Vec2::ONE,
        Vec2::NEG_X,
        Vec2::NEG_Y,
        Vec2::new(5.0, -7.0),
    ];

    for t in &transformations {
        test_transformation(t);
    }
}

#[test]
fn scale_translate2d() {
    let transformations = [
        ScaleTranslate2d::IDENTITY,
        ScaleTranslate2d::from_scale(1.0),
        ScaleTranslate2d::from_scale(2.0),
        ScaleTranslate2d::from_scale(-0.5),
        ScaleTranslate2d::from_translation(Vec2::ONE),
        ScaleTranslate2d::from_translation(Vec2::new(2.0, 3.0)),
        ScaleTranslate2d::new(Vec2::ONE, 1.0),
        ScaleTranslate2d::new(Vec2::new(2.0, 3.0), 4.0),
    ];

    for t in &transformations {
        test_transformation(t);
        test_inverse(t, ScaleTranslate2d::inverse);
    }
    test_compose(&transformations, ScaleTranslate2d::compose);
}

#[test]
fn transform2d() {
    let transformations = [
        Transform2d::IDENTITY,
        Transform2d::from_translation(Vec2::new(2.0, 3.0)),
        Transform2d::from_angle(0.5),
        Transform2d::from_scale(2.0),
        Transform2d::from_scale(-0.5),
        Transform2d::from_translation(Vec2::new(5.0, -7.0))
            .with_angle(-2.0)
            .with_scale(3.0),
    ];

    for t in &transformations {
        test_transformation(t);
        test_inverse(t, Transform2d::inverse);
    }
    test_compose(&transformations, Transform2d::compose);
}

#[cfg(feature = "bevy")]
#[test]
fn bevy_transform() {
    use bevy::prelude::{Quat, Transform, Vec3};
    let transformations = [
        Transform::IDENTITY,
        Transform::from_xyz(5.0, -7.0, 3.0),
        Transform::from_rotation(Quat::from_rotation_z(0.5)).with_scale(Vec3::splat(2.0)),
        Transform::from_rotation(Quat::from_rotation_z(0.7)).with_scale(Vec3::new(-2.0, 1.0, 3.0)),
    ];

    for t in &transformations {
        test_transformation(t);
    }
}
