//! auburn3d's `move_and_slide`: a character running on a floor of tiles, under gravity, timed
//! alone, as in `slide2d`, on a slope of prisms, as on a game's land of heights, and on a ramp of
//! turned tiles.
//!
//! Each scene is a character standing on a square of tiles, cubes of side 1 side by side, at a
//! place drawn on it, running across it at a velocity drawn up to 8 along x and z, with gravity's
//! pull of one step of 1/60 s. So it hits the floor and runs on along it, and the move goes
//! through the tiles three times, as in 2D. Its id is
//! `3d/move_and_slide/<character>-tiles/<tiles>/auburn`, with 1, 4 or 16 tiles, a square of 1, 2
//! or 4 tiles a side: a game hands it the tiles near the character, from a grid of its own.
//!
//! The slope is a square of cells of side 1, each two triangles of a plane, with a `Poly3d` prism
//! under each, as the city's Highlands are. A ball and an upright capsule run across it, pushed
//! into it by a step of gravity's pull along its normal. Its id is
//! `3d/move_and_slide/<character>-prisms/<prisms>/auburn`, with 2, 8 or 32 prisms.
//!
//! The ramp is the same slope, made of the floor's tiles, turned to lie along it: a game's ramp of
//! turned boxes. Its id is `3d/move_and_slide/<character>-ramp/<tiles>/auburn`, with 1, 4 or 16
//! tiles.

#[allow(dead_code, unused_macros, unused_imports)] // What the queries' benchmarks compare by.
mod common;

use auburn3d::prelude::*;
use auburn3d::{Quat, Vec3};
use criterion::{Criterion, criterion_group, criterion_main};

use common::{PAIRS, Rng};

/// A step of a game that steps 60 times a second.
const DT: f32 = 1.0 / 60.0;
/// Gravity, as in `tests/slide.rs`.
const GRAVITY: f32 = 30.0;
/// A tile of the floor, of side 1.
const TILE: Box3d = Box3d::cube(0.5);

/// A square of `side` by `side` tiles along x and z, with tops at y = 0, from the origin.
fn floor(side: usize) -> Vec<Vec3> {
    (0..side)
        .flat_map(|i| (0..side).map(move |j| Vec3::new(i as f32 + 0.5, -0.5, j as f32 + 0.5)))
        .collect()
}

/// The tiles as a game hands them to `move_and_slide`.
#[inline(always)]
fn obstacles(tiles: &[Vec3]) -> impl Iterator<Item = Collider<'_, Box3d, Vec3>> + Clone {
    tiles.iter().map(|at| TILE.at(at))
}

/// A character standing on the floor, and its velocity on this step.
struct Scene {
    pos: Vec3,
    vel: Vec3,
}

/// The same scenes on every run: `shape` standing on the floor, its center over it, and running
/// across it at up to 8 along x and z, with gravity's pull of one step. It stands where it lands,
/// dropped onto the floor, as a step of running leaves it.
fn scenes<S: Shape>(shape: &S, tiles: &[Vec3], side: usize) -> Vec<Scene> {
    let mut rng = Rng::new(4);
    let width = side as f32;
    (0..PAIRS)
        .map(|_| {
            let x = rng.range(0.25, width - 0.25);
            let z = rng.range(0.25, width - 0.25);
            let above = Vec3::new(x, 3.0, z);
            let fall = Vec3::new(0.0, -10.0, 0.0);
            let landed = shape.at(&above).move_and_slide(obstacles(tiles), fall, 1.0);
            let run = Vec3::new(rng.range(-8.0, 8.0), 0.0, rng.range(-8.0, 8.0));
            Scene {
                pos: above + landed.moved,
                vel: run.with_y(-GRAVITY * DT),
            }
        })
        .collect()
}

/// Times `shape`'s `move_and_slide` on a floor of 1, 4 and 16 tiles.
///
/// First every scene has to go as a step of running goes, so that the benchmark times what it
/// says: it hits only the floor's top, and runs on along it for the whole step, at its speed. A
/// ball that crosses a seam as it reaches the floor can hit the next tile's rounded edge first, by
/// rounding, and then the tile under it, as on one of 3D's scenes on 16 tiles: with the edge's
/// normal turned by 2e-4 rad, it keeps 1e-4 more speed.
fn slide<S: Shape>(c: &mut Criterion, name: &str, shape: S) {
    for side in [1, 2, 4] {
        let tiles = &floor(side);
        let scenes = &scenes(&shape, tiles, side);
        let id = format!("3d/move_and_slide/{name}-tiles/{}", tiles.len());
        for (i, scene) in scenes.iter().enumerate() {
            let slide = shape
                .at(&scene.pos)
                .move_and_slide(obstacles(tiles), scene.vel, DT);
            let run = scene.vel.with_y(0.0);
            let ran = slide.moved.with_y(0.0) - run * DT;
            let hits = slide.hits();
            let on_floor = !hits.is_empty() && hits.iter().all(|hit| hit.normal.y > 0.999);
            assert!(
                on_floor && ran.length() < 1e-5 && (slide.vel - run).length() < 1e-3,
                "{id}, scene {i}, at {}, moving at {}: {slide:?}",
                scene.pos,
                scene.vel
            );
        }
        let move_and_slide = {
            #[inline(always)]
            |i: usize| {
                let scene = &scenes[i];
                shape
                    .at(&scene.pos)
                    .move_and_slide(obstacles(tiles), scene.vel, DT)
            }
        };
        let mut group = c.benchmark_group(id);
        group.bench_function("auburn", |b| common::run(b, &move_and_slide));
        group.finish();
    }
}

/// How high the slope is at `x` and `z`: it rises by 1/4 along x and 1/8 along z, about 15.6°.
fn height(x: f32, z: f32) -> f32 {
    0.25 * x + 0.125 * z
}

/// The unit normal out of the slope.
fn slope_normal() -> Vec3 {
    Vec3::new(-0.25, 1.0, -0.125).normalize()
}

/// A slope of `side` by `side` cells of side 1 along x and z, from the origin, each cut into two
/// triangles along its diagonal, with a prism under each, down to 1 below it, as a game makes its
/// land of heights solid: each prism in its cell's frame, at its corner on the slope.
fn prisms(side: usize) -> Vec<(Poly3d, Vec3)> {
    let prism = |corners: [(f32, f32); 3]| {
        let top = corners.map(|(x, z)| Vec3::new(x, height(x, z), z));
        Poly3d::new(
            top.into_iter()
                .flat_map(|p| [p, p - Vec3::Y])
                .collect::<Vec<_>>(),
        )
    };
    let halves = [
        prism([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]),
        prism([(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
    ];
    (0..side)
        .flat_map(|i| (0..side).map(move |j| (i as f32, j as f32)))
        .flat_map(|(x, z)| {
            halves
                .clone()
                .map(|half| (half, Vec3::new(x, height(x, z), z)))
        })
        .collect()
}

/// The slope's point over `x` and `z`.
fn on_slope(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, height(x, z), z)
}

/// The turn that lays the floor along the slope.
fn ramp_turn() -> Quat {
    Quat::from_rotation_arc(Vec3::Y, slope_normal())
}

/// A ramp of `side` by `side` tiles, the floor's, turned to lie along the slope, side by side from
/// the origin, with their tops in its plane, as a game's ramp of turned boxes.
fn ramp(side: usize) -> Vec<(Box3d, Transform3d)> {
    let turn = ramp_turn();
    (0..side)
        .flat_map(|i| (0..side).map(move |j| Vec3::new(i as f32 + 0.5, -0.5, j as f32 + 0.5)))
        .map(|at| {
            (
                TILE,
                Transform3d::from_rotation(turn).with_translation(turn * at),
            )
        })
        .collect()
}

/// The ramp's point `x` and `z` along it from the origin.
fn on_ramp(x: f32, z: f32) -> Vec3 {
    ramp_turn() * Vec3::new(x, 0.0, z)
}

/// The slope's pieces as a game hands them to `move_and_slide`.
#[inline(always)]
fn placed<O: Shape, T: Transformation3d>(
    pieces: &[(O, T)],
) -> impl Iterator<Item = Collider<'_, O, T>> + Clone {
    pieces.iter().map(|(piece, at)| piece.at(at))
}

/// Times `shape`'s `move_and_slide` on a slope of the pieces that `ground` makes of a square of 1,
/// 2 and 4 cells a side, 2, 8 and 32 prisms or 1, 4 and 16 turned tiles, as [`slide`] on tiles,
/// where `on` is the slope's point at a place on that square. Each scene stands on the slope, where
/// a move straight into it, `move_and_collide`, leaves it, and runs across it at up to 8 along x
/// and z, along the slope, pushed into it by a step of gravity's pull, so that it hits the slope's
/// top and runs on along it, whether up or down.
///
/// The prisms' tops are in one plane, but each prism's are its own vertices, so a move that
/// reaches the slope at a seam between two can hit the rounded edge of either, by rounding: a
/// ball's normal was turned by 3e-4 rad, on one scene of 8 prisms, and it ran 1.9e-5 short of the
/// whole step, and its velocity, of 8, came out 1.2e-3 from the slope's. Through the support
/// functions, before #134, one was turned by 2e-3 on 2 prisms.
fn slide_on_slope<S: Shape, O: Shape, T: Transformation3d>(
    c: &mut Criterion,
    name: &str,
    shape: S,
    ground: impl Fn(usize) -> Vec<(O, T)>,
    on: impl Fn(f32, f32) -> Vec3,
) {
    let normal = slope_normal();
    for side in [1, 2, 4] {
        let pieces = &ground(side);
        let mut rng = Rng::new(5);
        let width = side as f32;
        let scenes: Vec<_> = (0..PAIRS)
            .map(|_| {
                let (x, z) = (rng.range(0.25, width - 0.25), rng.range(0.25, width - 0.25));
                let above = on(x, z) + 3.0 * normal;
                let landed = shape
                    .at(&above)
                    .move_and_collide(placed(pieces), -normal, 10.0);
                let run = Vec3::new(rng.range(-8.0, 8.0), 0.0, rng.range(-8.0, 8.0));
                let along = run - normal * run.dot(normal);
                Scene {
                    pos: above + landed.moved,
                    vel: along - normal * (GRAVITY * DT),
                }
            })
            .collect();
        let id = format!("3d/move_and_slide/{name}/{}", pieces.len());
        for (i, scene) in scenes.iter().enumerate() {
            let slide = shape
                .at(&scene.pos)
                .move_and_slide(placed(pieces), scene.vel, DT);
            let run = scene.vel - normal * scene.vel.dot(normal);
            let ran = slide.moved - run * DT;
            let hits = slide.hits();
            let on_slope =
                !hits.is_empty() && hits.iter().all(|hit| hit.normal.dot(normal) > 0.999);
            assert!(
                on_slope && ran.length() < 1e-4 && (slide.vel - run).length() < 1e-2,
                "{id}, scene {i}, at {}, moving at {}: {slide:?}",
                scene.pos,
                scene.vel
            );
        }
        let move_and_slide = {
            #[inline(always)]
            |i: usize| {
                let scene = &scenes[i];
                shape
                    .at(&scene.pos)
                    .move_and_slide(placed(pieces), scene.vel, DT)
            }
        };
        let mut group = c.benchmark_group(id);
        group.bench_function("auburn", |b| common::run(b, &move_and_slide));
        group.finish();
    }
}

/// A box, a ball and an upright capsule, each about as big as a character on a floor of tiles of
/// side 1, and the ball and the capsule on a slope of prisms, and on a ramp of turned tiles.
fn characters(c: &mut Criterion) {
    slide(c, "box", Box3d::new(Vec3::new(0.5, 1.0, 0.5)));
    slide(c, "ball", Ball::new(0.5));
    let capsule = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
    slide(c, "capsule", capsule);
    slide_on_slope(c, "ball-prisms", Ball::new(0.5), prisms, on_slope);
    slide_on_slope(c, "capsule-prisms", capsule, prisms, on_slope);
    slide_on_slope(c, "ball-ramp", Ball::new(0.5), ramp, on_ramp);
    slide_on_slope(c, "capsule-ramp", capsule, ramp, on_ramp);
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = characters
}
criterion_main!(benches);
