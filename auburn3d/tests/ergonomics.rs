use auburn3d::Vec3;
use auburn3d::shape::Ball;
use auburn3d::shape::Box3d;
use auburn3d::shape::Point;
use auburn3d::shape::Poly3d;

#[test]
fn inherent_at_method() {
    let ball = Ball::new(1.0);
    let pos = Vec3::ZERO;
    let _collider = ball.at(&pos);

    let box3d = Box3d::cube(1.0);
    let _collider = box3d.at(&pos);

    let point = Point;
    let _collider = point.at(&pos);
}

#[test]
fn inherent_query_methods() {
    let ball1 = Ball::new(1.0);
    let pos1 = Vec3::ZERO;
    let c1 = ball1.at(&pos1);

    let ball2 = Ball::new(1.0);
    let pos2 = Vec3::new(0.5, 0.0, 0.0);
    let c2 = ball2.at(&pos2);

    assert!(c1.collides(&c2));

    let pen = c1.penetrates(&c2);
    assert!(pen.is_some());

    let ball3 = Ball::new(1.0);
    let pos3 = Vec3::new(10.0, 0.0, 0.0);
    let c3 = ball3.at(&pos3);

    let vel = Vec3::new(-1.0, 0.0, 0.0);
    let toi = c3.toi(&c1, vel);
    assert!(toi.is_some());
    assert!(toi.unwrap() > 0.0);
}

/// `volume` was `Shape`'s one required method, which no query called. It is the built-in
/// shapes' own now, and needs no trait.
#[test]
fn inherent_volume() {
    assert_eq!(Point.volume(), 0.0);
    assert_eq!(Box3d::new(Vec3::new(1.0, 2.0, 3.0)).volume(), 48.0);
    let pi = std::f32::consts::PI;
    assert!((Ball::new(1.0).volume() - 4.0 / 3.0 * pi).abs() < 1e-6);
    assert_eq!(Poly3d::from(Box3d::cube(1.0)).volume(), 8.0);
}

/// 3D's shapes had no `Default`, which 2D's have.
#[test]
fn shapes_default() {
    fn has_default<T: Default>() {}
    has_default::<Point>();
    assert_eq!(Ball::default().radius, 0.0);
    assert_eq!(Box3d::default().half_size, Vec3::ZERO);
    assert_eq!(Poly3d::default().vertices(), [Vec3::ZERO]);
}

/// `Poly3d::new` takes any list of points, as `Poly2d::new` does.
#[test]
fn poly3d_takes_any_list_of_points() {
    let corners = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z];
    let from_array = Poly3d::new(corners);
    let from_vec = Poly3d::new(corners.to_vec());
    let from_slice = Poly3d::new(&corners[..]);
    for poly in [from_array, from_vec, from_slice] {
        assert_eq!(poly.vertices(), corners);
        assert!((poly.volume() - 1.0 / 6.0).abs() < 1e-7);
    }
}

/// Each type has one path: the shapes in `shape`, and the transformations in `transformation`.
/// Their constructors are `const fn`, as 2D's are, so a collider can be in a `static`, and
/// `ScaleTranslate3d` has `with_scale` and `with_translation`, as `ScaleTranslate2d` has.
#[test]
fn a_collider_in_a_static() {
    use auburn3d::Quat;
    use auburn3d::prelude::Collider;
    use auburn3d::transformation::{ScaleTranslate3d, Transform3d};

    static BALL: Ball = Ball::new(1.0);
    static AT: Transform3d = Transform3d::from_rotation(Quat::IDENTITY)
        .with_translation(Vec3::new(3.0, 0.0, 0.0))
        .with_scale(2.0);
    static COLLIDER: Collider<Ball, Transform3d> = Collider::new(&BALL, &AT);
    static POINT_AT: ScaleTranslate3d =
        ScaleTranslate3d::from_scale(2.0).with_translation(Vec3::new(4.9, 0.0, 0.0));
    assert!(COLLIDER.collides(&Point.at(&POINT_AT)));
}

/// A game takes both preludes whole, so no name in auburn's is one of bevy's: two of a name are an error
/// wherever a game uses it. bevy has a `Cylinder`, for its meshes, so auburn's is `Cylinder3d`.
#[cfg(feature = "bevy")]
mod with_bevys_prelude {
    use auburn3d::prelude::*;
    use bevy::prelude::*;

    #[test]
    fn no_name_is_two_things() {
        fn named<S: Shape, T: Transformation3d>(_: Option<(CastHit, Slide, SlideHit, Touch)>) {}
        named::<Point, Vec3>(None);
        named::<Ball, Transform3d>(None);
        named::<Box3d, ScaleTranslate3d>(None);
        named::<Segment, Transform>(None);
        named::<Capsule, Vec3>(None);
        named::<Cylinder3d, Vec3>(None);
        named::<Poly3d, Vec3>(None);
        named::<Shape3d, Vec3>(None);
        // bevy's own, by the name it has there.
        let mesh = Cylinder::new(0.5, 2.0);
        let end = Vec3::Y * mesh.half_height;
        let barrel = Cylinder3d::new(-end, end, mesh.radius);
        let at = Transform::from_rotation(Quat::IDENTITY);
        let barrel: Collider<_, _> = barrel.at(&at);
        assert_eq!(barrel.bounding_box().1, Vec3::new(0.5, 1.0, 0.5));
    }
}
