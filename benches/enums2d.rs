//! auburn2d's pairs held in `Shape2d`s, as a game with shapes of more than one kind holds them,
//! next to parry2d's and the formulas a game would write by hand: the basic pairs of
//! `queries2d`, and the segments' and capsules' of `segments2d`, whose own types' times they are
//! to match.
//!
//! A benchmark of its own, so that the basic pairs' has none of these pairs' code, as
//! `segments2d` is: a `Shape2d` can be any shape, and its queries have every pair's code.
//!
//! Its id says which: `2d/<query>/<moving shape>-<other shape>/<transformation>/Shape2d/
//! <implementation>`, the shapes being the variants, and the transformation a `Vec2` position or
//! a turned `Transform2d`.
//!
//! A game with polygons and other shapes in one enum makes its own, as `Shape2d` has no polygon:
//! a ball against a ramp, and two hulls, held in the enum of `Shape2d`'s second example,
//! `Hitbox`, are timed beside the same pairs by their own types, whose times they are to match:
//! `2d/<query>/<ball-ramp|hull-hull>/<transformation>/Hitbox/<implementation>`, and the same
//! without `/Hitbox`. There is no formula: a game's would be the separating axis test, as
//! auburn's is. The pairs' `b` and a hull's `a` are a polygon of its body's half size, as
//! `polyhedra3d`'s are, so `diff-loops.py` names their loops by the type, `poly`.

mod common;
#[allow(dead_code)] // The basic pairs' formulas, of which segments' pairs take some.
mod formula2d;
#[allow(dead_code)] // `auburn::Of`, of the shapes' own types, which these hold in `Shape2d`s.
mod pairs2d;
mod segments_formula2d;

use auburn2d::Vec2;
use auburn2d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};

use common::formula;
use formula2d::Body;
use pairs2d::{Kind, Moving, Overlap, Pair, Queries, auburn, pairs, parry, queries, reshaped};

/// The pairs as `Shape2d`s.
mod in_shape2d {
    use std::marker::PhantomData;

    use auburn2d::Vec2;
    use auburn2d::prelude::*;

    use crate::pairs2d::auburn::{Make, Place};
    use crate::pairs2d::{Pair, Queries};

    /// A shape that a `Shape2d` holds.
    pub trait Variant: Make {
        fn variant(self) -> Shape2d;
    }

    impl Variant for Point {
        fn variant(self) -> Shape2d {
            Shape2d::Point(self)
        }
    }

    impl Variant for Ball {
        fn variant(self) -> Shape2d {
            Shape2d::Ball(self)
        }
    }

    impl Variant for Box2d {
        fn variant(self) -> Shape2d {
            Shape2d::Box2d(self)
        }
    }

    impl Variant for Segment {
        fn variant(self) -> Shape2d {
            Shape2d::Segment(self)
        }
    }

    impl Variant for Capsule {
        fn variant(self) -> Shape2d {
            Shape2d::Capsule(self)
        }
    }

    /// A pair held in `Shape2d`s, of an `A` and a `B`, which its type names for the benchmark's
    /// id.
    pub struct Of<A, B, T> {
        a: Shape2d,
        at_a: T,
        b: Shape2d,
        at_b: T,
        vel: Vec2,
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

    impl<A, B, T: Transformation2d> Queries for Of<A, B, T> {
        #[inline(always)]
        fn collides(&self) -> bool {
            self.a.at(&self.at_a).collides(&self.b.at(&self.at_b))
        }

        #[inline(always)]
        fn penetrates(&self) -> Option<Vec2> {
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

/// The pairs held in a game's own enum of a `Shape2d` and a polygon, as `Shape2d`'s second example
/// is.
mod in_hitbox {
    use std::marker::PhantomData;

    use auburn2d::Vec2;
    use auburn2d::prelude::*;
    use auburn2d::shape::Primitive;

    use crate::formula2d::Body;
    use crate::pairs2d::auburn::Place;
    use crate::pairs2d::{Pair, Queries};

    /// `Shape2d`'s second example: two arms in each of `Shape`'s functions.
    pub enum Hitbox {
        Shape(Shape2d),
        Poly(Poly2d),
    }

    impl Shape for Hitbox {
        fn support(&self, dir: Vec2) -> Vec2 {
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

    impl From<Ball> for Hitbox {
        fn from(ball: Ball) -> Self {
            Hitbox::Shape(Shape2d::Ball(ball))
        }
    }

    impl From<Poly2d> for Hitbox {
        fn from(poly: Poly2d) -> Self {
            Hitbox::Poly(poly)
        }
    }

    /// A pair held in `Hitbox`es, of an `A` and a `B`, which its type names for the benchmark's
    /// id.
    pub struct Of<A, B, T> {
        a: Hitbox,
        at_a: T,
        b: Hitbox,
        at_b: T,
        vel: Vec2,
        shapes: PhantomData<(A, B)>,
    }

    /// The pairs, with the shapes that `make_a` and `make_b` make of their bodies, held.
    pub fn of_shapes<A: Into<Hitbox>, B: Into<Hitbox>, T: Place>(
        pairs: &[Pair],
        make_a: impl Fn(&Body) -> A,
        make_b: impl Fn(&Body) -> B,
    ) -> Vec<Of<A, B, T>> {
        pairs
            .iter()
            .map(|pair| Of {
                a: make_a(&pair.a).into(),
                at_a: T::place(&pair.a),
                b: make_b(&pair.b).into(),
                at_b: T::place(&pair.b),
                vel: pair.vel,
                shapes: PhantomData,
            })
            .collect()
    }

    impl<A, B, T: Transformation2d> Queries for Of<A, B, T> {
        #[inline(always)]
        fn collides(&self) -> bool {
            self.a.at(&self.at_a).collides(&self.b.at(&self.at_b))
        }

        #[inline(always)]
        fn penetrates(&self) -> Option<Vec2> {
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

/// A kind of polygon, made of a body's half size.
#[derive(Clone, Copy)]
enum Polygon {
    /// The triangle that fills the body's box below the diagonal from its bottom at -x to its top
    /// at +x: a ramp rising along +x.
    Ramp,
    /// A pentagon in the body's box, its corners a fifth of a turn apart on the ellipse in it, the
    /// first at its top: a hull.
    Hull,
}

impl Polygon {
    /// Its vertices, counterclockwise, in its body's frame.
    fn points(self, body: &Body) -> Vec<Vec2> {
        let h = body.half_size;
        match self {
            Polygon::Ramp => vec![Vec2::new(-h.x, -h.y), Vec2::new(h.x, -h.y), h],
            Polygon::Hull => Poly2d::regular(5, 1.0)
                .points
                .iter()
                .map(|&p| p * h)
                .collect(),
        }
    }

    fn auburn(self) -> impl Fn(&Body) -> Poly2d {
        move |body: &Body| Poly2d::new(self.points(body))
    }

    fn parry(self) -> impl Fn(&Body) -> parry2d::shape::ConvexPolygon {
        move |body: &Body| {
            let points: Vec<_> = self
                .points(body)
                .iter()
                .map(|p| parry2d::math::Vector::new(p.x, p.y))
                .collect();
            parry2d::shape::ConvexPolygon::from_convex_hull(&points).expect("a polygon of area")
        }
    }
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
        None::<Overlap<Option<Vec2>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
}

/// A ball against a ramp, and two hulls, under `T`: held in `Hitbox`es, and by their own types.
fn polygons<T: auburn::Place + Transformation2d>(c: &mut Criterion, turned: bool, at: &str) {
    use auburn::Make as _;
    use parry::Make as _;
    use parry2d::shape::Ball as ParryBall;
    let pairs = &pairs(turned);
    let (ramp, parry_ramp) = (&Polygon::Ramp.auburn(), &Polygon::Ramp.parry());
    let (hull, parry_hull) = (&Polygon::Hull.auburn(), &Polygon::Hull.parry());

    let id = format!("ball-ramp/{at}");
    let parry = &parry::of_shapes(pairs, ParryBall::make, parry_ramp);
    let held = &in_hitbox::of_shapes::<_, _, T>(pairs, Ball::make, ramp);
    without_formula(c, &format!("{id}/Hitbox"), pairs, held, parry);
    let own = &auburn::of_shapes::<_, _, T>(pairs, Ball::make, ramp);
    without_formula(c, &id, pairs, own, parry);

    let id = format!("hull-hull/{at}");
    let parry = &parry::of_shapes(pairs, parry_hull, parry_hull);
    let held = &in_hitbox::of_shapes::<_, _, T>(pairs, hull, hull);
    without_formula(c, &format!("{id}/Hitbox"), pairs, held, parry);
    let own = &auburn::of_shapes::<_, _, T>(pairs, hull, hull);
    without_formula(c, &id, pairs, own, parry);
}

/// Polygons at `Vec2` positions, which don't turn, and turned by a `Transform2d`.
fn held_polygons(c: &mut Criterion) {
    polygons::<Vec2>(c, false, "Vec2");
    polygons::<Transform2d>(c, true, "Transform2d");
}

/// Shapes at `Vec2` positions, which don't turn.
fn at_positions(c: &mut Criterion) {
    use formula2d::*;
    use parry2d::shape::{
        Ball as ParryBall, Capsule as ParryCapsule, Cuboid, Segment as ParrySegment,
    };
    use segments_formula2d::*;
    let pairs = &pairs(false);

    queries(
        c,
        "point-ball/Vec2/Shape2d",
        pairs,
        &in_shape2d::of::<Point, Ball, Vec2>(pairs),
        &parry::point_and::<ParryBall>(pairs),
        Some(formula!(point_ball_collides)),
        Some(formula!(point_ball_penetrates)),
        Some(formula!(point_ball_toi, vel)),
        Some(formula!(point_ball_cast, vel)),
        Some(formula!(point_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "point-box/Vec2/Shape2d",
        pairs,
        &in_shape2d::of::<Point, Box2d, Vec2>(pairs),
        &parry::point_and::<Cuboid>(pairs),
        Some(formula!(point_box_collides)),
        Some(formula!(point_box_penetrates)),
        Some(formula!(point_box_toi, vel)),
        Some(formula!(point_box_cast, vel)),
        Some(formula!(point_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-ball/Vec2/Shape2d",
        pairs,
        &in_shape2d::of::<Ball, Ball, Vec2>(pairs),
        &parry::of::<ParryBall, ParryBall>(pairs),
        Some(formula!(ball_ball_collides)),
        Some(formula!(ball_ball_penetrates)),
        Some(formula!(ball_ball_toi, vel)),
        Some(formula!(ball_ball_cast, vel)),
        Some(formula!(ball_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-box/Vec2/Shape2d",
        pairs,
        &in_shape2d::of::<Ball, Box2d, Vec2>(pairs),
        &parry::of::<ParryBall, Cuboid>(pairs),
        Some(formula!(ball_box_collides)),
        Some(formula!(ball_box_penetrates)),
        Some(formula!(ball_box_toi, vel)),
        Some(formula!(ball_box_cast, vel)),
        Some(formula!(ball_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-box/Vec2/Shape2d",
        pairs,
        &in_shape2d::of::<Box2d, Box2d, Vec2>(pairs),
        &parry::of::<Cuboid, Cuboid>(pairs),
        Some(formula!(box_box_collides)),
        Some(formula!(box_box_penetrates)),
        Some(formula!(box_box_toi, vel)),
        Some(formula!(box_box_cast, vel)),
        Some(formula!(box_box_toi_and_exit, vel)),
    );

    // As in `segments2d`: a segment lies along x or y, as a level's floors and walls, and a
    // capsule along y, as a character. So a capsule's pairs are a point against a rounded box,
    // and a ball against a segment, or a box, is a ball against a box, or two boxes.
    let to_segment = &reshaped(pairs, Kind::Solid, Kind::Segment);
    let to_capsule = &reshaped(pairs, Kind::Solid, Kind::Capsule);
    let capsule_to = &reshaped(pairs, Kind::Capsule, Kind::Solid);
    let capsule_to_segment = &reshaped(pairs, Kind::Capsule, Kind::Segment);
    let capsules = &reshaped(pairs, Kind::Capsule, Kind::Capsule);

    queries(
        c,
        "point-segment/Vec2/Shape2d",
        to_segment,
        &in_shape2d::of::<Point, Segment, Vec2>(to_segment),
        &parry::point_and::<ParrySegment>(to_segment),
        Some(formula!(point_segment_collides)),
        Some(formula!(point_segment_penetrates)),
        Some(formula!(point_segment_toi, vel)),
        Some(formula!(point_segment_cast, vel)),
        Some(formula!(point_segment_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-segment/Vec2/Shape2d",
        to_segment,
        &in_shape2d::of::<Ball, Segment, Vec2>(to_segment),
        &parry::of::<ParryBall, ParrySegment>(to_segment),
        Some(formula!(ball_box_collides)),
        Some(formula!(ball_box_penetrates)),
        Some(formula!(ball_box_toi, vel)),
        Some(formula!(ball_box_cast, vel)),
        Some(formula!(ball_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-segment/Vec2/Shape2d",
        to_segment,
        &in_shape2d::of::<Box2d, Segment, Vec2>(to_segment),
        &parry::of::<Cuboid, ParrySegment>(to_segment),
        Some(formula!(box_box_collides)),
        Some(formula!(box_box_penetrates)),
        Some(formula!(box_box_toi, vel)),
        Some(formula!(box_box_cast, vel)),
        Some(formula!(box_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-capsule/Vec2/Shape2d",
        to_capsule,
        &in_shape2d::of::<Ball, Capsule, Vec2>(to_capsule),
        &parry::of::<ParryBall, ParryCapsule>(to_capsule),
        Some(formula!(ball_capsule_collides)),
        Some(formula!(ball_capsule_penetrates)),
        Some(formula!(ball_capsule_toi, vel)),
        Some(formula!(ball_capsule_cast, vel)),
        Some(formula!(ball_capsule_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-box/Vec2/Shape2d",
        capsule_to,
        &in_shape2d::of::<Capsule, Box2d, Vec2>(capsule_to),
        &parry::of::<ParryCapsule, Cuboid>(capsule_to),
        Some(formula!(capsule_box_collides)),
        Some(formula!(capsule_box_penetrates)),
        Some(formula!(capsule_box_toi, vel)),
        Some(formula!(capsule_box_cast, vel)),
        Some(formula!(capsule_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-segment/Vec2/Shape2d",
        capsule_to_segment,
        &in_shape2d::of::<Capsule, Segment, Vec2>(capsule_to_segment),
        &parry::of::<ParryCapsule, ParrySegment>(capsule_to_segment),
        Some(formula!(capsule_box_collides)),
        Some(formula!(capsule_box_penetrates)),
        Some(formula!(capsule_box_toi, vel)),
        Some(formula!(capsule_box_cast, vel)),
        Some(formula!(capsule_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-capsule/Vec2/Shape2d",
        capsules,
        &in_shape2d::of::<Capsule, Capsule, Vec2>(capsules),
        &parry::of::<ParryCapsule, ParryCapsule>(capsules),
        Some(formula!(capsule_capsule_collides)),
        Some(formula!(capsule_capsule_penetrates)),
        Some(formula!(capsule_capsule_toi, vel)),
        Some(formula!(capsule_capsule_cast, vel)),
        Some(formula!(capsule_capsule_toi_and_exit, vel)),
    );
}

/// Shapes turned by a `Transform2d`, as in `queries2d`.
fn turned(c: &mut Criterion) {
    use formula2d::*;
    use parry2d::shape::{
        Ball as ParryBall, Capsule as ParryCapsule, Cuboid, Segment as ParrySegment,
    };
    use segments_formula2d::*;
    let pairs = &pairs(true);

    queries(
        c,
        "point-ball/Transform2d/Shape2d",
        pairs,
        &in_shape2d::of::<Point, Ball, Transform2d>(pairs),
        &parry::point_and::<ParryBall>(pairs),
        Some(formula!(point_ball_collides)),
        Some(formula!(point_ball_penetrates)),
        Some(formula!(point_ball_toi, vel)),
        Some(formula!(point_ball_cast, vel)),
        Some(formula!(point_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "point-box/Transform2d/Shape2d",
        pairs,
        &in_shape2d::of::<Point, Box2d, Transform2d>(pairs),
        &parry::point_and::<Cuboid>(pairs),
        Some(formula!(point_turned_box_collides)),
        Some(formula!(point_turned_box_penetrates)),
        Some(formula!(point_turned_box_toi, vel)),
        Some(formula!(point_turned_box_cast, vel)),
        Some(formula!(point_turned_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-ball/Transform2d/Shape2d",
        pairs,
        &in_shape2d::of::<Ball, Ball, Transform2d>(pairs),
        &parry::of::<ParryBall, ParryBall>(pairs),
        Some(formula!(ball_ball_collides)),
        Some(formula!(ball_ball_penetrates)),
        Some(formula!(ball_ball_toi, vel)),
        Some(formula!(ball_ball_cast, vel)),
        Some(formula!(ball_ball_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-box/Transform2d/Shape2d",
        pairs,
        &in_shape2d::of::<Ball, Box2d, Transform2d>(pairs),
        &parry::of::<ParryBall, Cuboid>(pairs),
        Some(formula!(ball_turned_box_collides)),
        Some(formula!(ball_turned_box_penetrates)),
        Some(formula!(ball_turned_box_toi, vel)),
        Some(formula!(ball_turned_box_cast, vel)),
        Some(formula!(ball_turned_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-box/Transform2d/Shape2d",
        pairs,
        &in_shape2d::of::<Box2d, Box2d, Transform2d>(pairs),
        &parry::of::<Cuboid, Cuboid>(pairs),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec2>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );

    // As in `segments2d`: a ball against a segment or a capsule is a ball against a rounded box
    // in its frame, and a point against a segment where their lines cross. A box or a capsule
    // against a shape turned another way has no short formula.
    let to_segment = &reshaped(pairs, Kind::Solid, Kind::Segment);
    let to_capsule = &reshaped(pairs, Kind::Solid, Kind::Capsule);
    let capsule_to = &reshaped(pairs, Kind::Capsule, Kind::Solid);
    let capsule_to_segment = &reshaped(pairs, Kind::Capsule, Kind::Segment);
    let capsules = &reshaped(pairs, Kind::Capsule, Kind::Capsule);

    queries(
        c,
        "point-segment/Transform2d/Shape2d",
        to_segment,
        &in_shape2d::of::<Point, Segment, Transform2d>(to_segment),
        &parry::point_and::<ParrySegment>(to_segment),
        Some(formula!(point_turned_segment_collides)),
        Some(formula!(point_turned_segment_penetrates)),
        Some(formula!(point_turned_segment_toi, vel)),
        Some(formula!(point_turned_segment_cast, vel)),
        Some(formula!(point_turned_segment_toi_and_exit, vel)),
    );
    queries(
        c,
        "ball-segment/Transform2d/Shape2d",
        to_segment,
        &in_shape2d::of::<Ball, Segment, Transform2d>(to_segment),
        &parry::of::<ParryBall, ParrySegment>(to_segment),
        Some(formula!(ball_turned_box_collides)),
        Some(formula!(ball_turned_box_penetrates)),
        Some(formula!(ball_turned_box_toi, vel)),
        Some(formula!(ball_turned_box_cast, vel)),
        Some(formula!(ball_turned_box_toi_and_exit, vel)),
    );
    queries(
        c,
        "box-segment/Transform2d/Shape2d",
        to_segment,
        &in_shape2d::of::<Box2d, Segment, Transform2d>(to_segment),
        &parry::of::<Cuboid, ParrySegment>(to_segment),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec2>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "ball-capsule/Transform2d/Shape2d",
        to_capsule,
        &in_shape2d::of::<Ball, Capsule, Transform2d>(to_capsule),
        &parry::of::<ParryBall, ParryCapsule>(to_capsule),
        Some(formula!(ball_turned_capsule_collides)),
        Some(formula!(ball_turned_capsule_penetrates)),
        Some(formula!(ball_turned_capsule_toi, vel)),
        Some(formula!(ball_turned_capsule_cast, vel)),
        Some(formula!(ball_turned_capsule_toi_and_exit, vel)),
    );
    queries(
        c,
        "capsule-box/Transform2d/Shape2d",
        capsule_to,
        &in_shape2d::of::<Capsule, Box2d, Transform2d>(capsule_to),
        &parry::of::<ParryCapsule, Cuboid>(capsule_to),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec2>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "capsule-segment/Transform2d/Shape2d",
        capsule_to_segment,
        &in_shape2d::of::<Capsule, Segment, Transform2d>(capsule_to_segment),
        &parry::of::<ParryCapsule, ParrySegment>(capsule_to_segment),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec2>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
    queries(
        c,
        "capsule-capsule/Transform2d/Shape2d",
        capsules,
        &in_shape2d::of::<Capsule, Capsule, Transform2d>(capsules),
        &parry::of::<ParryCapsule, ParryCapsule>(capsules),
        None::<Overlap<bool>>,
        None::<Overlap<Option<Vec2>>>,
        None::<Moving<Option<f32>>>,
        None::<Moving<Option<CastHit>>>,
        None::<Moving<Option<(f32, f32)>>>,
    );
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = at_positions, turned, held_polygons
}
criterion_main!(benches);
