//! What the 2D and 3D benchmarks share: drawing the pairs, timing a query over them, and
//! checking first that every implementation gives the same answers.

use std::fmt::Debug;
use std::hint::black_box;
use std::time::Duration;

use criterion::{Bencher, Criterion};

/// How many pairs each benchmark draws: few enough to stay in the cache, as a game's hot loop
/// would. A power of two, so that [`Order`] draws one with a shift.
pub const PAIRS: usize = 1024;
const _: () = assert!(PAIRS.is_power_of_two());

/// Criterion's settings for every benchmark: these are short, steady loops, and there are a
/// couple of hundred of them.
pub fn criterion() -> Criterion {
    Criterion::default()
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(1))
}

/// A small deterministic generator (SplitMix64), so that every run draws the same pairs.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `lo..hi`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        let unit = (self.next() >> 40) as f32 / (1u64 << 24) as f32;
        lo + (hi - lo) * unit
    }
}

/// Answers close enough to count as the same, as the implementations round differently and
/// some iterate to a tolerance: times to 1e-3, and vectors to 1e-2 of their length, as parry's
/// casts of a 3D ball against a box iterate, and their normals are off by a few thousandths. A
/// formula with a wrong sign or the wrong side is off by far more.
pub trait Close {
    fn close(&self, other: &Self) -> bool;
}

impl Close for bool {
    fn close(&self, other: &Self) -> bool {
        self == other
    }
}

impl Close for f32 {
    fn close(&self, other: &Self) -> bool {
        (self - other).abs() <= 1e-3 * (1.0 + self.abs().max(other.abs()))
    }
}

/// `toi_and_exit`'s entry and exit.
impl Close for (f32, f32) {
    fn close(&self, other: &Self) -> bool {
        self.0.close(&other.0) && self.1.close(&other.1)
    }
}

impl<T: Close> Close for Option<T> {
    fn close(&self, other: &Self) -> bool {
        match (self, other) {
            (Some(a), Some(b)) => a.close(b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl Close for auburn2d::Vec2 {
    fn close(&self, other: &Self) -> bool {
        self.distance(*other) <= 1e-2 * (1.0 + self.length().max(other.length()))
    }
}

impl Close for auburn3d::Vec3 {
    fn close(&self, other: &Self) -> bool {
        self.distance(*other) <= 1e-2 * (1.0 + self.length().max(other.length()))
    }
}

/// The time, and the normal unless the shapes overlap from the start: parry gives none for a
/// point inside a shape. The point isn't compared, as it can be anywhere along a side.
impl Close for auburn2d::prelude::CastHit {
    fn close(&self, other: &Self) -> bool {
        self.time.close(&other.time) && (self.time == 0.0 || self.normal.close(&other.normal))
    }
}

/// As in 2D.
impl Close for auburn3d::prelude::CastHit {
    fn close(&self, other: &Self) -> bool {
        self.time.close(&other.time) && (self.time == 0.0 || self.normal.close(&other.normal))
    }
}

/// One query for one kind of pair, timed for auburn, for parry and for the hand-written
/// formula if there is one.
///
/// First the formula has to agree with parry or with auburn on every pair, so that the
/// benchmark times what it says: a formula with a wrong sign or the wrong side agrees with
/// neither. Where auburn's answers differ from the formula's, or from parry's if there is none,
/// it says so, without stopping: finding out how wrong auburn is is the randomized suites' job.
/// So it does where parry's alone differ from the formula's, as where parry stops short.
pub fn compare<R: Close + Debug>(
    c: &mut Criterion,
    id: &str,
    auburn: impl Fn(usize) -> R,
    parry: impl Fn(usize) -> R,
    formula: Option<impl Fn(usize) -> R>,
) {
    let (mut ours_differ, mut theirs_differ) = (Differ::default(), Differ::default());
    for i in 0..PAIRS {
        let (expected, theirs) = match &formula {
            Some(formula) => (formula(i), Some(parry(i))),
            None => (parry(i), None),
        };
        let ours = auburn(i);
        if let Some(theirs) = theirs {
            assert!(
                expected.close(&theirs) || expected.close(&ours),
                "{id}, pair {i}: the formula gives {expected:?}, parry {theirs:?} and auburn \
                 {ours:?}"
            );
            theirs_differ.add(i, &theirs, &expected);
        }
        ours_differ.add(i, &ours, &expected);
    }
    let reference = if formula.is_some() {
        "the formula"
    } else {
        "parry"
    };
    ours_differ.say(&format!("{id}: auburn differs from {reference}"));
    theirs_differ.say(&format!("{id}: parry differs from the formula"));

    let mut group = c.benchmark_group(id);
    group.bench_function("auburn", |b| run(b, &auburn));
    group.bench_function("parry", |b| run(b, &parry));
    if let Some(formula) = &formula {
        group.bench_function("formula", |b| run(b, formula));
    }
    group.finish();
}

/// The pairs on which one implementation's answers differ from another's: how many, and the
/// first.
#[derive(Default)]
struct Differ {
    count: usize,
    first: Option<String>,
}

impl Differ {
    fn add<R: Close + Debug>(&mut self, i: usize, answer: &R, expected: &R) {
        if !answer.close(expected) {
            self.count += 1;
            self.first
                .get_or_insert_with(|| format!("pair {i}: {answer:?}, not {expected:?}"));
        }
    }

    fn say(&self, who: &str) {
        if let Some(first) = &self.first {
            println!("{who} on {} of {PAIRS} pairs, such as {first}", self.count);
        }
    }
}

/// Times `query` over the pairs in an [`Order`], one pair per iteration.
///
/// The loop and each query's closure are `#[inline(always)]`, so that the loop compiles to
/// what a game's own loop would: the query's code in it, inlined or called as the
/// implementation's own attributes have it. LLVM would otherwise call some of the closures out
/// of line, more often the larger ones, and copy their answers back through memory, as
/// `black_box` takes them whole: a load that spans the separate stores of an `Option`'s tag and
/// fields stalls, and that took 4.5 ns.
pub fn run<R>(b: &mut Bencher<'_>, query: &impl Fn(usize) -> R) {
    let mut order = Order(0);
    b.iter(
        #[inline(always)]
        || {
            // Through `*query` rather than `query`, which would go through `&F`'s own `Fn`, a
            // call that isn't inlined.
            (*query)(black_box(order.next()))
        },
    );
}

/// The order in which [`run`] queries the pairs: drawn as it goes, the same on every run, and
/// never round again in the same order, as a game's pairs don't come round.
///
/// In an order that comes round, the branch predictor learns which pairs hit, as far as where
/// the loop lands lets it, and a query that branches on them takes the time of what it learned.
/// Taken in turn, 3D box–box `penetrates` at `Vec3` took 1.5 ns at some addresses and 6.4 at
/// others, with the loop the same to the byte, and the formula's 1.7: the predictor learned
/// 8192 pairs in turn as well. Through a table of 64 orders of the 1024, the formula's took
/// from 2.0 ns to 6.8 from one run of the same binary to the next. Drawn as they go, they took
/// 15.9 and 8.2 in #70, run after run: a branch on the pairs costs what it would in a game.
///
/// The top bits of a linear congruential generator: a multiply and an add on each query, a
/// chain of 4 cycles, shorter than any query's. With the loads from anywhere among the pairs,
/// it costs about 0.2 ns: the formula's `collides` of two 3D boxes, which doesn't branch on
/// them, takes 1.42 ns, where it took 1.24 in turn.
struct Order(u64);

impl Order {
    #[inline(always)]
    fn next(&mut self) -> usize {
        // Knuth's MMIX.
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> (64 - PAIRS.trailing_zeros())) as usize
    }
}

/// A formula as a closure that the benchmark's loop inlines, as a game writes its formula into
/// its loop: `formula!(f)` for `collides` and `penetrates`, and `formula!(f, vel)` for the
/// casts. The references are typed, so that the closure takes any lifetimes, as the function
/// does.
///
/// Passed as itself, a function goes through the shim that makes it a `Fn`, which isn't
/// `#[inline(always)]` though the function is, and LLVM kept the larger formulas out of line:
/// a ball's casts against a box in 2D, and a box's `cast` in both, among them. Their times took
/// in a call, and their answers came back through memory.
macro_rules! formula {
    ($f:path) => {
        #[inline(always)]
        |a: &_, b: &_| $f(a, b)
    };
    ($f:path, vel) => {
        #[inline(always)]
        |a: &_, b: &_, vel| $f(a, b, vel)
    };
}
pub(crate) use formula;
