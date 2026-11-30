use auburn3d::Quat;
use auburn3d::prelude::*;
use std::fmt::Debug;

const POINTS: [Vec3; 12] = [
    Vec3::ZERO,
    Vec3::X,
    Vec3::Y,
    Vec3::Z,
    Vec3::ONE,
    Vec3::NEG_X,
    Vec3::NEG_Y,
    Vec3::NEG_Z,
    Vec3::new(1.0, 2.0, 3.0),
    Vec3::new(-1.0, -2.0, -3.0),
    Vec3::new(0.5, 0.5, 0.5),
    Vec3::new(-0.5, -0.5, -0.5),
];

fn close(got: Vec3, want: Vec3) -> bool {
    (got - want).length() < 1e-5 * (1.0 + want.length())
}

/// What the queries call: `apply_to_origin` is `apply` at the origin, and `support_direction`
/// is the transpose of the linear part, so `support_direction(d) · p` equals
/// `d · (apply(p) - apply_to_origin())`.
fn test_transformation<T: Transformation3d + Debug>(t: &T) {
    assert_eq!(t.apply_to_origin(), t.apply(Vec3::ZERO), "{t:?}");

    let samples = [
        Vec3::X,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::new(1.0, 2.0, 3.0),
        Vec3::new(-0.5, 0.25, -2.0),
        Vec3::new(3.0, -4.0, 0.5),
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
fn test_inverse<T: Transformation3d + Debug>(t: &T, inverse: impl Fn(&T) -> T) {
    let back = inverse(t);
    let again = inverse(&back);
    for p in POINTS {
        assert!(close(back.apply(t.apply(p)), p), "{t:?}, {p}: {back:?}");
        assert!(close(t.apply(back.apply(p)), p), "{t:?}, {p}: {back:?}");
        assert!(close(again.apply(p), t.apply(p)), "{t:?}, {p}: {again:?}");
    }
}

/// A type's own `compose` applies `b`, then `a`.
fn test_compose<T: Transformation3d + Debug>(ts: &[T], compose: impl Fn(&T, &T) -> T) {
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
fn vec3() {
    let transformations = [
        Vec3::ZERO,
        Vec3::X,
        Vec3::Y,
        Vec3::Z,
        Vec3::ONE,
        Vec3::NEG_X,
        Vec3::NEG_Y,
        Vec3::NEG_Z,
        Vec3::new(5.0, -7.0, 2.0),
    ];

    for t in &transformations {
        test_transformation(t);
    }
}

#[test]
fn scale_translate3d() {
    let transformations = [
        ScaleTranslate3d::IDENTITY,
        ScaleTranslate3d::from_scale(1.0),
        ScaleTranslate3d::from_scale(2.0),
        ScaleTranslate3d::from_scale(-0.5),
        ScaleTranslate3d::from_translation(Vec3::ONE),
        ScaleTranslate3d::from_translation(Vec3::new(2.0, 3.0, 4.0)),
        ScaleTranslate3d::new(Vec3::ONE, 1.0),
        ScaleTranslate3d::new(Vec3::new(2.0, 3.0, 4.0), 4.0),
    ];

    for t in &transformations {
        test_transformation(t);
        test_inverse(t, ScaleTranslate3d::inverse);
    }
    test_compose(&transformations, ScaleTranslate3d::compose);
}

#[test]
fn transform3d() {
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    let transformations = [
        Transform3d::IDENTITY,
        Transform3d::from_translation(Vec3::ONE),
        Transform3d::from_translation(Vec3::new(2.0, 3.0, 4.0)),
        Transform3d::from_rotation(Quat::from_rotation_x(0.5)),
        Transform3d::from_rotation(Quat::from_rotation_y(0.5)),
        Transform3d::from_rotation(Quat::from_rotation_z(0.5)),
        Transform3d::from_scale(2.0),
        Transform3d::from_scale(-0.5),
        Transform3d::from_rotation(Quat::from_axis_angle(axis, 0.7))
            .with_translation(Vec3::new(5.0, -7.0, 2.0))
            .with_scale(3.0),
    ];

    for t in &transformations {
        test_transformation(t);
        test_inverse(t, Transform3d::inverse);
    }
    test_compose(&transformations, Transform3d::compose);
}

/// Unlike the other types, bevy's `Transform` can scale each axis differently.
#[cfg(feature = "bevy")]
#[test]
fn bevy_transform() {
    use bevy::prelude::Transform;
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    let transformations = [
        Transform::IDENTITY,
        Transform::from_xyz(5.0, -7.0, 2.0),
        Transform::from_rotation(Quat::from_axis_angle(axis, 0.7))
            .with_scale(Vec3::new(1.0, 4.0, 0.5)),
        Transform::from_scale(Vec3::new(-1.0, 1.0, 1.0)),
    ];

    for t in &transformations {
        test_transformation(t);
    }
}
