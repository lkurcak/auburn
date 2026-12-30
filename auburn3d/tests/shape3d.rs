//! `Shape3d`, which holds any of the built-in shapes but a cylinder and a polyhedron, as a game with
//! shapes of more than one kind holds them in 3D.

use auburn3d::prelude::*;
use auburn3d::shape::Primitive;

#[test]
fn shape3d_ball_box_toi() {
    let ball = Shape3d::ball(0.75);
    let pos = Vec3::new(1.0, 2.0, 0.0);
    let a = ball.at(&pos);

    let b = Shape3d::box3d(Vec3::new(1.0, 2.0, 1.0));
    let pos2 = Vec3::new(3.0, 4.0, 0.0);
    let b = b.at(&pos2);

    assert_eq!(a.toi(&b, Vec3::X), Some(0.25));
    assert_eq!(a.toi(&b, Vec3::Y), None);
}

#[test]
fn shape3d_support() {
    let ball = Shape3d::ball(2.0);
    assert_eq!(ball.support(Vec3::X), 2.0 * Vec3::X);

    let b = Shape3d::box3d(Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(
        b.support(Vec3::new(1.0, -1.0, 1.0)),
        Vec3::new(1.0, -2.0, 3.0)
    );

    let capsule = Shape3d::capsule(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.5);
    assert_eq!(capsule.support(Vec3::Y), Vec3::new(0.0, 1.5, 0.0));
}

#[test]
fn shape3d_volume() {
    assert_eq!(Shape3d::point().volume(), 0.0);
    assert_eq!(Shape3d::cube(0.5).volume(), 1.0);
    let segment = Shape3d::segment(Vec3::ZERO, Vec3::X);
    assert_eq!(segment.volume(), 0.0);
    let (radius, ends) = (0.5, (Vec3::ZERO, Vec3::new(0.0, 2.0, 0.0)));
    let capsule = Capsule::new(ends.0, ends.1, radius);
    assert_eq!(
        Shape3d::capsule(ends.0, ends.1, radius).volume(),
        capsule.volume()
    );
}

/// Its constructors are `const fn`, as the shapes' own are, for a character in a `static`.
static CHARACTER: Shape3d =
    Shape3d::capsule(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);

#[test]
fn shape3d_in_a_static() {
    let wall = Shape3d::segment(Vec3::new(0.5, -1.0, 0.0), Vec3::new(0.5, 1.0, 0.0));
    assert!(
        CHARACTER
            .at(&Vec3::new(0.25, 0.0, 0.0))
            .collides(&wall.at(&Vec3::ZERO))
    );
    assert!(!CHARACTER.at(&Vec3::ZERO).collides(&wall.at(&Vec3::ZERO)));
}

/// A small deterministic generator (SplitMix64), so that every run draws the same pairs.
struct Rng(u64);

impl Rng {
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let unit = ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32;
        lo + (hi - lo) * unit
    }

    fn vec3(&mut self, lo: f32, hi: f32) -> Vec3 {
        Vec3::new(self.range(lo, hi), self.range(lo, hi), self.range(lo, hi))
    }
}

/// The five queries' answers, as `Debug` writes them, which tells every two floats apart but
/// NaNs, -0 from +0 included.
macro_rules! answers {
    ($a:expr, $b:expr, $vel:expr) => {{
        let (a, b, vel) = (&$a, &$b, $vel);
        format!(
            "{:?}",
            (
                a.collides(b),
                a.penetrates(b),
                a.toi(b, vel),
                a.cast(b, vel),
                a.toi_and_exit(b, vel),
            )
        )
    }};
}

/// That `a` and `b`, held in an enum, as `Shape3d`, as `held_a` and `held_b`, answer as they do
/// with their own types, either or both held.
fn answers_as_own_types<A: Shape, B: Shape, H: Shape, T: Transformation3d>(
    (a, held_a): (&A, H),
    (b, held_b): (&B, H),
    (at_a, at_b): (&T, &T),
    vel: Vec3,
) {
    let (a, b) = (a.at(at_a), b.at(at_b));
    let (held_a, held_b) = (held_a.at(at_a), held_b.at(at_b));
    let own = answers!(a, b, vel);
    assert_eq!(answers!(held_a, held_b, vel), own, "both held, at {vel}");
    assert_eq!(answers!(held_a, b, vel), own, "`a` held, at {vel}");
    assert_eq!(answers!(a, held_b, vel), own, "`b` held, at {vel}");
}

/// Points, balls and boxes held in `Shape3d`s, as a game with shapes of more than one kind holds
/// them, answer each query as their own types do, to the bit: each query takes them by their own
/// types' path, with their formulas alone.
#[test]
fn shape3d_basic_pairs_answer_as_their_own_types() {
    let mut rng = Rng(7);
    for case in 0..300 {
        let point = Point;
        let ball = Ball::new(rng.range(0.5, 1.5));
        let box3d = Box3d::new(rng.vec3(0.5, 1.5));
        let shapes = (
            (&point, Shape3d::Point(point)),
            (&ball, Shape3d::Ball(ball)),
            (&box3d, Shape3d::Box3d(box3d)),
        );
        let (pos_a, pos_b) = (rng.vec3(-2.0, 2.0), rng.vec3(-2.0, 2.0));
        let turned = |pos, rng: &mut Rng| {
            let axis = rng.vec3(-1.0, 1.0).normalize_or(Vec3::Z);
            Transform3d::from_rotation(Quat::from_axis_angle(axis, rng.range(0.0, 6.3)))
                .with_translation(pos)
        };
        let (turned_a, turned_b) = (turned(pos_a, &mut rng), turned(pos_b, &mut rng));
        // At rest, now and then.
        let vel = if case % 10 == 0 {
            Vec3::ZERO
        } else {
            rng.vec3(-8.0, 8.0)
        };
        macro_rules! each_pair {
            ($($a:tt-$b:tt),*) => {
                $(
                    answers_as_own_types(shapes.$a, shapes.$b, (&pos_a, &pos_b), vel);
                    answers_as_own_types(shapes.$a, shapes.$b, (&turned_a, &turned_b), vel);
                )*
            };
        }
        each_pair!(
            0 - 0,
            0 - 1,
            0 - 2,
            1 - 0,
            1 - 1,
            1 - 2,
            2 - 0,
            2 - 1,
            2 - 2
        );
    }
}

/// Every pair of the built-in shapes held in `Shape3d`s, segments and capsules among them, answers
/// each query as their own types do, to the bit.
#[test]
fn shape3d_every_pair_answers_as_its_own_types() {
    let mut rng = Rng(11);
    for case in 0..300 {
        let point = Point;
        let ball = Ball::new(rng.range(0.5, 1.5));
        let box3d = Box3d::new(rng.vec3(0.5, 1.5));
        // Along an axis, now and then, as a level's beams and an upright character.
        let along = |rng: &mut Rng| {
            if case % 3 == 0 {
                Vec3::Y * rng.range(0.5, 1.5)
            } else {
                rng.vec3(-1.5, 1.5)
            }
        };
        let half = along(&mut rng);
        let segment = Segment::new(-half, half);
        let half = along(&mut rng);
        let capsule = Capsule::new(-half, half, rng.range(0.2, 0.8));
        let shapes = (
            (&point, Shape3d::Point(point)),
            (&ball, Shape3d::Ball(ball)),
            (&box3d, Shape3d::Box3d(box3d)),
            (&segment, Shape3d::Segment(segment)),
            (&capsule, Shape3d::Capsule(capsule)),
        );
        let (pos_a, pos_b) = (rng.vec3(-2.0, 2.0), rng.vec3(-2.0, 2.0));
        let turned = |pos, rng: &mut Rng| {
            let axis = rng.vec3(-1.0, 1.0).normalize_or(Vec3::Z);
            Transform3d::from_rotation(Quat::from_axis_angle(axis, rng.range(0.0, 6.3)))
                .with_translation(pos)
        };
        let (turned_a, turned_b) = (turned(pos_a, &mut rng), turned(pos_b, &mut rng));
        let vel = if case % 10 == 0 {
            Vec3::ZERO
        } else {
            rng.vec3(-8.0, 8.0)
        };
        macro_rules! each_pair {
            ($($a:tt-$b:tt),*) => {
                $(
                    answers_as_own_types(shapes.$a, shapes.$b, (&pos_a, &pos_b), vel);
                    answers_as_own_types(shapes.$a, shapes.$b, (&turned_a, &turned_b), vel);
                )*
            };
        }
        each_pair!(
            0 - 3,
            0 - 4,
            1 - 3,
            1 - 4,
            2 - 3,
            2 - 4,
            3 - 0,
            3 - 1,
            3 - 2,
            3 - 3,
            3 - 4,
            4 - 0,
            4 - 1,
            4 - 2,
            4 - 3,
            4 - 4
        );
    }
}

/// A game's enum of a `Shape3d` and a polyhedron, as `Shape3d`'s second example is.
#[derive(Clone)]
enum Hitbox {
    Shape(Shape3d),
    Poly(Poly3d),
}

impl Shape for Hitbox {
    fn support(&self, dir: Vec3) -> Vec3 {
        match self {
            Hitbox::Shape(shape) => shape.support(dir),
            Hitbox::Poly(poly) => poly.support(dir),
        }
    }

    fn primitive(&self) -> Primitive<'_> {
        match self {
            Hitbox::Shape(shape) => shape.primitive(),
            Hitbox::Poly(poly) => poly.primitive(),
        }
    }
}

/// A polyhedron held in a game's own enum answers each query as its own type does, to the bit,
/// against each built-in shape and itself, either or both held, as a character's against a level
/// of boxes and ramps: a small one, which takes the separating axis test, and two of 12 vertices,
/// which go through the support functions.
#[test]
fn a_polyhedron_in_a_games_enum_answers_as_its_own_type() {
    let mut rng = Rng(13);
    for case in 0..200 {
        let point = Point;
        let ball = Ball::new(rng.range(0.5, 1.5));
        let box3d = Box3d::new(rng.vec3(0.5, 1.5));
        let half = Vec3::Y * rng.range(0.5, 1.5);
        let segment = Segment::new(-half, half);
        let capsule = Capsule::new(-half, half, rng.range(0.2, 0.8));
        let vertices = if case % 2 == 0 { 6 } else { 12 };
        let poly = Poly3d::new(
            (0..vertices)
                .map(|_| rng.vec3(-1.0, 1.0).normalize_or(Vec3::X) * rng.range(1.0, 1.2))
                .collect::<Vec<_>>(),
        );
        let shapes = (
            (&point, Hitbox::Shape(Shape3d::Point(point))),
            (&ball, Hitbox::Shape(Shape3d::Ball(ball))),
            (&box3d, Hitbox::Shape(Shape3d::Box3d(box3d))),
            (&segment, Hitbox::Shape(Shape3d::Segment(segment))),
            (&capsule, Hitbox::Shape(Shape3d::Capsule(capsule))),
            (&poly, Hitbox::Poly(poly.clone())),
        );
        let (pos_a, pos_b) = (rng.vec3(-2.0, 2.0), rng.vec3(-2.0, 2.0));
        let turned = |pos, rng: &mut Rng| {
            let axis = rng.vec3(-1.0, 1.0).normalize_or(Vec3::Z);
            Transform3d::from_rotation(Quat::from_axis_angle(axis, rng.range(0.0, 6.3)))
                .with_translation(pos)
        };
        let (turned_a, turned_b) = (turned(pos_a, &mut rng), turned(pos_b, &mut rng));
        // At rest, now and then.
        let vel = if case % 10 == 0 {
            Vec3::ZERO
        } else {
            rng.vec3(-8.0, 8.0)
        };
        macro_rules! each_pair {
            ($($a:tt-$b:tt),*) => {
                $(
                    let (a, b) = (shapes.$a.clone(), shapes.$b.clone());
                    answers_as_own_types(a.clone(), b.clone(), (&pos_a, &pos_b), vel);
                    answers_as_own_types(a, b, (&turned_a, &turned_b), vel);
                )*
            };
        }
        each_pair!(
            0 - 5,
            1 - 5,
            2 - 5,
            3 - 5,
            4 - 5,
            5 - 0,
            5 - 1,
            5 - 2,
            5 - 3,
            5 - 4,
            5 - 5
        );
    }
}
