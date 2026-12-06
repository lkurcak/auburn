//! auburn3d's queries of a polyhedron, `Poly3d`, next to parry3d's `ConvexPolyhedron`: against
//! what moves against a level's ramps and rocks, a point, a ball, a box and an upright capsule,
//! and against another of its kind, timed as the basic pairs are in `queries3d`.
//!
//! A benchmark of its own, as `segments3d` is, so that the basic pairs' has none of these pairs'
//! code. There is no formula: a game that wants one takes the separating axis test, as auburn
//! does but for two rocks, and for a ball's and a capsule's casts the slabs across the faces,
//! widened by the radius, and the edges and corners, rounded by it, as auburn does since #134.
//!
//! The pairs are the basic pairs' bodies, with `b`, and `a` in a pair of two of them, a
//! polyhedron of its body's half size, of two kinds: a ramp, with 6 vertices and 5 faces, and a
//! rock, the hull of 20 points drawn for each body. A capsule is upright in its frame, as in
//! `segments3d`. Its id says which:
//! `3d/<query>/<moving shape>-<ramp|rock>/<transformation>/<implementation>`, the transformation
//! being a `Vec3` position or a turned `Transform3d`. The ramp's and the rock's queries are the
//! same code, of the same types, so `diff-loops.py` names their loops by the type, `poly`.

#[allow(unused_macros, unused_imports)] // The formulas' macro: these pairs have none.
mod common;
#[allow(dead_code)] // The basic pairs' formulas: these pairs have none.
mod formula3d;
#[allow(dead_code)] // `of` and `point_and`: a polyhedron comes in more than one kind.
mod pairs3d;

use auburn3d::Vec3;
use auburn3d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};
use parry3d::shape::{
    Ball as ParryBall, Capsule as ParryCapsule, ConvexPolyhedron, Cuboid as ParryBox,
};

use common::Rng;
use formula3d::Body;
use pairs3d::auburn::Make as _;
use pairs3d::parry::Make as _;
use pairs3d::{Moving, Overlap, Pair, Queries, auburn, pairs, parry, queries};

/// A kind of polyhedron, made of a body's half size.
#[derive(Clone, Copy)]
enum Kind {
    /// A wedge that fills the body's box below the diagonal from its bottom at -x to its top at
    /// +x: a ramp rising along +x, with a floor, a slope, a back and two sides, two triangles.
    Ramp,
    /// The hull of 20 points in the body's box, each in a direction drawn for it, and at from 3/4
    /// to all of its half size along it: a rock, of 13 to 20 vertices, 18 on average, and 31
    /// faces. The draw is seeded by the body's position, so that auburn's rock and parry's are
    /// the same.
    Rock,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Ramp => "ramp",
            Kind::Rock => "rock",
        }
    }

    /// The points the polyhedron is the hull of, in its body's frame.
    fn points(self, body: &Body) -> Vec<Vec3> {
        let h = body.half_size;
        match self {
            Kind::Ramp => [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)]
                .into_iter()
                .flat_map(|(x, y)| [-1.0, 1.0].map(|z| Vec3::new(x, y, z) * h))
                .collect(),
            Kind::Rock => {
                let p = body.pos;
                let seed = [p.x, p.y, p.z]
                    .iter()
                    .fold(0, |seed, x| seed << 21 ^ u64::from(x.to_bits()));
                let mut rng = Rng::new(seed);
                (0..20)
                    .map(|_| {
                        let dir = loop {
                            let v = Vec3::new(
                                rng.range(-1.0, 1.0),
                                rng.range(-1.0, 1.0),
                                rng.range(-1.0, 1.0),
                            );
                            if (0.01..=1.0).contains(&v.length_squared()) {
                                break v.normalize();
                            }
                        };
                        dir * rng.range(0.75, 1.0) * h
                    })
                    .collect()
            }
        }
    }

    fn auburn(self) -> impl Fn(&Body) -> Poly3d {
        move |body: &Body| Poly3d::new(self.points(body))
    }

    fn parry(self) -> impl Fn(&Body) -> ConvexPolyhedron {
        move |body: &Body| {
            let points: Vec<_> = self
                .points(body)
                .iter()
                .map(|p| parry3d::math::Vector::new(p.x, p.y, p.z))
                .collect();
            ConvexPolyhedron::from_convex_hull(&points).expect("a polyhedron of volume")
        }
    }
}

/// The pairs again, with `a` upright: a capsule's core along y of its frame, as a character's.
fn upright(pairs: &[Pair]) -> Vec<Pair> {
    pairs
        .iter()
        .map(|pair| Pair {
            a: Body {
                half_size: pair.a.half_size * Vec3::Y,
                ..pair.a
            },
            b: Body { ..pair.b },
            vel: pair.vel,
        })
        .collect()
}

/// The five queries of one kind of pair, with no formula.
fn time(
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

/// Each shape against each kind of polyhedron, and two of a kind, under `T`.
fn polyhedra<T: auburn::Place + Transformation3d>(c: &mut Criterion, turned: bool, at: &str) {
    let pairs = &pairs(turned);
    let upright = &upright(pairs);
    for kind in [Kind::Ramp, Kind::Rock] {
        let id = |a: &str| format!("{a}-{}/{at}", kind.name());
        let (poly, parry_poly) = (&kind.auburn(), &kind.parry());
        time(
            c,
            &id("point"),
            pairs,
            &auburn::of_shapes::<_, _, T>(pairs, Point::make, poly),
            &parry::point_and_shape(pairs, parry_poly),
        );
        time(
            c,
            &id("ball"),
            pairs,
            &auburn::of_shapes::<_, _, T>(pairs, Ball::make, poly),
            &parry::of_shapes(pairs, ParryBall::make, parry_poly),
        );
        time(
            c,
            &id("box"),
            pairs,
            &auburn::of_shapes::<_, _, T>(pairs, Box3d::make, poly),
            &parry::of_shapes(pairs, ParryBox::make, parry_poly),
        );
        time(
            c,
            &id("capsule"),
            upright,
            &auburn::of_shapes::<_, _, T>(upright, Capsule::make, poly),
            &parry::of_shapes(upright, ParryCapsule::make, parry_poly),
        );
        time(
            c,
            &id(kind.name()),
            pairs,
            &auburn::of_shapes::<_, _, T>(pairs, poly, poly),
            &parry::of_shapes(pairs, parry_poly, parry_poly),
        );
    }
}

/// Polyhedra at `Vec3` positions, which don't turn: every ramp rises along +x.
fn at_positions(c: &mut Criterion) {
    polyhedra::<Vec3>(c, false, "Vec3");
}

/// Polyhedra turned by a `Transform3d`.
fn turned(c: &mut Criterion) {
    polyhedra::<Transform3d>(c, true, "Transform3d");
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = at_positions, turned
}
criterion_main!(benches);
