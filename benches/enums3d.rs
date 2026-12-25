//! auburn3d's pairs held in `Shape3d`s, as a game with shapes of more than one kind holds them,
//! next to parry3d's and the formulas a game would write by hand: the basic pairs of
//! `queries3d`, and the segments' and capsules' of `segments3d`, whose own types' times they are
//! to match.
//!
//! A benchmark of its own, so that the basic pairs' has none of these pairs' code, as
//! `segments3d` is: a `Shape3d` can be any shape, and its queries have every pair's code.
//!
//! Its id says which: `3d/<query>/<moving shape>-<other shape>/<transformation>/Shape3d/
//! <implementation>`, the shapes being the variants, and the transformation a `Vec3` position or
//! a turned `Transform3d`.
//!
//! A game with polyhedra and other shapes in one enum makes its own, as `Shape3d` has no
//! polyhedron. A character against a level held in the enum of `Shape3d`'s second example,
//! `Hitbox`, with the character by its own type, as a game's walker is, is timed as an upright
//! capsule against a box and a ramp, and a ball against a ramp:
//! `3d/<query>/<capsule-box|capsule-ramp|ball-ramp>/<transformation>/Hitbox/<implementation>`. The
//! pairs are `segments3d`'s and `polyhedra3d`'s, whose own types' times they are to match, the ramp
//! that wedge of its body's half size, so `diff-loops.py` names their loops by the type, `poly`.

mod common;
#[allow(dead_code)] // The basic pairs' formulas, some of which segments' pairs take as they are.
mod formula3d;
#[allow(dead_code)] // `auburn::Of`, of the shapes' own types, which these hold in enums.
mod pairs3d;
mod segments_formula3d;

use auburn3d::Vec3;
use auburn3d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};

use common::formula;
use formula3d::Body;
use pairs3d::{Kind, Moving, Overlap, Pair, Queries, auburn, pairs, parry, queries, reshaped};

/// The pairs as `Shape3d`s.
mod in_shape3d {
    use std::marker::PhantomData;

    use auburn3d::Vec3;
    use auburn3d::prelude::*;

    use crate::pairs3d::auburn::{Make, Place};
    use crate::pairs3d::{Pair, Queries};

    /// A shape that a `Shape3d` holds.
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

    impl Variant for Segment {
        fn variant(self) -> Shape3d {
            Shape3d::Segment(self)
        }
    }

    impl Variant for Capsule {
        fn variant(self) -> Shape3d {
            Shape3d::Capsule(self)
        }
    }

    /// A pair held in `Shape3d`s, of an `A` and a `B`, which its type names for the benchmark's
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

/// A character by its own type against a level held in a game's own enum of a `Shape3d` and a
/// polyhedron, as `Shape3d`'s second example is.
mod in_hitbox {
    use std::marker::PhantomData;

    use auburn3d::Vec3;
    use auburn3d::prelude::*;
    use auburn3d::shape::Primitive;

    use crate::formula3d::Body;
    use crate::pairs3d::auburn::{Make, Place};
    use crate::pairs3d::{Pair, Queries};

    /// `Shape3d`'s second example: two arms in each of `Shape`'s functions.
    pub enum Hitbox {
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

    impl From<Box3d> for Hitbox {
        fn from(box3d: Box3d) -> Self {
            Hitbox::Shape(Shape3d::Box3d(box3d))
        }
    }

    impl From<Poly3d> for Hitbox {
        fn from(poly: Poly3d) -> Self {
            Hitbox::Poly(poly)
        }
    }

    /// An `A` against a `B` held in a `Hitbox`, which its type names for the benchmark's id.
    pub struct Of<A, B, T> {
        a: A,
        at_a: T,
        b: Hitbox,
        at_b: T,
        vel: Vec3,
        shape: PhantomData<B>,
    }

    /// The pairs, with the shape that `make_b` makes of each `b`'s body, held.
    pub fn of<A: Make, B: Into<Hitbox>, T: Place>(
        pairs: &[Pair],
        make_b: impl Fn(&Body) -> B,
    ) -> Vec<Of<A, B, T>> {
        pairs
            .iter()
            .map(|pair| Of {
                a: A::make(&pair.a),
                at_a: T::place(&pair.a),
                b: make_b(&pair.b).into(),
                at_b: T::place(&pair.b),
                vel: pair.vel,
                shape: PhantomData,
            })
            .collect()
    }

    impl<A: Shape, B, T: Transformation3d> Queries for Of<A, B, T> {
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

/// The points of a ramp, as `polyhedra3d`'s: a wedge that fills the body's box below the diagonal
/// from its bottom at -x to its top at +x.
fn ramp(body: &Body) -> Vec<Vec3> {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)]
        .into_iter()
        .flat_map(|(x, y)| [-1.0, 1.0].map(|z| Vec3::new(x, y, z) * body.half_size))
        .collect()
}

fn auburn_ramp(body: &Body) -> Poly3d {
    Poly3d::new(ramp(body))
}

fn parry_ramp(body: &Body) -> parry3d::shape::ConvexPolyhedron {
    let points: Vec<_> = ramp(body)
        .iter()
        .map(|p| parry3d::math::Vector::new(p.x, p.y, p.z))
        .collect();
    parry3d::shape::ConvexPolyhedron::from_convex_hull(&points).expect("a polyhedron of volume")
}

/// The five queries of one kind of pair, with no formula.
fn without_formula(
    c: &mut Criterion,
    id: &str,
    pairs: &[Pair],
    auburn: &[impl Queries],
    parry: &[impl Queries],
) {
    queries(
        c,
        id,
        pairs,
        auburn,
        parry,
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
}

/// An upright capsule against a box and a ramp, and a ball against a ramp, under `T`, with the box
/// and the ramp held in `Hitbox`es.
fn against_a_level<T: auburn::Place + Transformation3d>(c: &mut Criterion, turned: bool, at: &str) {
    use auburn::Make as _;
    use parry::Make as _;
    use parry3d::shape::{Ball as ParryBall, Capsule as ParryCapsule, Cuboid};
    let pairs = &pairs(turned);
    let upright = &reshaped(pairs, Kind::Capsule, Kind::Solid);
    without_formula(
        c,
        &format!("capsule-box/{at}/Hitbox"),
        upright,
        &in_hitbox::of::<Capsule, _, T>(upright, Box3d::make),
        &parry::of::<ParryCapsule, Cuboid>(upright),
    );
    without_formula(
        c,
        &format!("capsule-ramp/{at}/Hitbox"),
        upright,
        &in_hitbox::of::<Capsule, _, T>(upright, auburn_ramp),
        &parry::of_shapes(upright, ParryCapsule::make, parry_ramp),
    );
    without_formula(
        c,
        &format!("ball-ramp/{at}/Hitbox"),
        pairs,
        &in_hitbox::of::<Ball, _, T>(pairs, auburn_ramp),
        &parry::of_shapes(pairs, ParryBall::make, parry_ramp),
    );
}

/// A character against a level at `Vec3` positions, which don't turn, and turned by a
/// `Transform3d`.
fn held_level(c: &mut Criterion) {
    against_a_level::<Vec3>(c, false, "Vec3");
    against_a_level::<Transform3d>(c, true, "Transform3d");
}

/// Shapes at `Vec3` positions, which don't turn.
fn at_positions(c: &mut Criterion) {
    use formula3d::*;
    use parry3d::shape::{
        Ball as ParryBall, Capsule as ParryCapsule, Cuboid, Segment as ParrySegment,
    };
    use segments_formula3d::*;
    let pairs = &pairs(false);

    queries(
        c,
        "point-ball/Vec3/Shape3d",
        pairs,
        &in_shape3d::of::<Point, Ball, Vec3>(pairs),
        &parry::point_and::<ParryBall>(pairs),
        Some(formula!(point_ball_collides)),
        Some(formula!(point_ball_penetrates)),
        Some(formula!(point_ball_toi, vel)),
        Some(formula!(point_ball_cast, vel)),
        Some(formula!(point_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "point-box/Vec3/Shape3d",
        pairs,
        &in_shape3d::of::<Point, Box3d, Vec3>(pairs),
        &parry::point_and::<Cuboid>(pairs),
        Some(formula!(point_box_collides)),
        Some(formula!(point_box_penetrates)),
        Some(formula!(point_box_toi, vel)),
        Some(formula!(point_box_cast, vel)),
        Some(formula!(point_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-ball/Vec3/Shape3d",
        pairs,
        &in_shape3d::of::<Ball, Ball, Vec3>(pairs),
        &parry::of::<ParryBall, ParryBall>(pairs),
        Some(formula!(ball_ball_collides)),
        Some(formula!(ball_ball_penetrates)),
        Some(formula!(ball_ball_toi, vel)),
        Some(formula!(ball_ball_cast, vel)),
        Some(formula!(ball_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-box/Vec3/Shape3d",
        pairs,
        &in_shape3d::of::<Ball, Box3d, Vec3>(pairs),
        &parry::of::<ParryBall, Cuboid>(pairs),
        Some(formula!(ball_box_collides)),
        Some(formula!(ball_box_penetrates)),
        Some(formula!(ball_box_toi, vel)),
        Some(formula!(ball_box_cast, vel)),
        Some(formula!(ball_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-box/Vec3/Shape3d",
        pairs,
        &in_shape3d::of::<Box3d, Box3d, Vec3>(pairs),
        &parry::of::<Cuboid, Cuboid>(pairs),
        Some(formula!(box_box_collides)),
        Some(formula!(box_box_penetrates)),
        Some(formula!(box_box_toi, vel)),
        Some(formula!(box_box_cast, vel)),
        Some(formula!(box_box_toi_and_exit, vel)),
    );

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
        "ball-segment/Vec3/Shape3d",
        to_segment,
        &in_shape3d::of::<Ball, Segment, Vec3>(to_segment),
        &parry::of::<ParryBall, ParrySegment>(to_segment),
        Some(formula!(ball_segment_collides)),
        Some(formula!(ball_segment_penetrates)),
        Some(formula!(ball_segment_toi, vel)),
        Some(formula!(ball_segment_cast, vel)),
        Some(formula!(ball_segment_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-segment/Vec3/Shape3d",
        to_segment,
        &in_shape3d::of::<Box3d, Segment, Vec3>(to_segment),
        &parry::of::<Cuboid, ParrySegment>(to_segment),
        Some(formula!(box_box_collides)),
        Some(formula!(box_box_penetrates)),
        Some(formula!(box_box_toi, vel)),
        Some(formula!(box_box_cast, vel)),
        Some(formula!(box_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-capsule/Vec3/Shape3d",
        to_capsule,
        &in_shape3d::of::<Ball, Capsule, Vec3>(to_capsule),
        &parry::of::<ParryBall, ParryCapsule>(to_capsule),
        Some(formula!(ball_capsule_collides)),
        Some(formula!(ball_capsule_penetrates)),
        Some(formula!(ball_capsule_toi, vel)),
        Some(formula!(ball_capsule_cast, vel)),
        Some(formula!(ball_capsule_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-box/Vec3/Shape3d",
        capsule_to,
        &in_shape3d::of::<Capsule, Box3d, Vec3>(capsule_to),
        &parry::of::<ParryCapsule, Cuboid>(capsule_to),
        Some(formula!(capsule_box_collides)),
        Some(formula!(capsule_box_penetrates)),
        Some(formula!(capsule_box_toi, vel)),
        Some(formula!(capsule_box_cast, vel)),
        Some(formula!(capsule_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-segment/Vec3/Shape3d",
        capsule_to_segment,
        &in_shape3d::of::<Capsule, Segment, Vec3>(capsule_to_segment),
        &parry::of::<ParryCapsule, ParrySegment>(capsule_to_segment),
        Some(formula!(capsule_box_collides)),
        Some(formula!(capsule_box_penetrates)),
        Some(formula!(capsule_box_toi, vel)),
        Some(formula!(capsule_box_cast, vel)),
        Some(formula!(capsule_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-capsule/Vec3/Shape3d",
        capsules,
        &in_shape3d::of::<Capsule, Capsule, Vec3>(capsules),
        &parry::of::<ParryCapsule, ParryCapsule>(capsules),
        Some(formula!(capsule_capsule_collides)),
        Some(formula!(capsule_capsule_penetrates)),
        Some(formula!(capsule_capsule_toi, vel)),
        Some(formula!(capsule_capsule_cast, vel)),
        Some(formula!(capsule_capsule_toi_and_exit, vel)),
    );
}

/// Shapes turned by a `Transform3d`. A ball turns as it is, so its formulas don't change; a
/// point or a ball against a turned box works in the box's frame.
fn turned(c: &mut Criterion) {
    use formula3d::*;
    use parry3d::shape::{
        Ball as ParryBall, Capsule as ParryCapsule, Cuboid, Segment as ParrySegment,
    };
    use segments_formula3d::*;
    let pairs = &pairs(true);

    queries(
        c,
        "point-ball/Transform3d/Shape3d",
        pairs,
        &in_shape3d::of::<Point, Ball, Transform3d>(pairs),
        &parry::point_and::<ParryBall>(pairs),
        Some(formula!(point_ball_collides)),
        Some(formula!(point_ball_penetrates)),
        Some(formula!(point_ball_toi, vel)),
        Some(formula!(point_ball_cast, vel)),
        Some(formula!(point_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "point-box/Transform3d/Shape3d",
        pairs,
        &in_shape3d::of::<Point, Box3d, Transform3d>(pairs),
        &parry::point_and::<Cuboid>(pairs),
        Some(formula!(point_turned_box_collides)),
        Some(formula!(point_turned_box_penetrates)),
        Some(formula!(point_turned_box_toi, vel)),
        Some(formula!(point_turned_box_cast, vel)),
        Some(formula!(point_turned_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-ball/Transform3d/Shape3d",
        pairs,
        &in_shape3d::of::<Ball, Ball, Transform3d>(pairs),
        &parry::of::<ParryBall, ParryBall>(pairs),
        Some(formula!(ball_ball_collides)),
        Some(formula!(ball_ball_penetrates)),
        Some(formula!(ball_ball_toi, vel)),
        Some(formula!(ball_ball_cast, vel)),
        Some(formula!(ball_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-box/Transform3d/Shape3d",
        pairs,
        &in_shape3d::of::<Ball, Box3d, Transform3d>(pairs),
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
        "box-box/Transform3d/Shape3d",
        pairs,
        &in_shape3d::of::<Box3d, Box3d, Transform3d>(pairs),
        &parry::of::<Cuboid, Cuboid>(pairs),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );

    // A ball against a segment or a capsule is a point against a capsule turned as it is. A box
    // or a capsule against a shape turned another way has no short formula.
    let to_segment = &reshaped(pairs, Kind::Solid, Kind::Segment);
    let to_capsule = &reshaped(pairs, Kind::Solid, Kind::Capsule);
    let capsule_to = &reshaped(pairs, Kind::Capsule, Kind::Solid);
    let capsule_to_segment = &reshaped(pairs, Kind::Capsule, Kind::Segment);
    let capsules = &reshaped(pairs, Kind::Capsule, Kind::Capsule);

    queries(
        c,
        "ball-segment/Transform3d/Shape3d",
        to_segment,
        &in_shape3d::of::<Ball, Segment, Transform3d>(to_segment),
        &parry::of::<ParryBall, ParrySegment>(to_segment),
        Some(formula!(ball_turned_segment_collides)),
        Some(formula!(ball_turned_segment_penetrates)),
        Some(formula!(ball_turned_segment_toi, vel)),
        Some(formula!(ball_turned_segment_cast, vel)),
        Some(formula!(ball_turned_segment_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-segment/Transform3d/Shape3d",
        to_segment,
        &in_shape3d::of::<Box3d, Segment, Transform3d>(to_segment),
        &parry::of::<Cuboid, ParrySegment>(to_segment),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "ball-capsule/Transform3d/Shape3d",
        to_capsule,
        &in_shape3d::of::<Ball, Capsule, Transform3d>(to_capsule),
        &parry::of::<ParryBall, ParryCapsule>(to_capsule),
        Some(formula!(ball_turned_capsule_collides)),
        Some(formula!(ball_turned_capsule_penetrates)),
        Some(formula!(ball_turned_capsule_toi, vel)),
        Some(formula!(ball_turned_capsule_cast, vel)),
        Some(formula!(ball_turned_capsule_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-box/Transform3d/Shape3d",
        capsule_to,
        &in_shape3d::of::<Capsule, Box3d, Transform3d>(capsule_to),
        &parry::of::<ParryCapsule, Cuboid>(capsule_to),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "capsule-segment/Transform3d/Shape3d",
        capsule_to_segment,
        &in_shape3d::of::<Capsule, Segment, Transform3d>(capsule_to_segment),
        &parry::of::<ParryCapsule, ParrySegment>(capsule_to_segment),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec3>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "capsule-capsule/Transform3d/Shape3d",
        capsules,
        &in_shape3d::of::<Capsule, Capsule, Transform3d>(capsules),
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
    targets = at_positions, turned, held_level
}
criterion_main!(benches);
