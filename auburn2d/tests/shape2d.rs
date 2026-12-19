use auburn2d::{prelude::*, shape::Shape2d};

#[test]
fn shape2d_ball_ball_collides() {
    let ball = Shape2d::ball(1.0);
    let pos = Vec2::new(1.0, 2.0);
    let a = ball.at(&pos);

    let ball2 = Shape2d::ball(2.0);
    let pos2 = Vec2::new(3.0, 4.0);
    let b = ball2.at(&pos2);

    assert!(a.collides(&b));
}

#[test]
fn shape2d_vs_ball_penetrates() {
    let ball = Shape2d::ball(1.0);
    let pos = Vec2::new(1.0, 2.0);
    let a = ball.at(&pos);

    let ball2 = Ball::new(2.0);
    let pos2 = Vec2::new(3.0, 4.0);
    let b = ball2.at(&pos2);

    assert!(a.collides(&b));

    // GJK/EPA may have slight numerical differences from analytical solutions
    let penetration = a.penetrates(&b).expect("Should penetrate");
    let expected = Vec2::new(-0.121320374, -0.121320374);
    let diff = (penetration - expected).length();
    assert!(
        diff < 0.001,
        "Penetration {penetration:?} differs from expected {expected:?} by {diff}"
    );

    assert!(b.collides(&a));

    let penetration_reverse = b.penetrates(&a).expect("Should penetrate");
    let expected_reverse = Vec2::new(0.121320374, 0.121320374);
    let diff_reverse = (penetration_reverse - expected_reverse).length();
    assert!(
        diff_reverse < 0.001,
        "Penetration {penetration_reverse:?} differs from expected {expected_reverse:?} by {diff_reverse}"
    );
}

#[test]
fn shape2d_vs_box() {
    let ball = Shape2d::ball(1.0);
    let pos = Vec2::new(1.125, 2.0);
    let a = ball.at(&pos);

    let ball2 = Box2d::new(Vec2::new(1.0, 2.0));
    let pos2 = Vec2::new(3.0, 4.0);
    let b = ball2.at(&pos2);

    // GJK/EPA may have slight numerical differences
    let penetration = a.penetrates(&b).expect("Should penetrate");
    let expected = Vec2::new(-0.125, 0.0);
    let diff = (penetration - expected).length();
    assert!(
        diff < 0.01,
        "Penetration {penetration:?} differs from expected {expected:?} by {diff}"
    );
}

#[test]
fn shape2d_ball_ball_penetrates() {
    let ball = Shape2d::ball(1.0);
    let pos = Vec2::new(1.0, 2.0);
    let a = ball.at(&pos);

    let ball2 = Shape2d::ball(2.0);
    let pos2 = Vec2::new(3.0, 4.0);
    let b = ball2.at(&pos2);

    // GJK/EPA may have slight numerical differences
    let penetration = a.penetrates(&b).expect("Should penetrate");
    let expected = Vec2::new(-0.121320374, -0.121320374);
    let diff = (penetration - expected).length();
    assert!(
        diff < 0.001,
        "Penetration {penetration:?} differs from expected {expected:?} by {diff}"
    );
}

#[test]
fn shape2d_ball_ball_toi() {
    let ball = Shape2d::ball(0.75);
    let pos = Vec2::new(1.0, 2.0);
    let a = ball.at(&pos);

    let rect = Shape2d::box2d(Vec2::new(1.0, 2.0));
    let pos2 = Vec2::new(3.0, 4.0);
    let b = rect.at(&pos2);

    assert_eq!(a.toi(&b, Vec2::X), Some(0.25));
    assert_eq!(a.toi(&b, Vec2::Y), None);
}

#[test]
fn shape2d_support() {
    let ball = Shape2d::ball(2.0);
    assert_eq!(ball.support(Vec2::X), 2.0 * Vec2::X);

    let rect = Shape2d::box2d(Vec2::new(1.0, 2.0));
    assert_eq!(rect.support(Vec2::new(1.0, -1.0)), Vec2::new(1.0, -2.0));
}

/// Its constructors are `const fn`, as the shapes' own are, for a character in a `static`.
static CHARACTER: Shape2d = Shape2d::box2d(Vec2::new(0.4, 0.75));

#[test]
fn shape2d_in_a_static() {
    let wall = Shape2d::segment(Vec2::new(0.5, -1.0), Vec2::new(0.5, 1.0));
    assert!(
        CHARACTER
            .at(&Vec2::new(0.1, 0.0))
            .collides(&wall.at(&Vec2::ZERO))
    );
    assert!(!CHARACTER.at(&Vec2::ZERO).collides(&wall.at(&Vec2::ZERO)));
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

    fn vec2(&mut self, lo: f32, hi: f32) -> Vec2 {
        Vec2::new(self.range(lo, hi), self.range(lo, hi))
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

/// That `a` and `b`, held in `Shape2d`s as `held_a` and `held_b`, answer as they do with their
/// own types, either or both held.
fn answers_as_own_types<A: Shape, B: Shape, T: Transformation2d>(
    (a, held_a): (&A, Shape2d),
    (b, held_b): (&B, Shape2d),
    (at_a, at_b): (&T, &T),
    vel: Vec2,
) {
    let (a, b) = (a.at(at_a), b.at(at_b));
    let (held_a, held_b) = (held_a.at(at_a), held_b.at(at_b));
    let own = answers!(a, b, vel);
    assert_eq!(answers!(held_a, held_b, vel), own, "both held, at {vel}");
    assert_eq!(answers!(held_a, b, vel), own, "`a` held, at {vel}");
    assert_eq!(answers!(a, held_b, vel), own, "`b` held, at {vel}");
}

/// Points, balls and boxes held in `Shape2d`s, as a game with shapes of more than one kind holds
/// them, answer each query as their own types do, to the bit: each query takes them by their own
/// types' path, with their formulas alone.
#[test]
fn shape2d_basic_pairs_answer_as_their_own_types() {
    let mut rng = Rng(7);
    for case in 0..300 {
        let point = Point;
        let ball = Ball::new(rng.range(0.5, 1.5));
        let box2d = Box2d::new(rng.vec2(0.5, 1.5));
        let shapes = (
            (&point, Shape2d::Point(point)),
            (&ball, Shape2d::Ball(ball)),
            (&box2d, Shape2d::Box2d(box2d)),
        );
        let (pos_a, pos_b) = (rng.vec2(-3.0, 3.0), rng.vec2(-3.0, 3.0));
        let turned =
            |pos, rng: &mut Rng| Transform2d::from_angle(rng.range(0.0, 6.3)).with_translation(pos);
        let (turned_a, turned_b) = (turned(pos_a, &mut rng), turned(pos_b, &mut rng));
        // At rest, now and then.
        let vel = if case % 10 == 0 {
            Vec2::ZERO
        } else {
            rng.vec2(-8.0, 8.0)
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

/// Segments and capsules held in `Shape2d`s answer each query as their own types do, to the bit,
/// against each other and against a point, a ball and a box, either or both held, as an upright
/// character's against a level's boxes and segments: each query hands them to their own types'
/// path.
#[test]
fn shape2d_segments_and_capsules_answer_as_their_own_types() {
    let mut rng = Rng(11);
    for case in 0..300 {
        let point = Point;
        let ball = Ball::new(rng.range(0.5, 1.5));
        let box2d = Box2d::new(rng.vec2(0.5, 1.5));
        // Along an axis now and then, as a level's floors and walls and an upright character.
        let end = |rng: &mut Rng| match case % 3 {
            0 => Vec2::new(rng.range(0.5, 1.5), 0.0),
            1 => Vec2::new(0.0, rng.range(0.5, 1.5)),
            _ => rng.vec2(-1.5, 1.5),
        };
        let half = end(&mut rng);
        let segment = Segment::new(-half, half);
        let half = end(&mut rng);
        let capsule = Capsule::new(-half, half, rng.range(0.25, 1.0));
        let shapes = (
            (&point, Shape2d::Point(point)),
            (&ball, Shape2d::Ball(ball)),
            (&box2d, Shape2d::Box2d(box2d)),
            (&segment, Shape2d::Segment(segment)),
            (&capsule, Shape2d::Capsule(capsule)),
        );
        let (pos_a, pos_b) = (rng.vec2(-3.0, 3.0), rng.vec2(-3.0, 3.0));
        let turned =
            |pos, rng: &mut Rng| Transform2d::from_angle(rng.range(0.0, 6.3)).with_translation(pos);
        let (turned_a, turned_b) = (turned(pos_a, &mut rng), turned(pos_b, &mut rng));
        // At rest, now and then.
        let vel = if case % 10 == 0 {
            Vec2::ZERO
        } else {
            rng.vec2(-8.0, 8.0)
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
