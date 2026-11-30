//! Casts straight along an axis, where the slab test multiplies by the reciprocal of a zero
//! velocity component: a path that runs along one of a box's faces, or a radius away from it,
//! computes `0 × ∞ = NaN` there, and touches the face all along.
//!
//! Every case is cast along each of the six axes' directions, mirrored every way across the
//! two others, with both signs of zero in the velocity, both ways round, and at `Vec3` and
//! `Transform3d` positions.

use auburn3d::prelude::*;

/// The box every case casts at, of a different size along each axis, so that swapped axes
/// show.
const HALF: Vec3 = Vec3::new(1.0, 0.5, 0.25);

/// Where the mover starts, in the frame where it moves along +y at speed 1: at y = -3, so that
/// times are distances.
const START_Y: f32 = -3.0;

/// The ways to point a cast along an axis: from the frame where it moves along +y to the one
/// it moves in, by which axis it moves along, which way, and how the other two are mirrored.
fn frames() -> Vec<impl Fn(Vec3) -> Vec3> {
    let mut frames = Vec::new();
    for along in 0..3 {
        for signs in 0..8 {
            frames.push(move |v: Vec3| {
                let sign = |bit: u32| if signs & (1 << bit) == 0 { 1.0 } else { -1.0 };
                // y goes to `along`, x and z to the two other axes in turn.
                let mut out = [0.0; 3];
                out[along] = sign(0) * v.y;
                out[(along + 1) % 3] = sign(1) * v.x;
                out[(along + 2) % 3] = sign(2) * v.z;
                Vec3::from_array(out)
            });
        }
    }
    frames
}

/// The velocity along +y in `frame`, with each zero component as `zeros` has it.
fn vel_in(frame: &impl Fn(Vec3) -> Vec3, zeros: [f32; 2]) -> Vec3 {
    let mut zeros = zeros.into_iter();
    let v = frame(Vec3::Y).to_array().map(|c| {
        if c == 0.0 {
            zeros.next().expect("two components are zero")
        } else {
            c
        }
    });
    Vec3::from_array(v)
}

/// A half size in `frame`.
fn half_in(frame: &impl Fn(Vec3) -> Vec3, half: Vec3) -> Vec3 {
    frame(half).abs()
}

fn close(got: Option<f32>, want: Option<f32>) -> bool {
    match (got, want) {
        (Some(a), Some(b)) => a == b || (a - b).abs() < 1e-5,
        (None, None) => true,
        _ => false,
    }
}

/// `mover`, a point, ball or box made by `make` from the case's frame, starting at (x, -3, z)
/// in it and moving along +y at speed 1, first touches the box at the origin at `want`. Checked
/// for `toi`, and for `toi_and_exit`'s entry if `span` is set, as its span is exact for points and
/// boxes, both ways round.
fn check<S: Shape>(
    what: &str,
    x: f32,
    z: f32,
    make: impl Fn(&dyn Fn(Vec3) -> Vec3) -> S,
    want: Option<f32>,
    span: bool,
) {
    for (i, frame) in frames().iter().enumerate() {
        let target = Box3d::new(half_in(frame, HALF));
        let mover = make(frame);
        let start = frame(Vec3::new(x, START_Y, z));
        for zeros in [[0.0, 0.0], [0.0, -0.0], [-0.0, 0.0], [-0.0, -0.0]] {
            let vel = vel_in(frame, zeros);
            let name = format!("{what} at x = {x}, z = {z}, frame {i}, from {start} at {vel:?}");
            let at = |translation: Vec3| Transform3d {
                translation,
                ..Transform3d::default()
            };
            for (got, how) in [
                (mover.at(&start).toi(&target.at(&Vec3::ZERO), vel), "toi"),
                (
                    target.at(&Vec3::ZERO).toi(&mover.at(&start), -vel),
                    "reversed toi",
                ),
                (
                    mover.at(&at(start)).toi(&target.at(&at(Vec3::ZERO)), vel),
                    "toi",
                ),
            ] {
                assert!(close(got, want), "{name}: {how} is {got:?}, not {want:?}");
            }
            if span {
                let got = mover
                    .at(&start)
                    .toi_and_exit(&target.at(&Vec3::ZERO), vel)
                    .map(|(entry, _)| entry);
                assert!(
                    close(got, want),
                    "{name}: toi_and_exit enters at {got:?}, not {want:?}"
                );
            }
        }
    }
}

/// When a mover that reaches `reach` ahead of its centre first touches a face across y.
fn entering(reach: f32) -> Option<f32> {
    Some(-START_Y - HALF.y - reach)
}

#[test]
fn points() {
    let point = |_: &dyn Fn(Vec3) -> Vec3| Point;
    // Through the box, along a face, along an edge, and just past either.
    for (x, z) in [
        (0.0, 0.0),
        (0.5, -0.1),
        (1.0, 0.0),
        (-1.0, 0.1),
        (0.3, 0.25),
    ] {
        check("point", x, z, point, entering(0.0), true);
    }
    for (x, z) in [(1.0, 0.25), (-1.0, -0.25)] {
        check("point on an edge line", x, z, point, entering(0.0), true);
    }
    for (x, z) in [(1.01, 0.0), (0.0, -0.26), (1.01, 0.26)] {
        check("point", x, z, point, None, true);
    }
}

#[test]
fn balls() {
    let ball = |_: &dyn Fn(Vec3) -> Vec3| Ball::new(0.25);
    check("ball", 0.0, 0.0, ball, entering(0.25), false);
    // Its centre along a face: it reaches the face's front a radius ahead.
    check("ball", 1.0, 0.0, ball, entering(0.25), false);
    // A radius from a face, its centre along another face or not: it touches all along, from
    // the front face's edge.
    for (x, z) in [(1.25, 0.0), (0.0, -0.5), (1.0, 0.5), (-1.0, -0.5)] {
        check("ball", x, z, ball, entering(0.0), false);
    }
    for (x, z) in [(1.26, 0.0), (0.0, 0.51), (1.25, 0.5)] {
        check("ball", x, z, ball, None, false);
    }
}

#[test]
fn boxes() {
    let small = Vec3::new(0.25, 0.125, 0.125);
    let cuboid = |frame: &dyn Fn(Vec3) -> Vec3| Box3d::new(frame(small).abs());
    check("box", 0.0, 0.0, cuboid, entering(0.125), true);
    // Its side sliding along the box's, at a face and at an edge.
    for (x, z) in [(1.25, 0.0), (-1.25, 0.1), (1.25, 0.375), (-0.5, -0.375)] {
        check("box", x, z, cuboid, entering(0.125), true);
    }
    for (x, z) in [(1.26, 0.0), (0.0, 0.376)] {
        check("box", x, z, cuboid, None, true);
    }
}

/// At rest, with every sign of zero: touching now is touching from now on, at 0.
#[test]
fn at_rest() {
    let target = Box3d::new(HALF);
    let ball = Ball::new(0.25);
    for bits in 0..8 {
        let zero = |bit: u32| if bits & (1 << bit) == 0 { 0.0 } else { -0.0 };
        let vel = Vec3::new(zero(0), zero(1), zero(2));
        // Where, and whether a ball of radius 0.25 and a point there touch the box.
        for (at, ball_touches, point_touches) in [
            (Vec3::ZERO, true, true),
            (HALF, true, true),
            (Vec3::new(1.25, 0.0, 0.0), true, false),
            (Vec3::new(1.0, 0.5, 0.5), true, false),
            (Vec3::new(1.2, 0.7, 0.0), false, false),
            (Vec3::new(0.0, 3.0, 0.0), false, false),
        ] {
            for (got, touches, what) in [
                (
                    Point.at(&at).toi(&target.at(&Vec3::ZERO), vel),
                    point_touches,
                    "point",
                ),
                (
                    target.at(&Vec3::ZERO).toi(&Point.at(&at), vel),
                    point_touches,
                    "point",
                ),
                (
                    ball.at(&at).toi(&target.at(&Vec3::ZERO), vel),
                    ball_touches,
                    "ball",
                ),
                (
                    target.at(&Vec3::ZERO).toi(&ball.at(&at), vel),
                    ball_touches,
                    "ball",
                ),
            ] {
                let want = touches.then_some(0.0);
                assert_eq!(got, want, "{what} at {at}, at rest at {vel:?}");
            }
        }
    }
}

/// A point or a ball cast at a ball, at speeds whose square is too small or too large to be
/// a normal number, and between.
#[test]
fn balls_cast_at_any_speed() {
    let (z, ball) = (Vec3::ZERO, Ball::new(1.0));
    let (head_on, beside) = (Vec3::new(-3.0, 0.0, 0.0), Vec3::new(-3.0, 1.5, 0.0));
    for speed in [1e-30_f32, 1e-20, 1.0, 1e20, 1e30] {
        for dir in [Vec3::X, Vec3::new(1.0, 0.01, -0.02).normalize()] {
            let vel = dir * speed;
            // How far it goes before it is `radius` from the centre.
            let miss = Vec3::new(-3.0, 0.0, 0.0).cross(dir).length_squared();
            let reach = |radius: f32| 3.0 * dir.x - (radius * radius - miss).sqrt();
            for (toi, radius) in [
                (Point.at(&head_on).toi(&ball.at(&z), vel), 1.0),
                (ball.at(&head_on).toi(&ball.at(&z), vel), 2.0),
            ] {
                let distance = toi.map(|t| t * speed);
                assert!(
                    distance.is_some_and(|d| (d - reach(radius)).abs() < 1e-5),
                    "{vel}: {toi:?}"
                );
            }
            // Past it, a half beside, a point misses.
            assert_eq!(Point.at(&beside).toi(&ball.at(&z), vel), None, "{vel}");
        }
    }
    let at_rest = Vec3::new(1e-40, 0.0, 0.0);
    assert_eq!(Point.at(&head_on).toi(&ball.at(&z), at_rest), None);
    assert_eq!(ball.at(&head_on).toi(&ball.at(&z), at_rest), None);
}
