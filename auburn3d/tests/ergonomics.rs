use auburn3d::Vec3;
use auburn3d::shape::ball::Ball;
use auburn3d::shape::box3d::Box3d;
use auburn3d::shape::point::Point;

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
}

/// 3D's shapes had no `Default`, which 2D's have.
#[test]
fn shapes_default() {
    fn has_default<T: Default>() {}
    has_default::<Point>();
    assert_eq!(Ball::default().radius, 0.0);
    assert_eq!(Box3d::default().half_size, Vec3::ZERO);
}
