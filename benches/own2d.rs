//! auburn2d's queries of a game's own shapes, by their support functions alone, next to parry2d's
//! of the same shapes: a ball and a box of the game's own, against a box and against each other,
//! timed as the basic pairs are in `queries2d`, but by scene: a miss, a hit from outside and an
//! overlap apart, as each takes steps of its own. Before a pair's times come the support points
//! that each query takes in each scene, which the machine's load doesn't move.
//!
//! A game's own shape is what takes GJK, EPA and the ray cast, and the steps at a curve since
//! #185: auburn can't see into its support function, so it takes the shape's core as one that can
//! be curved, as a ball's is, and brings the normal and the point to where the support points hold
//! them. Its ball is the randomized suites' `Round`, and its box a box by its support function.
//!
//! A benchmark of its own, as `segments2d` is, so that the basic pairs' has none of these pairs'
//! code. There is no formula: a game that has one has a built-in shape, as `queries2d`'s ball and
//! box are. parry takes the same shapes by its `SupportMap`, through the queries of two support
//! maps in `parry2d::query::details`, which its own dispatcher calls for two shapes it has no
//! formula for, with the poses taken as its `query` functions take them.
//!
//! Its id says which: `2d/<query>/<own_ball|own_box>-<box|own_ball|own_box>/<transformation>/
//! <miss|hit|overlap>/<implementation>`, `box` being the built-in one, and the transformation a
//! `Vec2` position or a turned `Transform2d`.

#[allow(unused_macros, unused_imports)] // The formulas' macro: these pairs have none.
mod common;
#[allow(dead_code)] // The basic pairs' formulas: these pairs have none.
mod formula2d;
#[allow(dead_code)] // parry's built-in shapes: these pairs take their own.
mod pairs2d;
mod scenes;

use auburn2d::Vec2;
use auburn2d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};

use formula2d::Body;
use pairs2d::{Moving, Overlap, Pair, Queries, auburn, drawn, queries};
use scenes::{Counted, Points, Scene, by_scene, points, say_points};

/// A ball of the game's own, of its body's radius, by its support function alone.
#[derive(Clone, Copy)]
struct OwnBall(f32);

impl auburn::Make for OwnBall {
    fn make(body: &Body) -> Self {
        Self(body.radius)
    }
}

impl Shape for OwnBall {
    fn support(&self, dir: Vec2) -> Vec2 {
        dir.normalize_or_zero() * self.0
    }
}

/// A box of the game's own, of its body's half size, by its support function alone.
#[derive(Clone, Copy)]
struct OwnBox(Vec2);

impl auburn::Make for OwnBox {
    fn make(body: &Body) -> Self {
        Self(body.half_size)
    }
}

impl Shape for OwnBox {
    fn support(&self, dir: Vec2) -> Vec2 {
        self.0.copysign(dir)
    }
}

/// The pairs as parry's support maps and poses, with its answers in auburn's terms.
mod parry {
    use auburn2d::Vec2;
    use auburn2d::prelude::CastHit;
    use parry2d::math::{Pose, Vector};
    use parry2d::query::details::{
        cast_shapes_support_map_support_map, contact_support_map_support_map,
        intersection_test_support_map_support_map,
    };
    use parry2d::query::{ShapeCastHit, ShapeCastOptions};
    use parry2d::shape::{Cuboid, SupportMap};

    use super::{OwnBall, OwnBox};
    use crate::formula2d::Body;
    use crate::pairs2d::{Pair, Queries, auburn};

    fn to_parry(v: Vec2) -> Vector {
        Vector::new(v.x, v.y)
    }

    fn from_parry(v: Vector) -> Vec2 {
        Vec2::new(v.x, v.y)
    }

    fn pose(body: &Body) -> Pose {
        Pose::new(to_parry(body.pos), body.angle)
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
            auburn::Make::make(body)
        }

        fn reach(&self) -> f32 {
            self.0
        }
    }

    impl Make for OwnBox {
        fn make(body: &Body) -> Self {
            auburn::Make::make(body)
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
        fn penetrates(&self) -> Option<Vec2> {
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

/// A shape of these pairs: the game's own, or the built-in box.
trait Kind: auburn::Make + Shape {
    /// The built-in shape that it is, whose formulas say which scene a pair is, so that a change
    /// to the queries timed here draws the same pairs.
    type BuiltIn: auburn::Make + Shape;
    /// parry's.
    type Parry: parry::Make;
}

impl Kind for OwnBall {
    type BuiltIn = Ball;
    type Parry = Self;
}

impl Kind for OwnBox {
    type BuiltIn = Box2d;
    type Parry = Self;
}

impl Kind for Box2d {
    type BuiltIn = Self;
    type Parry = parry2d::shape::Cuboid;
}

impl<S: auburn::Make> auburn::Make for Counted<S> {
    fn make(body: &Body) -> Self {
        Self(S::make(body))
    }
}

impl<S: Shape> Shape for Counted<S> {
    fn support(&self, dir: Vec2) -> Vec2 {
        self.asked().support(dir)
    }
}

/// The scene of a pair of `A` and `B`, by the built-in shapes that they are.
fn scene<A: Kind, B: Kind, T: auburn::Place + Transformation2d>(pair: &Pair) -> Scene {
    let pair = auburn::of::<A::BuiltIn, B::BuiltIn, T>(std::slice::from_ref(pair));
    Scene::of(pair[0].toi())
}

/// The support points that each of the five queries takes of these pairs.
fn support_points<A: Kind, B: Kind, T: auburn::Place + Transformation2d>(
    pairs: &[Pair],
) -> [Points; 5] {
    let counted = auburn::of::<Counted<A>, B, T>(pairs);
    [
        points(|i| counted[i].collides()),
        points(|i| counted[i].penetrates()),
        points(|i| counted[i].toi()),
        points(|i| counted[i].cast()),
        points(|i| counted[i].toi_and_exit()),
    ]
}

/// The five queries of one kind of pair in each scene, with no formula, after the support points
/// that they take.
fn time<A: Kind, B: Kind, T: auburn::Place + Transformation2d>(
    c: &mut Criterion,
    id: &str,
    turned: bool,
) {
    let scenes = by_scene(drawn(turned), scene::<A, B, T>);
    say_points(&format!("2d/{id}"), &scenes, support_points::<A, B, T>);
    for drawn in &scenes {
        queries(
            c,
            &format!("{id}/{}", drawn.scene),
            &drawn.pairs,
            &auburn::of::<A, B, T>(&drawn.pairs),
            &parry::of::<A::Parry, B::Parry>(&drawn.pairs),
            None::<Overlap<bool>>,
            None::<Overlap<Option<Vec2>>>,
            None::<Moving<Option<f32>>>,
            None::<Moving<Option<CastHit>>>,
            None::<Moving<Option<(f32, f32)>>>,
        );
    }
}

/// The game's own ball and box against a box, and against each other, under `T`.
fn own<T: auburn::Place + Transformation2d>(c: &mut Criterion, turned: bool, at: &str) {
    time::<OwnBall, Box2d, T>(c, &format!("own_ball-box/{at}"), turned);
    time::<OwnBox, Box2d, T>(c, &format!("own_box-box/{at}"), turned);
    time::<OwnBall, OwnBall, T>(c, &format!("own_ball-own_ball/{at}"), turned);
    time::<OwnBall, OwnBox, T>(c, &format!("own_ball-own_box/{at}"), turned);
}

/// At `Vec2` positions, which don't turn.
fn at_positions(c: &mut Criterion) {
    own::<Vec2>(c, false, "Vec2");
}

/// Turned by a `Transform2d`.
fn turned(c: &mut Criterion) {
    own::<Transform2d>(c, true, "Transform2d");
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = at_positions, turned
}
criterion_main!(benches);
