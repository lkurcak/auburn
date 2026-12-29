//! auburn3d's `each_touch` next to parry3d's contact manifolds: every place where a body touches what
//! it rests on, as a game's rigid bodies ask on each step.
//!
//! Each pair lies as bodies at rest do: `b` turned any way in the world, and `a` on its top, turned any
//! way about that, tilted by up to 0.01 rad, sunk or lifted by up to 0.005, and off to the side by up
//! to its own half size, so that it can hang over an edge. Both ask for what is within 0.01. The shapes
//! are boxes, balls, capsules that lie down, and `polyhedra3d`'s: ramps upside down, with their floor
//! on top, and rocks, which touch by the corner that is their highest or lowest. Its id is
//! `3d/each_touch/<a>-<b>/Transform3d/<auburn|parry>`.
//!
//! parry's manifold is made anew each time, as auburn's touches are. A game that keeps parry's from
//! one step to the next has it updated where the bodies moved little, which this doesn't time.

#[allow(dead_code, unused_macros, unused_imports)] // What the queries' benchmarks compare by.
mod common;

use auburn3d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};
use parry3d::math::{Pose, Rotation, Vector};
use parry3d::query::{ContactManifold, DefaultQueryDispatcher, PersistentQueryDispatcher};
use parry3d::shape as parry;

use common::{PAIRS, Rng};

/// How near counts, for both.
const NEAR: f32 = 0.01;

/// A shape of either crate, of the same half size, or of the same points.
struct Both<S, P> {
    ours: S,
    theirs: P,
    /// The middle of its top, and of its bottom, or the corner that is its highest, and its lowest.
    top: Vec3,
    bottom: Vec3,
    half: Vec3,
}

fn half_size(rng: &mut Rng) -> Vec3 {
    Vec3::new(
        rng.range(0.5, 2.0),
        rng.range(0.5, 2.0),
        rng.range(0.5, 2.0),
    )
}

fn cuboid(rng: &mut Rng) -> Both<Box3d, parry::Cuboid> {
    let half = half_size(rng);
    Both {
        ours: Box3d::new(half),
        theirs: parry::Cuboid::new(vector(half)),
        top: Vec3::Y * half.y,
        bottom: Vec3::Y * -half.y,
        half,
    }
}

fn ball(rng: &mut Rng) -> Both<Ball, parry::Ball> {
    let radius = rng.range(0.5, 2.0);
    Both {
        ours: Ball::new(radius),
        theirs: parry::Ball::new(radius),
        top: Vec3::Y * radius,
        bottom: Vec3::Y * -radius,
        half: Vec3::splat(radius),
    }
}

/// One that lies along x.
fn capsule(rng: &mut Rng) -> Both<Capsule, parry::Capsule> {
    let (half, radius) = (rng.range(0.5, 2.0), rng.range(0.25, 1.0));
    Both {
        ours: Capsule::new(Vec3::X * -half, Vec3::X * half, radius),
        theirs: parry::Capsule::new_x(half, radius),
        top: Vec3::Y * radius,
        bottom: Vec3::Y * -radius,
        half: Vec3::new(half, radius, radius),
    }
}

fn hull(points: Vec<Vec3>, half: Vec3) -> Both<Poly3d, parry::ConvexPolyhedron> {
    let theirs: Vec<Vector> = points.iter().map(|&p| vector(p)).collect();
    // Of a side that is level, its middle.
    let furthest = |way: f32| {
        let most = points.iter().map(|p| way * p.y).fold(f32::MIN, f32::max);
        let there = || points.iter().filter(move |p| way * p.y == most);
        there().sum::<Vec3>() / there().count() as f32
    };
    let (top, bottom) = (furthest(1.0), furthest(-1.0));
    Both {
        ours: Poly3d::new(points),
        theirs: parry::ConvexPolyhedron::from_convex_hull(&theirs).expect("it has volume"),
        top,
        bottom,
        half,
    }
}

/// A wedge, upside down: its flat floor is its top.
fn ramp(rng: &mut Rng) -> Both<Poly3d, parry::ConvexPolyhedron> {
    let half = half_size(rng);
    let corners = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)];
    let points = (corners.into_iter())
        .flat_map(|(x, y)| [-1.0, 1.0].map(|z| Vec3::new(x, y, z) * half))
        .collect();
    hull(points, half)
}

/// The hull of 20 points, as `polyhedra3d`'s rock.
fn rock(rng: &mut Rng) -> Both<Poly3d, parry::ConvexPolyhedron> {
    let half = half_size(rng);
    let points = (0..20)
        .map(|_| direction(rng) * rng.range(0.75, 1.0) * half)
        .collect();
    hull(points, half)
}

fn direction(rng: &mut Rng) -> Vec3 {
    loop {
        let mut side = || rng.range(-1.0, 1.0);
        let v = Vec3::new(side(), side(), side());
        if (0.01..=1.0).contains(&v.length_squared()) {
            return v.normalize();
        }
    }
}

fn vector(v: Vec3) -> Vector {
    Vector::new(v.x, v.y, v.z)
}

fn pose(at: &Transform3d) -> Pose {
    let [x, y, z, w] = at.rotation.to_array();
    Pose::from_parts(vector(at.translation), Rotation::from_xyzw(x, y, z, w))
}

/// `a` on `b`.
struct Rests<A, PA, B, PB> {
    a: Both<A, PA>,
    b: Both<B, PB>,
    at_a: Transform3d,
    at_b: Transform3d,
    poses: [Pose; 2],
}

/// `a` on `b`, off to the side by up to `aside` of its half size.
fn rests<A, PA, B, PB>(
    aside: f32,
    make_a: impl Fn(&mut Rng) -> Both<A, PA>,
    make_b: impl Fn(&mut Rng) -> Both<B, PB>,
) -> Vec<Rests<A, PA, B, PB>> {
    let mut rng = Rng::new(5);
    (0..PAIRS)
        .map(|_| {
            let (a, b) = (make_a(&mut rng), make_b(&mut rng));
            let turn = Quat::from_axis_angle(direction(&mut rng), rng.range(0.0, 3.0));
            let place = direction(&mut rng) * rng.range(0.0, 10.0);
            let about = Quat::from_rotation_y(rng.range(-3.0, 3.0));
            let tilt = Quat::from_axis_angle(direction(&mut rng), rng.range(0.0, 0.01));
            let side = Vec3::new(rng.range(-1.0, 1.0), 0.0, rng.range(-1.0, 1.0));
            let side = side * a.half * aside;
            let lift = Vec3::Y * rng.range(-0.005, 0.005);
            let on = b.top + about * (side - a.bottom) + lift;
            let at_a = Transform3d::from_translation(place + turn * on)
                .with_rotation((turn * tilt * about).normalize());
            let at_b = Transform3d::from_translation(place).with_rotation(turn);
            Rests {
                poses: [pose(&at_a), pose(&at_b)],
                a,
                b,
                at_a,
                at_b,
            }
        })
        .collect()
}

/// How many places, and how deep the deepest is.
type Found = (usize, f32);

impl<A: Shape, PA: parry::Shape, B: Shape, PB: parry::Shape> Rests<A, PA, B, PB> {
    #[inline(always)]
    fn auburn(&self) -> Found {
        let (mut count, mut deepest) = (0, f32::NEG_INFINITY);
        let (a, b) = (self.a.ours.at(&self.at_a), self.b.ours.at(&self.at_b));
        a.each_touch(&b, NEAR, |touch| {
            count += 1;
            deepest = deepest.max(touch.depth);
        });
        (count, deepest)
    }

    #[inline(always)]
    fn parry(&self, manifolds: &mut Vec<ContactManifold<(), ()>>) -> Found {
        manifolds.clear();
        let [at_a, at_b] = &self.poses;
        let between = at_a.inv_mul(at_b);
        DefaultQueryDispatcher
            .contact_manifolds(
                &between,
                &self.a.theirs,
                &self.b.theirs,
                NEAR,
                manifolds,
                &mut None,
            )
            .expect("a pair that parry takes");
        let (mut count, mut deepest) = (0, f32::NEG_INFINITY);
        for contact in manifolds.iter().flat_map(ContactManifold::contacts) {
            if contact.dist <= NEAR {
                count += 1;
                deepest = deepest.max(-contact.dist);
            }
        }
        (count, deepest)
    }
}

fn time<A: Shape, PA: parry::Shape, B: Shape, PB: parry::Shape>(
    c: &mut Criterion,
    id: &str,
    pairs: &[Rests<A, PA, B, PB>],
) {
    let manifolds = std::cell::RefCell::new(Vec::new());
    let auburn = |i: usize| pairs[i].auburn();
    let parry = |i: usize| pairs[i].parry(&mut manifolds.borrow_mut());
    // How many places each gives, and on how many pairs the two are apart by how deep they are.
    let (mut ours, mut theirs, mut apart) = (0, 0, 0);
    for i in 0..PAIRS {
        let (a, b) = (auburn(i), parry(i));
        ours += a.0;
        theirs += b.0;
        apart += usize::from((a.0 > 0) != (b.0 > 0) || (a.1 - b.1).abs() > 1e-3);
    }
    let each = |all: usize| all as f64 / PAIRS as f64;
    println!(
        "{id}: auburn gives {:.2} places a pair and parry {:.2}, which differ by how deep on {apart} \
         of {PAIRS}",
        each(ours),
        each(theirs),
    );
    let mut group = c.benchmark_group(format!("3d/each_touch/{id}/Transform3d"));
    group.bench_function("auburn", |b| common::run(b, &auburn));
    group.bench_function("parry", |b| common::run(b, &parry));
    group.finish();
}

fn touches(c: &mut Criterion) {
    time(c, "box-box", &rests(1.0, cuboid, cuboid));
    time(c, "ball-box", &rests(1.0, ball, cuboid));
    time(c, "capsule-box", &rests(1.0, capsule, cuboid));
    time(c, "capsule-capsule", &rests(1.0, capsule, capsule));
    time(c, "box-ramp", &rests(1.0, cuboid, ramp));
    time(c, "capsule-ramp", &rests(1.0, capsule, ramp));
    time(c, "box-rock", &rests(1.0, cuboid, rock));
    time(c, "rock-rock", &rests(0.0, rock, rock));
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = touches
}
criterion_main!(benches);
