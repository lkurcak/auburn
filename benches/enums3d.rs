//! auburn3d's basic pairs held in a game's own enum of shapes, as a game with shapes of more than
//! one kind holds them, next to parry3d's and the formulas a game would write by hand: the same
//! pairs as `queries3d`'s, whose own types' times they are to match. auburn3d has no enum of its
//! own yet, as auburn2d's `Shape2d`, so the game's hands out each shape's `primitive`, as
//! `Shape2d` does.
//!
//! A benchmark of its own, so that the basic pairs' has none of these pairs' code, as
//! `segments3d` is: the enum's shapes can be any shape, and their queries have every pair's
//! code.
//!
//! Its id says which: `3d/<query>/<moving shape>-<other shape>/<transformation>/enum/
//! <implementation>`, the shapes being the variants, and the transformation a `Vec3` position or
//! a turned `Transform3d`.

mod common;
mod formula3d;
#[allow(dead_code)] // `auburn::Of`, of the shapes' own types, which these hold in an enum.
mod pairs3d;

use auburn3d::Vec3;
use auburn3d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};

use common::formula;
use pairs3d::{Moving, Overlap, pairs, parry, queries};

/// The pairs as a game's own enum of shapes.
mod in_enum {
    use std::marker::PhantomData;

    use auburn3d::Vec3;
    use auburn3d::prelude::*;
    use auburn3d::shape::Primitive;

    use crate::pairs3d::auburn::{Make, Place};
    use crate::pairs3d::{Pair, Queries};

    /// A game's shapes, of more than one kind: its own enum, as auburn3d has none, which hands
    /// out each one's `primitive`, so that the queries take its formulas.
    pub enum Shape3d {
        Point(Point),
        Ball(Ball),
        Box3d(Box3d),
    }

    impl Shape for Shape3d {
        fn support(&self, dir: Vec3) -> Vec3 {
            match self {
                Shape3d::Point(point) => point.support(dir),
                Shape3d::Ball(ball) => ball.support(dir),
                Shape3d::Box3d(b) => b.support(dir),
            }
        }

        fn primitive(&self) -> Primitive<'_> {
            match self {
                Shape3d::Point(point) => point.primitive(),
                Shape3d::Ball(ball) => ball.primitive(),
                Shape3d::Box3d(b) => b.primitive(),
            }
        }
    }

    /// A shape that the enum holds.
    pub trait Variant: Make {
        fn variant(self) -> Shape3d;
    }

    impl Variant for Point {
        fn variant(self) -> Shape3d {
            Shape3d::Point(self)
        }
    }

    impl Variant for Ball {
        fn variant(self) -> Shape3d {
            Shape3d::Ball(self)
        }
    }

    impl Variant for Box3d {
        fn variant(self) -> Shape3d {
            Shape3d::Box3d(self)
        }
    }

    /// A pair held in the enum, of an `A` and a `B`, which its type names for the benchmark's
    /// id.
    pub struct Of<A, B, T> {
        a: Shape3d,
        at_a: T,
        b: Shape3d,
        at_b: T,
        vel: Vec3,
        shapes: PhantomData<(A, B)>,
    }

    pub fn of<A: Variant, B: Variant, T: Place>(pairs: &[Pair]) -> Vec<Of<A, B, T>> {
        pairs
            .iter()
            .map(|pair| Of {
                a: A::make(&pair.a).variant(),
                at_a: T::place(&pair.a),
                b: B::make(&pair.b).variant(),
                at_b: T::place(&pair.b),
                vel: pair.vel,
                shapes: PhantomData,
            })
            .collect()
    }

    impl<A, B, T: Transformation3d> Queries for Of<A, B, T> {
        #[inline(always)]
        fn collides(&self) -> bool {
            self.a.at(&self.at_a).collides(&self.b.at(&self.at_b))
        }

        #[inline(always)]
        fn penetrates(&self) -> Option<Vec3> {
            self.a.at(&self.at_a).penetrates(&self.b.at(&self.at_b))
        }

        #[inline(always)]
        fn toi(&self) -> Option<f32> {
            self.a.at(&self.at_a).toi(&self.b.at(&self.at_b), self.vel)
        }

        #[inline(always)]
        fn cast(&self) -> Option<CastHit> {
            self.a.at(&self.at_a).cast(&self.b.at(&self.at_b), self.vel)
        }

        #[inline(always)]
        fn toi_and_exit(&self) -> Option<(f32, f32)> {
            self.a
                .at(&self.at_a)
                .toi_and_exit(&self.b.at(&self.at_b), self.vel)
        }
    }
}

/// Shapes at `Vec3` positions, which don't turn.
fn at_positions(c: &mut Criterion) {
    use formula3d::*;
    use parry3d::shape::{Ball as ParryBall, Cuboid};
    let pairs = &pairs(false);

    queries(
        c,
        "point-ball/Vec3/enum",
        pairs,
        &in_enum::of::<Point, Ball, Vec3>(pairs),
        &parry::point_and::<ParryBall>(pairs),
        Some(formula!(point_ball_collides)),
        Some(formula!(point_ball_penetrates)),
        Some(formula!(point_ball_toi, vel)),
        Some(formula!(point_ball_cast, vel)),
        Some(formula!(point_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "point-box/Vec3/enum",
        pairs,
        &in_enum::of::<Point, Box3d, Vec3>(pairs),
        &parry::point_and::<Cuboid>(pairs),
        Some(formula!(point_box_collides)),
        Some(formula!(point_box_penetrates)),
        Some(formula!(point_box_toi, vel)),
        Some(formula!(point_box_cast, vel)),
        Some(formula!(point_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-ball/Vec3/enum",
        pairs,
        &in_enum::of::<Ball, Ball, Vec3>(pairs),
        &parry::of::<ParryBall, ParryBall>(pairs),
        Some(formula!(ball_ball_collides)),
        Some(formula!(ball_ball_penetrates)),
        Some(formula!(ball_ball_toi, vel)),
        Some(formula!(ball_ball_cast, vel)),
        Some(formula!(ball_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-box/Vec3/enum",
        pairs,
        &in_enum::of::<Ball, Box3d, Vec3>(pairs),
        &parry::of::<ParryBall, Cuboid>(pairs),
        Some(formula!(ball_box_collides)),
        Some(formula!(ball_box_penetrates)),
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "box-box/Vec3/enum",
        pairs,
        &in_enum::of::<Box3d, Box3d, Vec3>(pairs),
        &parry::of::<Cuboid, Cuboid>(pairs),
        Some(formula!(box_box_collides)),
        Some(formula!(box_box_penetrates)),
        Some(formula!(box_box_toi, vel)),
        Some(formula!(box_box_cast, vel)),
        Some(formula!(box_box_toi_and_exit, vel)),
    );
}

/// Shapes turned by a `Transform3d`. A ball turns as it is, so its formulas don't change; a
/// point or a ball against a turned box works in the box's frame.
fn turned(c: &mut Criterion) {
    use formula3d::*;
    use parry3d::shape::{Ball as ParryBall, Cuboid};
    let pairs = &pairs(true);

    queries(
        c,
        "point-ball/Transform3d/enum",
        pairs,
        &in_enum::of::<Point, Ball, Transform3d>(pairs),
        &parry::point_and::<ParryBall>(pairs),
        Some(formula!(point_ball_collides)),
        Some(formula!(point_ball_penetrates)),
        Some(formula!(point_ball_toi, vel)),
        Some(formula!(point_ball_cast, vel)),
        Some(formula!(point_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "point-box/Transform3d/enum",
        pairs,
        &in_enum::of::<Point, Box3d, Transform3d>(pairs),
        &parry::point_and::<Cuboid>(pairs),
        Some(formula!(point_turned_box_collides)),
        Some(formula!(point_turned_box_penetrates)),
        Some(formula!(point_turned_box_toi, vel)),
        Some(formula!(point_turned_box_cast, vel)),
        Some(formula!(point_turned_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-ball/Transform3d/enum",
        pairs,
        &in_enum::of::<Ball, Ball, Transform3d>(pairs),
        &parry::of::<ParryBall, ParryBall>(pairs),
        Some(formula!(ball_ball_collides)),
        Some(formula!(ball_ball_penetrates)),
        Some(formula!(ball_ball_toi, vel)),
        Some(formula!(ball_ball_cast, vel)),
        Some(formula!(ball_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-box/Transform3d/enum",
        pairs,
        &in_enum::of::<Ball, Box3d, Transform3d>(pairs),
        &parry::of::<ParryBall, Cuboid>(pairs),
        Some(formula!(ball_turned_box_collides)),
        Some(formula!(ball_turned_box_penetrates)),
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    // Two boxes turned different ways have no short formula.
    queries(
        c,
        "box-box/Transform3d/enum",
        pairs,
        &in_enum::of::<Box3d, Box3d, Transform3d>(pairs),
        &parry::of::<Cuboid, Cuboid>(pairs),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = at_positions, turned
}
criterion_main!(benches);
