//! What the 3D benchmarks share: the pairs, drawn the same on every run, as auburn's shapes
//! and parry's, and the five queries of each kind of pair, timed next to each other.

use std::f32::consts::TAU;

use auburn3d::prelude::*;
use auburn3d::{Quat, Vec3};
use criterion::Criterion;

use crate::common::{PAIRS, Rng, compare};
use crate::formula3d::Body;

/// A pair: `a` moves at the velocity, `b` stands still.
pub struct Pair {
    pub a: Body,
    pub b: Body,
    pub vel: Vec3,
}

/// The same pairs on every run, turned or not.
pub fn pairs(turned: bool) -> Vec<Pair> {
    drawn(turned).take(PAIRS).collect()
}

/// Pairs without end, the same on every run, for a benchmark that sorts them: [`pairs`] are the
/// first of them.
pub fn drawn(turned: bool) -> impl Iterator<Item = Pair> {
    let mut rng = Rng::new(2);
    std::iter::repeat_with(move || {
        let b = body(&mut rng, Vec3::ZERO, 10.0, turned);
        let a = body(&mut rng, b.pos, 3.0, turned);
        let vel = vector(&mut rng, 8.0);
        Pair { a, b, vel }
    })
}

/// A shape up to `spread` from `around` along each axis, of every size at once: its shape
/// takes the radius or the half size it needs.
fn body(rng: &mut Rng, around: Vec3, spread: f32, turned: bool) -> Body {
    let pos = around + vector(rng, spread);
    let rot = if turned {
        let axis = vector(rng, 1.0).normalize_or(Vec3::X);
        Quat::from_axis_angle(axis, rng.range(0.0, TAU))
    } else {
        Quat::IDENTITY
    };
    Body {
        pos,
        rot,
        radius: rng.range(0.5, 1.5),
        half_size: Vec3::new(
            rng.range(0.5, 1.5),
            rng.range(0.5, 1.5),
            rng.range(0.5, 1.5),
        ),
    }
}

/// Up to `size` along each axis.
fn vector(rng: &mut Rng, size: f32) -> Vec3 {
    Vec3::new(
        rng.range(-size, size),
        rng.range(-size, size),
        rng.range(-size, size),
    )
}

/// What a body is in a pair with a segment or a capsule. Each shape takes what it needs of its
/// body, as in the basic pairs, and a segment's or a capsule's core, the box of no width along
/// it, is its body's half size: from `-half_size` to `half_size` in its own frame.
#[allow(dead_code)] // The basic pairs' `queries3d` has no segment or capsule.
#[derive(Clone, Copy)]
pub enum Kind {
    /// A point, a ball or a box: its body as it is.
    Solid,
    /// A segment along x, y or z of its frame, drawn for each.
    Segment,
    /// A capsule along y of its frame: upright, as a character.
    Capsule,
}

/// The pairs again, with `a` and `b` of these kinds, and the same positions, turns, sizes and
/// velocities.
#[allow(dead_code)] // The basic pairs' `queries3d` has no segment or capsule.
pub fn reshaped(pairs: &[Pair], a: Kind, b: Kind) -> Vec<Pair> {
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

/// The pairs as auburn's shapes and transformations.
pub mod auburn {
    use super::{Body, Pair, Queries};
    use auburn3d::Vec3;
    use auburn3d::prelude::*;

    pub trait Make {
        fn make(body: &Body) -> Self;
    }

    impl Make for Point {
        fn make(_: &Body) -> Self {
            Point
        }
    }

    impl Make for Ball {
        fn make(body: &Body) -> Self {
            Ball::new(body.radius)
        }
    }

    impl Make for Box3d {
        fn make(body: &Body) -> Self {
            Box3d::new(body.half_size)
        }
    }

    impl Make for Segment {
        fn make(body: &Body) -> Self {
            Segment::new(-body.half_size, body.half_size)
        }
    }

    impl Make for Capsule {
        fn make(body: &Body) -> Self {
            Capsule::new(-body.half_size, body.half_size, body.radius)
        }
    }

    pub trait Place {
        fn place(body: &Body) -> Self;
    }

    impl Place for Vec3 {
        fn place(body: &Body) -> Self {
            body.pos
        }
    }

    impl Place for Transform3d {
        fn place(body: &Body) -> Self {
            Transform3d {
                translation: body.pos,
                rotation: body.rot,
                scale: 1.0,
            }
        }
    }

    pub struct Of<A, B, T> {
        a: A,
        at_a: T,
        b: B,
        at_b: T,
        vel: Vec3,
    }

    pub fn of<A: Make, B: Make, T: Place>(pairs: &[Pair]) -> Vec<Of<A, B, T>> {
        of_shapes(pairs, A::make, B::make)
    }

    /// The pairs, with the shapes that `make_a` and `make_b` make of their bodies: for a type of
    /// shape that comes in several kinds, as a polyhedron does.
    pub fn of_shapes<A, B, T: Place>(
        pairs: &[Pair],
        make_a: impl Fn(&Body) -> A,
        make_b: impl Fn(&Body) -> B,
    ) -> Vec<Of<A, B, T>> {
        pairs
            .iter()
            .map(|pair| Of {
                a: make_a(&pair.a),
                at_a: T::place(&pair.a),
                b: make_b(&pair.b),
                at_b: T::place(&pair.b),
                vel: pair.vel,
            })
            .collect()
    }

    impl<A, B, T> Queries for Of<A, B, T>
    where
        A: Shape,
        B: Shape,
        T: Transformation3d,
    {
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

/// The pairs as parry's shapes and poses, with its answers in auburn's terms. A point is a
/// point query or a ray cast, as parry has no point shape.
pub mod parry {
    use super::{Body, Pair, Queries};
    use auburn3d::Vec3;
    use auburn3d::prelude::CastHit;
    use parry3d::math::{Pose, Rotation, Vector};
    use parry3d::query::{self, Ray, ShapeCastOptions};
    use parry3d::shape::{Ball, Capsule, Cuboid, Segment, Shape};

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

    pub trait Make {
        fn make(body: &Body) -> Self;
    }

    impl Make for Ball {
        fn make(body: &Body) -> Self {
            Ball::new(body.radius)
        }
    }

    impl Make for Cuboid {
        fn make(body: &Body) -> Self {
            Cuboid::new(to_parry(body.half_size))
        }
    }

    impl Make for Segment {
        fn make(body: &Body) -> Self {
            Segment::new(to_parry(-body.half_size), to_parry(body.half_size))
        }
    }

    impl Make for Capsule {
        fn make(body: &Body) -> Self {
            let half_size = to_parry(body.half_size);
            Capsule::new(-half_size, half_size, body.radius)
        }
    }

    /// A distance that takes the moving shape past the other one from where they first touch,
    /// whichever way it moves: both shapes' bounding diameters together.
    fn reach(a: &impl Shape, b: &impl Shape) -> f32 {
        2.0 * (a.compute_local_bounding_sphere().radius()
            + b.compute_local_bounding_sphere().radius())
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
        reach: f32,
    }

    pub fn of<A: Make + Shape, B: Make + Shape>(pairs: &[Pair]) -> Vec<Of<A, B>> {
        of_shapes(pairs, A::make, B::make)
    }

    /// The pairs, with the shapes that `make_a` and `make_b` make of their bodies, as auburn's
    /// [`of_shapes`](super::auburn::of_shapes) has them.
    pub fn of_shapes<A: Shape, B: Shape>(
        pairs: &[Pair],
        make_a: impl Fn(&Body) -> A,
        make_b: impl Fn(&Body) -> B,
    ) -> Vec<Of<A, B>> {
        pairs
            .iter()
            .map(|pair| {
                let (a, b) = (make_a(&pair.a), make_b(&pair.b));
                Of {
                    reach: reach(&a, &b),
                    a,
                    pose_a: pose(&pair.a),
                    b,
                    pose_b: pose(&pair.b),
                    vel: to_parry(pair.vel),
                }
            })
            .collect()
    }

    impl<A: Shape, B: Shape> Of<A, B> {
        /// `a` cast from `pose_a` at `vel`.
        fn shape_cast(
            &self,
            pose_a: &Pose,
            vel: Vector,
            options: ShapeCastOptions,
        ) -> Option<query::ShapeCastHit> {
            query::cast_shapes(
                pose_a,
                vel,
                &self.a,
                &self.pose_b,
                Vector::ZERO,
                &self.b,
                options,
            )
            .unwrap()
        }
    }

    impl<A: Shape, B: Shape> Queries for Of<A, B> {
        #[inline(always)]
        fn collides(&self) -> bool {
            query::intersection_test(&self.pose_a, &self.a, &self.pose_b, &self.b)
                .unwrap()
                .intersecting
        }

        #[inline(always)]
        fn penetrates(&self) -> Option<Vec3> {
            // It can give shapes a hair apart as touching.
            query::contact(&self.pose_a, &self.a, &self.pose_b, &self.b, 0.0)
                .unwrap()
                .filter(|contact| contact.dist <= 0.0)
                .map(|contact| from_parry(contact.normal1 * contact.dist))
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

    // `segments3d` has no point: a point's path meets a segment almost never in 3D.
    #[allow(dead_code)]
    pub struct PointAnd<B> {
        p: Vector,
        b: B,
        pose_b: Pose,
        vel: Vector,
        reach: f32,
    }

    #[allow(dead_code)]
    pub fn point_and<B: Make + Shape>(pairs: &[Pair]) -> Vec<PointAnd<B>> {
        point_and_shape(pairs, B::make)
    }

    /// The pairs of a point and the shape that `make_b` makes of each body, as
    /// [`of_shapes`] has them.
    #[allow(dead_code)]
    pub fn point_and_shape<B: Shape>(
        pairs: &[Pair],
        make_b: impl Fn(&Body) -> B,
    ) -> Vec<PointAnd<B>> {
        pairs
            .iter()
            .map(|pair| {
                let b = make_b(&pair.b);
                PointAnd {
                    p: to_parry(pair.a.pos),
                    reach: 2.0 * b.compute_local_bounding_sphere().radius(),
                    b,
                    pose_b: pose(&pair.b),
                    vel: to_parry(pair.vel),
                }
            })
            .collect()
    }

    impl<B: Shape> Queries for PointAnd<B> {
        #[inline(always)]
        fn collides(&self) -> bool {
            self.b.contains_point(&self.pose_b, self.p)
        }

        #[inline(always)]
        fn penetrates(&self) -> Option<Vec3> {
            let projection = self.b.project_point(&self.pose_b, self.p, false);
            projection
                .is_inside
                .then(|| from_parry(projection.point - self.p))
        }

        #[inline(always)]
        fn toi(&self) -> Option<f32> {
            let ray = Ray::new(self.p, self.vel);
            self.b.cast_ray(&self.pose_b, &ray, f32::MAX, true)
        }

        #[inline(always)]
        fn cast(&self) -> Option<CastHit> {
            let ray = Ray::new(self.p, self.vel);
            let hit = self
                .b
                .cast_ray_and_get_normal(&self.pose_b, &ray, f32::MAX, true)?;
            Some(CastHit {
                time: hit.time_of_impact,
                normal: from_parry(hit.normal),
                point: from_parry(ray.point_at(hit.time_of_impact)),
            })
        }

        /// A second ray, back from where the point is past `b`, as for two shapes.
        #[inline(always)]
        fn toi_and_exit(&self) -> Option<(f32, f32)> {
            let entry = self.toi()?;
            let past = entry + self.reach / self.vel.length();
            let back = Ray::new(self.p + self.vel * past, -self.vel);
            let back = self.b.cast_ray(&self.pose_b, &back, f32::MAX, true)?;
            Some((entry, past - back))
        }
    }
}

/// The five queries, which each implementation answers in auburn's terms.
pub trait Queries {
    fn collides(&self) -> bool;
    fn penetrates(&self) -> Option<Vec3>;
    fn toi(&self) -> Option<f32>;
    fn cast(&self) -> Option<CastHit>;
    fn toi_and_exit(&self) -> Option<(f32, f32)>;
}

/// A formula for `collides` or `penetrates`, to name one that is missing.
pub type Overlap<R> = fn(&Body, &Body) -> R;
/// A formula for a cast, to name one that is missing.
pub type Moving<R> = fn(&Body, &Body, Vec3) -> R;

/// A formula for `collides` or `penetrates` as a query of the `i`th pair, inlined into the
/// benchmark's loop as a game's own formula would be.
fn by_pair<R>(pairs: &[Pair], f: impl Fn(&Body, &Body) -> R) -> impl Fn(usize) -> R {
    #[inline(always)]
    move |i| f(&pairs[i].a, &pairs[i].b)
}

/// A formula for a cast as a query of the `i`th pair, inlined as [`by_pair`] is.
fn moving<R>(pairs: &[Pair], f: impl Fn(&Body, &Body, Vec3) -> R) -> impl Fn(usize) -> R {
    #[inline(always)]
    move |i| f(&pairs[i].a, &pairs[i].b, pairs[i].vel)
}

/// The five queries for one kind of pair: auburn's answers, parry's, and the formulas'.
///
/// Out of line, so that `diff-loops.py` finds each pair's loops from it, by its type: LLVM
/// inlined those of `enums3d`'s turned pairs.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub fn queries(
    c: &mut Criterion,
    name: &str,
    pairs: &[Pair],
    auburn: &[impl Queries],
    parry: &[impl Queries],
    collides: Option<impl Fn(&Body, &Body) -> bool>,
    penetrates: Option<impl Fn(&Body, &Body) -> Option<Vec3>>,
    toi: Option<impl Fn(&Body, &Body, Vec3) -> Option<f32>>,
    cast: Option<impl Fn(&Body, &Body, Vec3) -> Option<CastHit>>,
    toi_and_exit: Option<impl Fn(&Body, &Body, Vec3) -> Option<(f32, f32)>>,
) {
    let id = |query: &str| format!("3d/{query}/{name}");
    compare(
        c,
        &id("collides"),
        #[inline(always)]
        |i| auburn[i].collides(),
        #[inline(always)]
        |i| parry[i].collides(),
        collides.map(|f| by_pair(pairs, f)),
    );
    compare(
        c,
        &id("penetrates"),
        #[inline(always)]
        |i| auburn[i].penetrates(),
        #[inline(always)]
        |i| parry[i].penetrates(),
        penetrates.map(|f| by_pair(pairs, f)),
    );
    compare(
        c,
        &id("toi"),
        #[inline(always)]
        |i| auburn[i].toi(),
        #[inline(always)]
        |i| parry[i].toi(),
        toi.map(|f| moving(pairs, f)),
    );
    compare(
        c,
        &id("cast"),
        #[inline(always)]
        |i| auburn[i].cast(),
        #[inline(always)]
        |i| parry[i].cast(),
        cast.map(|f| moving(pairs, f)),
    );
    compare(
        c,
        &id("toi_and_exit"),
        #[inline(always)]
        |i| auburn[i].toi_and_exit(),
        #[inline(always)]
        |i| parry[i].toi_and_exit(),
        toi_and_exit.map(|f| moving(pairs, f)),
    );
}
