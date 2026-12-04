//! A game's own enum of shapes, which hands out each one's `primitive`, as a game with shapes of
//! more than one kind holds them in 3D.

use auburn3d::prelude::*;
use auburn3d::shape::Primitive;

/// A game's shapes, of more than one kind.
#[derive(Clone, Copy)]
enum Body {
    Point(Point),
    Ball(Ball),
    Box3d(Box3d),
}

impl Shape for Body {
    fn support(&self, dir: Vec3) -> Vec3 {
        match self {
            Body::Point(point) => point.support(dir),
            Body::Ball(ball) => ball.support(dir),
            Body::Box3d(b) => b.support(dir),
        }
    }

    fn primitive(&self) -> Primitive<'_> {
        match self {
            Body::Point(point) => point.primitive(),
            Body::Ball(ball) => ball.primitive(),
            Body::Box3d(b) => b.primitive(),
        }
    }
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

/// That `a` and `b`, held in the enum as `held_a` and `held_b`, answer as they do with their own
/// types, either or both held.
fn answers_as_own_types<A: Shape, B: Shape, T: Transformation3d>(
    (a, held_a): (&A, Body),
    (b, held_b): (&B, Body),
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

/// Points, balls and boxes held in a game's own enum answer each query as their own types do, to
/// the bit: each query takes them by their own types' path, with their formulas alone.
#[test]
fn basic_pairs_answer_as_their_own_types() {
    let mut rng = Rng(7);
    for case in 0..300 {
        let point = Point;
        let ball = Ball::new(rng.range(0.5, 1.5));
        let box3d = Box3d::new(rng.vec3(0.5, 1.5));
        let shapes = (
            (&point, Body::Point(point)),
            (&ball, Body::Ball(ball)),
            (&box3d, Body::Box3d(box3d)),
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
