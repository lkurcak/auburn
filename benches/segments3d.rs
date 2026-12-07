//! auburn3d's queries of segments and capsules, next to parry3d's and the formulas a game would
//! write by hand: the pairs a game has most of them, timed as the basic pairs are in
//! `queries3d`, with no ray against one, as a point's path meets a segment almost never in 3D.
//!
//! A benchmark of its own, so that the basic pairs' has none of these pairs' code. rustc splits a
//! crate into units of code generation by their sizes, and what LLVM makes of a loop depends on
//! which of its callees share its unit: in one benchmark, a change to a capsule's code could
//! move the basic pairs' loops, as #82 made sure it can't within auburn. A change to `compare`,
//! which both share, moved 22 of them (#85).
//!
//! The pairs are the basic pairs' bodies, each segment or capsule with its core, the box of no
//! width along it, as its half size. Its id says which:
//! `3d/<query>/<moving shape>-<other shape>/<transformation>/<implementation>`, the
//! transformation being a `Vec3` position or a turned `Transform3d`.

mod common;
#[allow(dead_code)] // The basic pairs' formulas, some of which these pairs take as they are.
mod formula3d;
mod pairs3d;
mod segments_formula3d;

use auburn3d::Vec3;
use auburn3d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};

use common::{Rng, formula};
use formula3d::Body;
use pairs3d::{Moving, Overlap, Pair, auburn, pairs, parry, queries};

/// What a body is in a pair with a segment or a capsule. Each shape takes what it needs of its
/// body, as in the basic pairs, and a segment's or a capsule's core, the box of no width along
/// it, is its body's half size: from `-half_size` to `half_size` in its own frame.
#[derive(Clone, Copy)]
enum Kind {
    /// A point, a ball or a box: its body as it is.
    Solid,
    /// A segment along x, y or z of its frame, drawn for each.
    Segment,
    /// A capsule along y of its frame: upright, as a character.
    Capsule,
}

/// The pairs again, with `a` and `b` of these kinds, and the same positions, turns, sizes and
/// velocities.
fn reshaped(pairs: &[Pair], a: Kind, b: Kind) -> Vec<Pair> {
    let mut rng = Rng::new(3);
    let mut reshape = |body: &Body, kind| {
        let half_size = match kind {
            Kind::Solid => body.half_size,
            Kind::Segment => body.half_size * Vec3::AXES[(rng.range(0.0, 3.0) as usize).min(2)],
            Kind::Capsule => body.half_size * Vec3::Y,
        };
        Body { half_size, ..*body }
    };
    pairs
        .iter()
        .map(|pair| Pair {
            a: reshape(&pair.a, a),
            b: reshape(&pair.b, b),
            vel: pair.vel,
        })
        .collect()
}

/// Shapes at `Vec3` positions, which don't turn.
fn at_positions(c: &mut Criterion) {
    use formula3d::*;
    use parry3d::shape::{
        Ball as ParryBall, Capsule as ParryCapsule, Cuboid, Segment as ParrySegment,
    };
    use segments_formula3d::*;
    let pairs = &pairs(false);

    // A segment lies along x, y or z, and a capsule along y, as a character. So a ball against
    // either, or two capsules, are a point against a capsule, a box against a segment two boxes,
    // and a capsule against a box or a segment a point against a rounded box, as a ball against
    // a box.
    let to_segment = &reshaped(pairs, Kind::Solid, Kind::Segment);
    let to_capsule = &reshaped(pairs, Kind::Solid, Kind::Capsule);
    let capsule_to = &reshaped(pairs, Kind::Capsule, Kind::Solid);
    let capsule_to_segment = &reshaped(pairs, Kind::Capsule, Kind::Segment);
    let capsules = &reshaped(pairs, Kind::Capsule, Kind::Capsule);

    queries(
        c,
        "ball-segment/Vec3",
        to_segment,
        &auburn::of::<Ball, Segment, Vec3>(to_segment),
        &parry::of::<ParryBall, ParrySegment>(to_segment),
        Some(formula!(ball_segment_collides)),
        Some(formula!(ball_segment_penetrates)),
        Some(formula!(ball_segment_toi, vel)),
        Some(formula!(ball_segment_cast, vel)),
        Some(formula!(ball_segment_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-segment/Vec3",
        to_segment,
        &auburn::of::<Box3d, Segment, Vec3>(to_segment),
        &parry::of::<Cuboid, ParrySegment>(to_segment),
        Some(formula!(box_box_collides)),
        Some(formula!(box_box_penetrates)),
        Some(formula!(box_box_toi, vel)),
        Some(formula!(box_box_cast, vel)),
        Some(formula!(box_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-capsule/Vec3",
        to_capsule,
        &auburn::of::<Ball, Capsule, Vec3>(to_capsule),
        &parry::of::<ParryBall, ParryCapsule>(to_capsule),
        Some(formula!(ball_capsule_collides)),
        Some(formula!(ball_capsule_penetrates)),
        Some(formula!(ball_capsule_toi, vel)),
        Some(formula!(ball_capsule_cast, vel)),
        Some(formula!(ball_capsule_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-box/Vec3",
        capsule_to,
        &auburn::of::<Capsule, Box3d, Vec3>(capsule_to),
        &parry::of::<ParryCapsule, Cuboid>(capsule_to),
        Some(formula!(capsule_box_collides)),
        Some(formula!(capsule_box_penetrates)),
        Some(formula!(capsule_box_toi, vel)),
        Some(formula!(capsule_box_cast, vel)),
        Some(formula!(capsule_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-segment/Vec3",
        capsule_to_segment,
        &auburn::of::<Capsule, Segment, Vec3>(capsule_to_segment),
        &parry::of::<ParryCapsule, ParrySegment>(capsule_to_segment),
        Some(formula!(capsule_box_collides)),
        Some(formula!(capsule_box_penetrates)),
        Some(formula!(capsule_box_toi, vel)),
        Some(formula!(capsule_box_cast, vel)),
        Some(formula!(capsule_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-capsule/Vec3",
        capsules,
        &auburn::of::<Capsule, Capsule, Vec3>(capsules),
        &parry::of::<ParryCapsule, ParryCapsule>(capsules),
        Some(formula!(capsule_capsule_collides)),
        Some(formula!(capsule_capsule_penetrates)),
        Some(formula!(capsule_capsule_toi, vel)),
        Some(formula!(capsule_capsule_cast, vel)),
        Some(formula!(capsule_capsule_toi_and_exit, vel)),
    );
}

/// Shapes turned by a `Transform3d`.
fn turned(c: &mut Criterion) {
    use parry3d::shape::{
        Ball as ParryBall, Capsule as ParryCapsule, Cuboid, Segment as ParrySegment,
    };
    use segments_formula3d::*;
    let pairs = &pairs(true);

    // A ball against a segment or a capsule is a point against a capsule turned as it is. A box
    // or a capsule against a shape turned another way has no short formula.
    let to_segment = &reshaped(pairs, Kind::Solid, Kind::Segment);
    let to_capsule = &reshaped(pairs, Kind::Solid, Kind::Capsule);
    let capsule_to = &reshaped(pairs, Kind::Capsule, Kind::Solid);
    let capsule_to_segment = &reshaped(pairs, Kind::Capsule, Kind::Segment);
    let capsules = &reshaped(pairs, Kind::Capsule, Kind::Capsule);

    queries(
        c,
        "ball-segment/Transform3d",
        to_segment,
        &auburn::of::<Ball, Segment, Transform3d>(to_segment),
        &parry::of::<ParryBall, ParrySegment>(to_segment),
        Some(formula!(ball_turned_segment_collides)),
        Some(formula!(ball_turned_segment_penetrates)),
        Some(formula!(ball_turned_segment_toi, vel)),
        Some(formula!(ball_turned_segment_cast, vel)),
        Some(formula!(ball_turned_segment_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-segment/Transform3d",
        to_segment,
        &auburn::of::<Box3d, Segment, Transform3d>(to_segment),
        &parry::of::<Cuboid, ParrySegment>(to_segment),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "ball-capsule/Transform3d",
        to_capsule,
        &auburn::of::<Ball, Capsule, Transform3d>(to_capsule),
        &parry::of::<ParryBall, ParryCapsule>(to_capsule),
        Some(formula!(ball_turned_capsule_collides)),
        Some(formula!(ball_turned_capsule_penetrates)),
        Some(formula!(ball_turned_capsule_toi, vel)),
        Some(formula!(ball_turned_capsule_cast, vel)),
        Some(formula!(ball_turned_capsule_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-box/Transform3d",
        capsule_to,
        &auburn::of::<Capsule, Box3d, Transform3d>(capsule_to),
        &parry::of::<ParryCapsule, Cuboid>(capsule_to),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "capsule-segment/Transform3d",
        capsule_to_segment,
        &auburn::of::<Capsule, Segment, Transform3d>(capsule_to_segment),
        &parry::of::<ParryCapsule, ParrySegment>(capsule_to_segment),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "capsule-capsule/Transform3d",
        capsules,
        &auburn::of::<Capsule, Capsule, Transform3d>(capsules),
        &parry::of::<ParryCapsule, ParryCapsule>(capsules),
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
