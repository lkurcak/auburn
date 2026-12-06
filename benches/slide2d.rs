//! auburn2d's `move_and_slide`: a character running on a floor of tiles, under gravity, as a game
//! moves its player on every step. parry has no such move, and a game's own would be a loop of
//! casts, as auburn's is, so it is timed alone, for what a change to it gains.
//!
//! Each scene is a character standing on a row of tiles, square boxes of side 1 side by side, at
//! a place drawn along it, running along it at a speed drawn up to 8, with gravity's pull of one
//! step of 1/60 s. So it hits the floor and runs on along it, and the move goes through the tiles
//! three times: for what it starts in, for the hit, and for the move along the floor after it.
//! Its id is `2d/move_and_slide/<character>-tiles/<tiles>/auburn`, with 1, 4 or 16 tiles: a
//! game hands it the tiles near the character, from a grid of its own.

#[allow(dead_code, unused_macros, unused_imports)] // What the queries' benchmarks compare by.
mod common;

use auburn2d::Vec2;
use auburn2d::prelude::*;
use criterion::{Criterion, criterion_group, criterion_main};

use common::{PAIRS, Rng};

/// A step of a game that steps 60 times a second.
const DT: f32 = 1.0 / 60.0;
/// Gravity, as in `tests/slide.rs`.
const GRAVITY: f32 = 30.0;
/// A tile of the floor, of side 1.
const TILE: Box2d = Box2d::new(Vec2::splat(0.5));

/// A row of `n` tiles along x, with tops at y = 0, from x = 0.
fn floor(n: usize) -> Vec<Vec2> {
    (0..n).map(|i| Vec2::new(i as f32 + 0.5, -0.5)).collect()
}

/// The tiles as a game hands them to `move_and_slide`.
#[inline(always)]
fn obstacles(tiles: &[Vec2]) -> impl Iterator<Item = Collider<'_, Box2d, Vec2>> + Clone {
    tiles.iter().map(|at| TILE.at(at))
}

/// A character standing on the floor, and its velocity on this step.
struct Scene {
    pos: Vec2,
    vel: Vec2,
}

/// The same scenes on every run: `shape` standing on the floor, its center over it, and running
/// along it at up to 8, with gravity's pull of one step. It stands where it lands, dropped onto
/// the floor, as a step of running leaves it.
fn scenes<S: Shape>(shape: &S, tiles: &[Vec2]) -> Vec<Scene> {
    let mut rng = Rng::new(4);
    let width = tiles.len() as f32;
    (0..PAIRS)
        .map(|_| {
            let above = Vec2::new(rng.range(0.25, width - 0.25), 3.0);
            let fall = Vec2::new(0.0, -10.0);
            let landed = shape.at(&above).move_and_slide(obstacles(tiles), fall, 1.0);
            let vel = Vec2::new(rng.range(-8.0, 8.0), -GRAVITY * DT);
            Scene {
                pos: above + landed.moved,
                vel,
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
    for n in [1, 4, 16] {
        let tiles = &floor(n);
        let scenes = &scenes(&shape, tiles);
        let id = format!("2d/move_and_slide/{name}-tiles/{n}");
        for (i, scene) in scenes.iter().enumerate() {
            let slide = shape
                .at(&scene.pos)
                .move_and_slide(obstacles(tiles), scene.vel, DT);
            let run = Vec2::new(scene.vel.x, 0.0);
            let ran = slide.moved.x - run.x * DT;
            let hits = slide.hits();
            let on_floor = !hits.is_empty() && hits.iter().all(|hit| hit.normal.y > 0.999);
            assert!(
                on_floor && ran.abs() < 1e-5 && (slide.vel - run).length() < 1e-3,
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
    slide(c, "box", Box2d::new(Vec2::new(0.5, 1.0)));
    slide(c, "ball", Ball::new(0.5));
    let capsule = Capsule::new(Vec2::new(0.0, -0.6), Vec2::new(0.0, 0.6), 0.3);
    slide(c, "capsule", capsule);
}

criterion_group! {
    name = benches;
    config = common::criterion();
    targets = characters
}
criterion_main!(benches);
