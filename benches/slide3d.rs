//! auburn3d's `move_and_slide`: a character running on a floor of tiles, under gravity, timed
//! alone, as in `slide2d`.
//!
//! Each scene is a character standing on a square of tiles, cubes of side 1 side by side, at a
//! place drawn on it, running across it at a velocity drawn up to 8 along x and z, with gravity's
//! pull of one step of 1/60 s. So it hits the floor and runs on along it, and the move goes
//! through the tiles three times, as in 2D. Its id is
//! `3d/move_and_slide/<character>-tiles/<tiles>/auburn`, with 1, 4 or 16 tiles, a square of 1, 2
//! or 4 tiles a side: a game hands it the tiles near the character, from a grid of its own.

#[allow(dead_code, unused_macros, unused_imports)] // What the queries' benchmarks compare by.
mod common;

use auburn3d::Vec3;
use auburn3d::prelude::*;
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

/// A box, a ball and an upright capsule, each about as big as a character on a floor of tiles of
/// side 1.
fn characters(c: &mut Criterion) {
    slide(c, "box", Box3d::new(Vec3::new(0.5, 1.0, 0.5)));
    slide(c, "ball", Ball::new(0.5));
    let capsule = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
    slide(c, "capsule", capsule);
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = characters
}
criterion_main!(benches);
