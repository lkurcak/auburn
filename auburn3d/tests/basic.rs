use auburn3d::prelude::*;

#[test]
fn ball_ball_collides_1() {
    let ball = Ball::new(1.0);
    let pos = Vec3::new(1.0, 2.0, 3.0);
    let a = ball.at(&pos);

    let ball2 = Ball::new(2.0);
    let pos2 = Vec3::new(2.0, 3.0, 4.0);
    let b = ball2.at(&pos2);

    assert!(a.collides(&b));
}

#[test]
fn ball_ball_collides_2() {
    let ball = Ball::new(1.0);
    let pos = Vec3::new(1.0, 2.0, 3.0);
    let a = ball.at(&pos);

    let ball2 = Ball::new(2.0);
    let pos2 = Vec3::new(2.0, 3.0, 4.0);
    let b = ball2.at(&pos2);

    let penetration = a.penetrates(&b).expect("Should penetrate");
    assert!(penetration.length() > 0.0);
}

#[test]
fn ball_ball_not_collides() {
    let ball = Ball::new(1.0);
    let pos = Vec3::new(0.0, 0.0, 0.0);
    let a = ball.at(&pos);

    let ball2 = Ball::new(1.0);
    let pos2 = Vec3::new(5.0, 0.0, 0.0);
    let b = ball2.at(&pos2);

    assert!(!a.collides(&b));
    assert_eq!(a.penetrates(&b), None);
}

#[test]
fn box_box_collides() {
    let box1 = Box3d::cube(1.0);
    let pos1 = Vec3::new(0.0, 0.0, 0.0);
    let a = box1.at(&pos1);

    let box2 = Box3d::cube(1.0);
    let pos2 = Vec3::new(1.0, 0.0, 0.0);
    let b = box2.at(&pos2);

    assert!(a.collides(&b));
    let penetration = a.penetrates(&b).expect("Should penetrate");
    assert!(penetration.length() > 0.0);
}

#[test]
fn ball_box_collides() {
    let ball = Ball::new(1.0);
    let pos1 = Vec3::new(0.0, 0.0, 0.0);
    let a = ball.at(&pos1);

    let box1 = Box3d::cube(1.0);
    let pos2 = Vec3::new(1.5, 0.0, 0.0);
    let b = box1.at(&pos2);

    assert!(a.collides(&b));
}

/// A point in a box leaves through its nearest face, the one on the point's side of the center:
/// the first of +x, -x, +y, -y, +z and -z where several are as near. A box or a ball whose
/// center is in the box leaves the same way, through the box grown by its size.
#[test]
fn points_in_a_box_leave_through_the_nearest_face() {
    let at = Vec3::new(10.0, 20.0, 30.0);
    let cuboid = Box3d::new(Vec3::new(1.0, 2.0, 3.0));
    let push = |p: Vec3| Point.at(&(at + p)).penetrates(&cuboid.at(&at));
    assert_eq!(
        push(Vec3::new(0.5, 1.0, 2.75)),
        Some(Vec3::new(0.0, 0.0, 0.25))
    );
    assert_eq!(
        push(Vec3::new(0.25, -1.5, 0.5)),
        Some(Vec3::new(0.0, -0.5, 0.0))
    );
    assert_eq!(
        push(Vec3::new(-0.75, 1.0, -2.0)),
        Some(Vec3::new(-0.25, 0.0, 0.0))
    );
    // As near through +y, -y, +z and -z.
    let flat = Box3d::new(Vec3::new(2.0, 1.0, 1.0));
    assert_eq!(
        Point.at(&at).penetrates(&flat.at(&at)),
        Some(Vec3::new(0.0, 1.0, 0.0))
    );
    // As near through every face.
    assert_eq!(
        Point.at(&at).penetrates(&Box3d::cube(1.0).at(&at)),
        Some(Vec3::new(1.0, 0.0, 0.0))
    );

    let p = at + Vec3::new(0.25, 0.5, 0.75);
    let small = Box3d::cube(0.5);
    assert_eq!(
        small.at(&p).penetrates(&cuboid.at(&at)),
        Some(Vec3::new(1.25, 0.0, 0.0))
    );
    assert_eq!(
        cuboid.at(&at).penetrates(&small.at(&p)),
        Some(Vec3::new(-1.25, 0.0, 0.0))
    );
    assert_eq!(
        Ball::new(0.5).at(&p).penetrates(&cuboid.at(&at)),
        Some(Vec3::new(1.25, 0.0, 0.0))
    );
}
