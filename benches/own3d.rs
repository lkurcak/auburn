//! auburn3d's queries of a game's own shapes, by their support functions alone, next to parry3d's
//! of the same shapes: a ball and a box of the game's own, against a box and against each other,
//! timed as the basic pairs are in `queries3d`.
//!
//! A game's own shape is what takes GJK, EPA and the ray cast, and the steps at a curve since
//! #185: auburn can't see into its support function, so it takes the shape's core as one that can
//! be curved, as a ball's is, and brings the normal and the point to where the support points hold
//! them. Its ball is the randomized suites' `Round`, and its box a box by its support function.
//!
//! A benchmark of its own, as `polyhedra3d` is, so that the basic pairs' has none of these pairs'
//! code. There is no formula: a game that has one has a built-in shape, as `queries3d`'s ball and
//! box are. parry takes the same shapes by its `SupportMap`, through the queries of two support
//! maps in `parry3d::query::details`, which its own dispatcher calls for two shapes it has no
//! formula for, with the poses taken as its `query` functions take them.
//!
//! Its id says which: `3d/<query>/<own_ball|own_box>-<box|own_ball|own_box>/<transformation>/
//! <implementation>`, `box` being the built-in one, and the transformation a `Vec3` position or a
//! turned `Transform3d`.

#[allow(unused_macros, unused_imports)] // The formulas' macro: these pairs have none.
mod common;
#[allow(dead_code)] // The basic pairs' formulas: these pairs have none.
mod formula3d;
#[allow(dead_code)] // parry's built-in shapes: these pairs take their own.
mod pairs3d;

use auburn3d::Vec3;
use auburn3d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};

use formula3d::Body;
use pairs3d::auburn::Make as _;
use pairs3d::{Moving, Overlap, Pair, Queries, auburn, pairs, queries};

/// A ball of the game's own, of its body's radius, by its support function alone.
#[derive(Clone, Copy)]
struct OwnBall(f32);

impl OwnBall {
    fn make(body: &Body) -> Self {
        Self(body.radius)
    }
}

impl Shape for OwnBall {
    fn support(&self, dir: Vec3) -> Vec3 {
        dir.normalize_or_zero() * self.0
    }
}

/// A box of the game's own, of its body's half size, by its support function alone.
#[derive(Clone, Copy)]
struct OwnBox(Vec3);

impl OwnBox {
    fn make(body: &Body) -> Self {
        Self(body.half_size)
    }
}

impl Shape for OwnBox {
    fn support(&self, dir: Vec3) -> Vec3 {
        self.0.copysign(dir)
    }
}

/// The pairs as parry's support maps and poses, with its answers in auburn's terms.
mod parry {
    use auburn3d::Vec3;
    use auburn3d::prelude::CastHit;
    use parry3d::math::{Pose, Rotation, Vector};
    use parry3d::query::details::{
        cast_shapes_support_map_support_map, contact_support_map_support_map,
        intersection_test_support_map_support_map,
    };
    use parry3d::query::{ShapeCastHit, ShapeCastOptions};
    use parry3d::shape::{Cuboid, SupportMap};

    use super::{OwnBall, OwnBox};
    use crate::formula3d::Body;
    use crate::pairs3d::{Pair, Queries};

    fn to_parry(v: Vec3) -> Vector {
        Vector::new(v.x, v.y, v.z)
    }

    fn from_parry(v: Vector) -> Vec3 {
        Vec3::new(v.x, v.y, v.z)
    }

    fn pose(body: &Body) -> Pose {
        let [x, y, z, w] = body.rot.to_array();
        Pose::from_parts(to_parry(body.pos), Rotation::from_xyzw(x, y, z, w))
    }

    impl SupportMap for OwnBall {
        fn local_support_point(&self, dir: Vector) -> Vector {
            dir.normalize_or_zero() * self.0
        }
    }

    impl SupportMap for OwnBox {
        fn local_support_point(&self, dir: Vector) -> Vector {
            to_parry(self.0).copysign(dir)
        }
    }

    /// A shape that parry takes by its support map, and how far it reaches from its center.
    pub trait Make: SupportMap {
        fn make(body: &Body) -> Self;
        fn reach(&self) -> f32;
    }

    impl Make for OwnBall {
        fn make(body: &Body) -> Self {
            OwnBall::make(body)
        }

        fn reach(&self) -> f32 {
            self.0
        }
    }

    impl Make for OwnBox {
        fn make(body: &Body) -> Self {
            OwnBox::make(body)
        }

        fn reach(&self) -> f32 {
            self.0.length()
        }
    }

    /// parry's own box, which it takes by its support map too, against a shape of the game's.
    impl Make for Cuboid {
        fn make(body: &Body) -> Self {
            Cuboid::new(to_parry(body.half_size))
        }

        fn reach(&self) -> f32 {
            self.half_extents.length()
        }
    }

    /// The options for a time alone, without how the shapes touch.
    fn toi_only() -> ShapeCastOptions {
        ShapeCastOptions {
            compute_impact_geometry_on_penetration: false,
            ..ShapeCastOptions::default()
        }
    }

    pub struct Of<A, B> {
        a: A,
        pose_a: Pose,
        b: B,
        pose_b: Pose,
        vel: Vector,
        /// A distance that takes `a` past `b` from where they first touch, whichever way it
        /// moves: both shapes' diameters together.
        reach: f32,
    }

    pub fn of<A: Make, B: Make>(pairs: &[Pair]) -> Vec<Of<A, B>> {
        pairs
            .iter()
            .map(|pair| {
                let (a, b) = (A::make(&pair.a), B::make(&pair.b));
                Of {
                    reach: 2.0 * (a.reach() + b.reach()),
                    a,
                    pose_a: pose(&pair.a),
                    b,
                    pose_b: pose(&pair.b),
                    vel: to_parry(pair.vel),
                }
            })
            .collect()
    }

    impl<A: SupportMap, B: SupportMap> Of<A, B> {
        /// `a` cast from `pose_a` at `vel`, in `a`'s frame, as `query::cast_shapes` takes it.
        fn shape_cast(
            &self,
            pose_a: &Pose,
            vel: Vector,
            options: ShapeCastOptions,
        ) -> Option<ShapeCastHit> {
            let pos12 = pose_a.inv_mul(&self.pose_b);
            let vel12 = pose_a.rotation.inverse() * -vel;
            cast_shapes_support_map_support_map(&pos12, vel12, &self.a, &self.b, options)
        }
    }

    impl<A: SupportMap, B: SupportMap> Queries for Of<A, B> {
        #[inline(always)]
        fn collides(&self) -> bool {
            let pos12 = self.pose_a.inv_mul(&self.pose_b);
            intersection_test_support_map_support_map(&pos12, &self.a, &self.b)
        }

        #[inline(always)]
        fn penetrates(&self) -> Option<Vec3> {
            let pos12 = self.pose_a.inv_mul(&self.pose_b);
            // It can give shapes a hair apart as touching.
            let mut contact = contact_support_map_support_map(&pos12, &self.a, &self.b, 0.0)
                .filter(|contact| contact.dist <= 0.0)?;
            contact.transform_by_mut(&self.pose_a, &self.pose_b);
            Some(from_parry(contact.normal1 * contact.dist))
        }

        #[inline(always)]
        fn toi(&self) -> Option<f32> {
            self.shape_cast(&self.pose_a, self.vel, toi_only())
                .map(|hit| hit.time_of_impact)
        }

        #[inline(always)]
        fn cast(&self) -> Option<CastHit> {
            let hit = self.shape_cast(&self.pose_a, self.vel, ShapeCastOptions::default())?;
            Some(CastHit {
                time: hit.time_of_impact,
                normal: from_parry(self.pose_b.transform_vector(hit.normal2)),
                point: from_parry(self.pose_b.transform_point(hit.witness2)),
            })
        }

        /// parry has no exit: it is a second cast, back from where `a` is past `b`.
        #[inline(always)]
        fn toi_and_exit(&self) -> Option<(f32, f32)> {
            let entry = self.toi()?;
            let past = entry + self.reach / self.vel.length();
            let from = self.pose_a.append_translation(self.vel * past);
            let back = self.shape_cast(&from, -self.vel, toi_only())?;
            Some((entry, past - back.time_of_impact))
        }
    }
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

/// The game's own ball and box against a box, and against each other, under `T`.
fn own<T: auburn::Place + Transformation3d>(c: &mut Criterion, turned: bool, at: &str) {
    let pairs = &pairs(turned);
    let id = |pair: &str| format!("{pair}/{at}");
    time(
        c,
        &id("own_ball-box"),
        pairs,
        &auburn::of_shapes::<_, _, T>(pairs, OwnBall::make, Box3d::make),
        &parry::of::<OwnBall, parry3d::shape::Cuboid>(pairs),
    );
    time(
        c,
        &id("own_box-box"),
        pairs,
        &auburn::of_shapes::<_, _, T>(pairs, OwnBox::make, Box3d::make),
        &parry::of::<OwnBox, parry3d::shape::Cuboid>(pairs),
    );
    time(
        c,
        &id("own_ball-own_ball"),
        pairs,
        &auburn::of_shapes::<_, _, T>(pairs, OwnBall::make, OwnBall::make),
        &parry::of::<OwnBall, OwnBall>(pairs),
    );
    time(
        c,
        &id("own_ball-own_box"),
        pairs,
        &auburn::of_shapes::<_, _, T>(pairs, OwnBall::make, OwnBox::make),
        &parry::of::<OwnBall, OwnBox>(pairs),
    );
}

/// At `Vec3` positions, which don't turn.
fn at_positions(c: &mut Criterion) {
    own::<Vec3>(c, false, "Vec3");
}

/// Turned by a `Transform3d`.
fn turned(c: &mut Criterion) {
    own::<Transform3d>(c, true, "Transform3d");
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = at_positions, turned
}
criterion_main!(benches);
