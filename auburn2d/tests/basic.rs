use auburn2d::prelude::*;

#[test]
fn ball_ball_collides_1() {
    let ball = Ball::new(1.0);
    let pos = Vec2::new(1.0, 2.0);
    let a = ball.at(&pos);

    let ball2 = Ball::new(2.0);
    let pos2 = Vec2::new(3.0, 4.0);
    let b = ball2.at(&pos2);

    assert!(a.collides(&b));
}

#[test]
fn ball_ball_collides_2() {
    let ball = Ball::new(1.0);
    let pos = Vec2::new(1.0, 2.0);
    let a = ball.at(&pos);

    let ball2 = Ball::new(2.0);
    let pos2 = Vec2::new(3.0, 4.0);
    let b = ball2.at(&pos2);

    let penetration = a.penetrates(&b).expect("Should penetrate");

    // GJK/EPA may have slight numerical differences from analytical solutions
    // Check that the penetration vector is approximately correct
    let expected = Vec2::new(-0.121320374, -0.121320374);
    let diff = (penetration - expected).length();
    assert!(
        diff < 0.001,
        "Penetration vector {penetration:?} differs from expected {expected:?} by {diff}"
    );
}

/// A point in a box leaves through its nearest side, the one on the point's side of the centre:
/// the first of +x, -x, +y and -y where several are as near. A box or a ball whose centre is in
/// the box leaves the same way, through the box grown by its size.
#[test]
fn points_in_a_box_leave_through_the_nearest_side() {
    let at = Vec2::new(10.0, 20.0);
    let rect = Box2d::new(Vec2::new(1.0, 2.0));
    let push = |p: Vec2| Point.at(&(at + p)).penetrates(&rect.at(&at));
    assert_eq!(push(Vec2::new(0.25, 0.5)), Some(Vec2::new(0.75, 0.0)));
    assert_eq!(push(Vec2::new(-0.25, 0.5)), Some(Vec2::new(-0.75, 0.0)));
    assert_eq!(push(Vec2::new(0.5, -1.75)), Some(Vec2::new(0.0, -0.25)));
    // As near through +x, -x and +y.
    assert_eq!(push(Vec2::new(0.0, 1.0)), Some(Vec2::new(1.0, 0.0)));
    // As near through every side.
    let square = Box2d::square(1.0);
    assert_eq!(
        Point.at(&at).penetrates(&square.at(&at)),
        Some(Vec2::new(1.0, 0.0))
    );

    let p = at + Vec2::new(0.25, 0.5);
    let small = Box2d::square(0.5);
    assert_eq!(
        small.at(&p).penetrates(&rect.at(&at)),
        Some(Vec2::new(1.25, 0.0))
    );
    assert_eq!(
        rect.at(&at).penetrates(&small.at(&p)),
        Some(Vec2::new(-1.25, 0.0))
    );
    assert_eq!(
        Ball::new(0.5).at(&p).penetrates(&rect.at(&at)),
        Some(Vec2::new(1.25, 0.0))
    );
}
