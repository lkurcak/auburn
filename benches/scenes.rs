//! What `own2d` and `own3d` share: their pairs drawn by scene, a miss, a hit from outside and an
//! overlap apart, and how many support points each query asks for.
//!
//! A game's own shapes take each scene by steps of its own: a miss is found out by the ray cast's
//! first few, a hit takes the rest of them and the contact there, and shapes that overlap take
//! EPA and the steps after it. In a loop that mixes the three, a change to one of those is a few
//! percent of the time, or the other scenes' noise.

use std::fmt;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common::PAIRS;

/// How a pair meets, as its shapes are and move now.
#[derive(Clone, Copy)]
pub enum Scene {
    /// They are apart, and `a` never reaches `b`.
    Miss,
    /// They are apart, and `a` reaches `b`.
    Hit,
    /// They overlap now.
    Overlap,
}

impl Scene {
    const ALL: [Self; 3] = [Self::Miss, Self::Hit, Self::Overlap];

    /// The scene of a pair by its `toi`, which is 0 where the shapes overlap now.
    pub fn of(toi: Option<f32>) -> Self {
        match toi {
            None => Self::Miss,
            Some(0.0) => Self::Overlap,
            Some(_) => Self::Hit,
        }
    }
}

/// As in a benchmark's id.
impl fmt::Display for Scene {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Miss => "miss",
            Self::Hit => "hit",
            Self::Overlap => "overlap",
        })
    }
}

/// The pairs of one scene.
pub struct Drawn<P> {
    pub scene: Scene,
    /// How many pairs were drawn for each scene to have its [`PAIRS`], and how many of them were
    /// this one's: what a time over pairs as they come weighs this scene by.
    share: (usize, usize),
    /// The first [`PAIRS`] of them.
    pub pairs: Vec<P>,
}

/// The pairs of `drawn` by scene, until there are [`PAIRS`] of each: as many as the other
/// benchmarks have, so that the branch predictor learns no more of a rarer scene's.
pub fn by_scene<P>(
    drawn: impl Iterator<Item = P>,
    scene_of: impl Fn(&P) -> Scene,
) -> [Drawn<P>; 3] {
    let mut scenes = Scene::ALL.map(|scene| Drawn {
        scene,
        share: (0, 0),
        pairs: Vec::with_capacity(PAIRS),
    });
    for pair in drawn {
        let its = &mut scenes[scene_of(&pair) as usize];
        its.share.0 += 1;
        if its.pairs.len() < PAIRS {
            its.pairs.push(pair);
        }
        if scenes.iter().all(|scene| scene.pairs.len() == PAIRS) {
            break;
        }
    }
    let all = scenes.iter().map(|scene| scene.share.0).sum();
    for scene in &mut scenes {
        scene.share.1 = all;
    }
    scenes
}

/// A shape that counts how often it is asked for a support point, for [`points`] alone: the
/// timed loops have the shape as it is.
///
/// Only a pair's `a` is one. Every support point of the pair's Minkowski difference asks each of
/// the two shapes once, so what `a` is asked is how many of them the query took.
pub struct Counted<S>(pub S);

impl<S> Counted<S> {
    /// The shape, asked once more.
    pub fn asked(&self) -> &S {
        ASKED.fetch_add(1, Ordering::Relaxed);
        &self.0
    }
}

/// How often every [`Counted`] shape has been asked.
static ASKED: AtomicUsize = AtomicUsize::new(0);

/// How many support points a query takes, over a scene's pairs.
pub struct Points {
    mean: f64,
    most: usize,
}

/// The support points that `query` takes of the [`PAIRS`] pairs, whose `a` is a [`Counted`].
pub fn points<R>(query: impl Fn(usize) -> R) -> Points {
    let (mut sum, mut most) = (0, 0);
    for i in 0..PAIRS {
        let before = ASKED.load(Ordering::Relaxed);
        black_box(query(i));
        let asked = ASKED.load(Ordering::Relaxed) - before;
        sum += asked;
        most = most.max(asked);
    }
    Points {
        mean: sum as f64 / PAIRS as f64,
        most,
    }
}

impl fmt::Display for Points {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!("{:.1} ({})", self.mean, self.most))
    }
}

/// Prints the support points of the five queries of a kind of pair, a line for each scene, as
/// `points_of` counts them over its pairs.
pub fn say_points<P>(id: &str, scenes: &[Drawn<P>], points_of: impl Fn(&[P]) -> [Points; 5]) {
    println!(
        "{:<41}{:>9}{:>12}{:>12}{:>12}{:>12}{:>14}",
        "support points, mean (most)",
        "of pairs",
        "collides",
        "penetrates",
        "toi",
        "cast",
        "toi_and_exit",
    );
    for Drawn {
        scene,
        share: (its, all),
        pairs,
    } in scenes
    {
        let [collides, penetrates, toi, cast, toi_and_exit] = points_of(pairs);
        println!(
            "{:<41}{:>8.0}%{collides:>12}{penetrates:>12}{toi:>12}{cast:>12}{toi_and_exit:>14}",
            format!("{id}/{scene}"),
            100.0 * *its as f64 / *all as f64,
        );
    }
}
