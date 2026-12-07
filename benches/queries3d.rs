//! auburn3d's basic queries, next to parry3d's and the formulas a game would write by hand.
//!
//! As in 2D, every benchmark answers one query at a time for [`PAIRS`] pairs of shapes, the same
//! pairs on every run, in an order that never comes round again. With a third axis to part
//! them, a point is in the other shape in one pair in thirty to sixty, and two balls or boxes
//! overlap in one in six to one in four. Its id says which:
//! `3d/<query>/<moving shape>-<other shape>/<transformation>/<implementation>`, the
//! transformation being a `Vec3` position or a turned `Transform3d`.

mod common;
mod formula3d;
mod pairs3d;

use auburn3d::Vec3;
use auburn3d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};

use common::formula;
use pairs3d::{Moving, Overlap, auburn, pairs, parry, queries};

/// Shapes at `Vec3` positions, which don't turn: the hot path.
fn at_positions(c: &mut Criterion) {
    use formula3d::*;
    use parry3d::shape::{Ball as ParryBall, Cuboid};
    let pairs = &pairs(false);

    queries(
        c,
        "point-ball/Vec3",
        pairs,
        &auburn::of::<Point, Ball, Vec3>(pairs),
        &parry::point_and::<ParryBall>(pairs),
        Some(formula!(point_ball_collides)),
        Some(formula!(point_ball_penetrates)),
        Some(formula!(point_ball_toi, vel)),
        Some(formula!(point_ball_cast, vel)),
        Some(formula!(point_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "point-box/Vec3",
        pairs,
        &auburn::of::<Point, Box3d, Vec3>(pairs),
        &parry::point_and::<Cuboid>(pairs),
        Some(formula!(point_box_collides)),
        Some(formula!(point_box_penetrates)),
        Some(formula!(point_box_toi, vel)),
        Some(formula!(point_box_cast, vel)),
        Some(formula!(point_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-ball/Vec3",
        pairs,
        &auburn::of::<Ball, Ball, Vec3>(pairs),
        &parry::of::<ParryBall, ParryBall>(pairs),
        Some(formula!(ball_ball_collides)),
        Some(formula!(ball_ball_penetrates)),
        Some(formula!(ball_ball_toi, vel)),
        Some(formula!(ball_ball_cast, vel)),
        Some(formula!(ball_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-box/Vec3",
        pairs,
        &auburn::of::<Ball, Box3d, Vec3>(pairs),
        &parry::of::<ParryBall, Cuboid>(pairs),
        Some(formula!(ball_box_collides)),
        Some(formula!(ball_box_penetrates)),
        Some(formula!(ball_box_toi, vel)),
        Some(formula!(ball_box_cast, vel)),
        Some(formula!(ball_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-box/Vec3",
        pairs,
        &auburn::of::<Box3d, Box3d, Vec3>(pairs),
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
        "point-ball/Transform3d",
        pairs,
        &auburn::of::<Point, Ball, Transform3d>(pairs),
        &parry::point_and::<ParryBall>(pairs),
        Some(formula!(point_ball_collides)),
        Some(formula!(point_ball_penetrates)),
        Some(formula!(point_ball_toi, vel)),
        Some(formula!(point_ball_cast, vel)),
        Some(formula!(point_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "point-box/Transform3d",
        pairs,
        &auburn::of::<Point, Box3d, Transform3d>(pairs),
        &parry::point_and::<Cuboid>(pairs),
        Some(formula!(point_turned_box_collides)),
        Some(formula!(point_turned_box_penetrates)),
        Some(formula!(point_turned_box_toi, vel)),
        Some(formula!(point_turned_box_cast, vel)),
        Some(formula!(point_turned_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-ball/Transform3d",
        pairs,
        &auburn::of::<Ball, Ball, Transform3d>(pairs),
        &parry::of::<ParryBall, ParryBall>(pairs),
        Some(formula!(ball_ball_collides)),
        Some(formula!(ball_ball_penetrates)),
        Some(formula!(ball_ball_toi, vel)),
        Some(formula!(ball_ball_cast, vel)),
        Some(formula!(ball_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-box/Transform3d",
        pairs,
        &auburn::of::<Ball, Box3d, Transform3d>(pairs),
        &parry::of::<ParryBall, Cuboid>(pairs),
        Some(formula!(ball_turned_box_collides)),
        Some(formula!(ball_turned_box_penetrates)),
        Some(formula!(ball_turned_box_toi, vel)),
        Some(formula!(ball_turned_box_cast, vel)),
        Some(formula!(ball_turned_box_toi_and_exit, vel)),
    );
    // Two boxes turned different ways have no short formula.
    queries(
        c,
        "box-box/Transform3d",
        pairs,
        &auburn::of::<Box3d, Box3d, Transform3d>(pairs),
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
