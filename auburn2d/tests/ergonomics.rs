use auburn2d::Vec2;
use auburn2d::shape::ball::Ball;
use auburn2d::shape::box2d::Box2d;
use auburn2d::shape::point::Point;
use auburn2d::shape::poly2d::Poly2d;
use auburn2d::shape::shape2d::Shape2d;

// NOTE: We are intentionally NOT importing any traits here.
// No `use auburn2d::prelude::*;`
// No `use auburn2d::shape::Shape;`

#[test]
fn inherent_at_method() {
    let ball = Ball::new(1.0);
    let pos = Vec2::ZERO;
    // This should compile if `Ball` has an inherent `at` method
    let _collider = ball.at(&pos);

    let box2d = Box2d::square(1.0);
    // This should compile if `Box2d` has an inherent `at` method
    let _collider = box2d.at(&pos);

    let point = Point;
    // This should compile if `Point` has an inherent `at` method
    let _collider = point.at(&pos);

    let shape2d = Shape2d::ball(1.0);
    // This should compile if `Shape2d` has an inherent `at` method
    let _collider = shape2d.at(&pos);
}

#[test]
fn inherent_query_methods() {
    let ball1 = Ball::new(1.0);
    let pos1 = Vec2::ZERO;
    let c1 = ball1.at(&pos1);

    let ball2 = Ball::new(1.0);
    let pos2 = Vec2::new(0.5, 0.0); // overlapping
    let c2 = ball2.at(&pos2);

    // Test `collides` inherent method
    assert!(c1.collides(&c2));

    // Test `penetrates` inherent method
    let pen = c1.penetrates(&c2);
    assert!(pen.is_some());

    // Test `toi` inherent method
    // Move ball2 far away and cast towards ball1
    let ball3 = Ball::new(1.0);
    let pos3 = Vec2::new(10.0, 0.0);
    let c3 = ball3.at(&pos3);

    let vel = Vec2::new(-1.0, 0.0);
    let toi = c3.toi(&c1, vel);
    assert!(toi.is_some());
    assert!(toi.unwrap() > 0.0);
}

/// `area` was `Shape`'s one required method, which no query called. It is the built-in shapes'
/// own now, and needs no trait.
#[test]
fn inherent_area() {
    assert_eq!(Point.area(), 0.0);
    assert_eq!(Box2d::new(Vec2::new(1.0, 2.0)).area(), 8.0);
    assert_eq!(Ball::new(1.0).area(), std::f32::consts::PI);
    assert_eq!(Shape2d::square(1.0).area(), 4.0);
    assert_eq!(Poly2d::from(Box2d::square(1.0)).area(), 4.0);
}

/// `Poly2d::new` took an `Arc<Vec<Vec2>>`, so every caller wrote `Arc::new(vec![..])`.
#[test]
fn poly2d_takes_any_list_of_points() {
    let corners = [
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
    ];
    let from_array = Poly2d::new(corners);
    let from_vec = Poly2d::new(corners.to_vec());
    let from_slice = Poly2d::new(&corners[..]);
    for poly in [from_array, from_vec, from_slice] {
        assert_eq!(*poly.points, corners);
        assert_eq!(poly.area(), 4.0);
    }
}
