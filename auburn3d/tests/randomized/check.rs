//! The checks. Each one runs seeded cases for one pair of shapes under one transformation
//! type and compares the library with the ground truth.
//!
//! A check is compiled once. It takes a [`Pair`], which draws it scenes with their types
//! forgotten, a `dyn` [`Overlaps`] or [`Casts`], and only that trait's few methods, which ask
//! the library, are compiled for each pair under each transformation: as CI builds the suite,
//! each copy of a generic function is compiled whole, and the checks, generic over the pair,
//! were a third of it (`CLAUDE.md`, Tests).

use crate::sample::{Config, Place, Rng, Sample, velocity, wide};
use crate::truth::{Geometry, Truth, contact, depth_of};
use auburn3d::prelude::*;
use auburn3d::shape::Primitive;
use bevy_math::DVec3;
use std::fmt::Write;

/// How many cases each check runs: `base`, times `AUBURN_RANDOMIZED_SCALE` when it is set.
pub fn cases(base: usize) -> usize {
    let scale = std::env::var("AUBURN_RANDOMIZED_SCALE").map_or(1, |s| {
        s.parse()
            .expect("AUBURN_RANDOMIZED_SCALE must be a positive integer")
    });
    base * scale
}

/// One check's result.
pub struct Outcome {
    label: String,
    wanted: usize,
    cases: usize,
    skipped: usize,
    failures: usize,
    examples: Vec<String>,
    /// How many ways out `cast` gave, and how many of them were [`TURNED`] or more from the
    /// shortest near them, with the furthest of those.
    ways_out: usize,
    turned: usize,
    furthest: Option<(f64, String)>,
}

/// How far, in radians, a way out can turn from the shortest near it before [`Report::finish`]
/// counts it, and how many of a test's ways out can.
///
/// [`contact_error`] holds a way out by how far the shapes' set reaches along it, which grows
/// with the square of that turn: 0.06 rad is within the `base` tests' slack on a curve of radius
/// 1, so a step that only turns the normal changes no answer of theirs. No bound on each turn
/// shows such a step either: where the reach is nearly level, a rounding turns the shortest way
/// itself by any angle, by up to 0.5 rad of the tests' cases. How many turn does: at 1000 times
/// the cases, 0.008% of a test's are past `TURNED`, at most, where 1e4 from the origin, of a game's
/// own shapes measured in the world, not each from its own origin, 7.1% were. A test of 800 ways
/// out can have one or two by chance, so [`FEW_TURNED`] always can.
const TURNED: f64 = 1e-2;
const MOST_TURNED: f64 = 1.5e-4;
const FEW_TURNED: f64 = 2.0;

impl Outcome {
    fn new(label: String, wanted: usize) -> Self {
        Self {
            label,
            wanted,
            cases: 0,
            skipped: 0,
            failures: 0,
            examples: Vec::new(),
            ways_out: 0,
            turned: 0,
            furthest: None,
        }
    }

    fn fail(&mut self, example: String) {
        self.failures += 1;
        if self.examples.len() < 3 {
            self.examples.push(example);
        }
    }

    /// Counts the way out along `normal`, a unit vector, of `scene`, whose truth is `truth`.
    fn way_out(&mut self, normal: Vec3, truth: &Truth, scene: &dyn Casts) {
        let n = wide(normal).normalize();
        let shortest = truth.shortest_near(n);
        let turn = n.angle_between(shortest);
        self.ways_out += 1;
        if turn > TURNED {
            self.turned += 1;
            if self.furthest.as_ref().is_none_or(|&(most, _)| turn > most) {
                self.furthest = Some((turn, format!("{}: out along {n}", scene.describe())));
            }
        }
    }

    fn is_ok(&self) -> bool {
        // A check that skips most of its cases tests nothing.
        self.failures == 0 && 2 * self.cases >= self.wanted
    }
}

/// Collects outcomes and fails the test with all of them at once.
#[derive(Default)]
pub struct Report(Vec<Outcome>);

impl Report {
    pub fn push(&mut self, outcome: Outcome) {
        self.0.push(outcome);
    }

    pub fn finish(self) {
        let bad: Vec<_> = self.0.iter().filter(|o| !o.is_ok()).collect();
        let (ways_out, turned) = (self.0.iter()).fold((0, 0), |(ways, turned), o| {
            (ways + o.ways_out, turned + o.turned)
        });
        let most_turned = FEW_TURNED + MOST_TURNED * ways_out as f64;
        let too_many_turned = turned as f64 > most_turned;
        if bad.is_empty() && !too_many_turned {
            return;
        }
        let mut msg = format!("{} of {} checks failed\n", bad.len(), self.0.len());
        if too_many_turned {
            let _ = writeln!(
                msg,
                "\n{turned} of {ways_out} ways out are more than {TURNED} rad from the shortest near \
                 them, where {most_turned:.0} can be"
            );
            for o in &self.0 {
                if let Some((turn, scene)) = &o.furthest {
                    let _ = writeln!(
                        msg,
                        "  {}: {} of {}, by up to {turn:.3}, {scene}",
                        o.label, o.turned, o.ways_out
                    );
                }
            }
        }
        for o in bad {
            let _ = writeln!(
                msg,
                "\n{}: {} of {} cases wrong ({} skipped as too close to call)",
                o.label, o.failures, o.cases, o.skipped
            );
            for e in &o.examples {
                let _ = writeln!(msg, "  {e}");
            }
        }
        panic!("{msg}");
    }
}

/// A pair of shapes, `a` placed by one type of transformation and `b` by another, for a check to
/// draw scenes of: `S` is what the check asks of a scene, [`Overlaps`] or [`Casts`].
pub struct Pair<S: ?Sized> {
    /// The names of `a` and `b`, and of what places each.
    names: [&'static str; 4],
    /// Draws a scene.
    draw: fn(&mut Rng, &Config) -> Box<S>,
}

impl<S: ?Sized> Pair<S> {
    /// The check's name, which also seeds its cases.
    fn label(&self, check: &str, cfg: &Config) -> String {
        let [a, b, ta, tb] = self.names;
        let place = if ta == tb {
            ta.to_string()
        } else {
            format!("{ta} and {tb}")
        };
        format!("{check} {a}-{b} @{place} ({})", cfg.name)
    }
}

/// An `A` and a `B`, both placed by a `T`, for [`collides`] and [`penetrates`].
pub fn overlaps<A: Sample, B: Sample, T: Place>() -> Pair<dyn Overlaps> {
    Pair {
        names: [A::NAME, B::NAME, T::NAME, T::NAME],
        draw: |rng, cfg| Box::new(Scene::<A, B, T, T>::sample(rng, cfg)),
    }
}

/// An `A` placed by a `TA` and a `B` placed by a `TB`, for the casts' checks.
pub fn casts<A: Sample, B: Sample, TA: Place, TB: Place>() -> Pair<dyn Casts> {
    Pair {
        names: [A::NAME, B::NAME, TA::NAME, TB::NAME],
        draw: |rng, cfg| Box::new(Scene::<A, B, TA, TB>::sample(rng, cfg)),
    }
}

struct Scene<A, B, TA, TB> {
    a: A,
    b: B,
    ta: TA,
    tb: TB,
}

impl<A: Sample, B: Sample, TA: Place, TB: Place> Scene<A, B, TA, TB> {
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Self {
            a: A::sample(rng, cfg),
            b: B::sample(rng, cfg),
            ta: TA::sample(rng, cfg),
            tb: TB::sample(rng, cfg),
        }
    }
}

/// A scene with its types forgotten.
pub trait Case {
    fn describe(&self) -> String;

    /// The geometry of `a`.
    fn a(&self) -> Geometry;

    /// The geometry of `b`.
    fn b(&self) -> Geometry;
}

impl<A: Sample, B: Sample, TA: Place, TB: Place> Case for Scene<A, B, TA, TB> {
    fn describe(&self) -> String {
        format!(
            "a = {:?} at {:?}, b = {:?} at {:?}",
            self.a, self.ta, self.b, self.tb
        )
    }

    fn a(&self) -> Geometry {
        self.a.geometry(&self.ta)
    }

    fn b(&self) -> Geometry {
        self.b.geometry(&self.tb)
    }
}

/// What the library says of a scene as it is, each way round: of `a` against `b`, and then of
/// `b` against `a`.
///
/// A trait of its own, apart from [`Casts`]: every method of a trait is compiled for each pair a
/// check takes by it, whether the check calls it or not, and in one trait, each pair of the
/// casts' checks, under each pair of transformations, had `collides` and `penetrates` compiled
/// too, both ways round.
pub trait Overlaps: Case {
    fn collides(&self) -> [bool; 2];
    fn penetrates(&self) -> [Option<Vec3>; 2];
}

impl<A: Sample, B: Sample, T: Place> Overlaps for Scene<A, B, T, T> {
    fn collides(&self) -> [bool; 2] {
        let (a, b) = (self.a.at(&self.ta), self.b.at(&self.tb));
        [a.collides(&b), b.collides(&a)]
    }

    fn penetrates(&self) -> [Option<Vec3>; 2] {
        let (a, b) = (self.a.at(&self.ta), self.b.at(&self.tb));
        [a.penetrates(&b), b.penetrates(&a)]
    }
}

/// What the library's casts say of a scene, with `a` moving at `vel`, and how [`far`] moves
/// `a` away.
pub trait Casts: Case {
    /// Where the library has the origin of `a`, and of `b`.
    fn origins(&self) -> [Vec3; 2];
    fn toi(&self, vel: Vec3) -> Option<f32>;
    fn toi_and_exit(&self, vel: Vec3) -> Option<(f32, f32)>;
    fn cast(&self, vel: Vec3) -> Option<CastHit>;

    /// What `a` and `b` are, for the library's formulas.
    fn primitives(&self) -> [Primitive<'_>; 2];

    /// Where `a`'s origin is, computed in f64.
    fn origin(&self) -> DVec3;

    /// Puts `a`'s origin at `to`, with `a` otherwise as it is.
    fn move_a_to(&mut self, to: Vec3);
}

impl<A: Sample, B: Sample, TA: Place, TB: Place> Casts for Scene<A, B, TA, TB> {
    fn origins(&self) -> [Vec3; 2] {
        [self.ta.apply_to_origin(), self.tb.apply_to_origin()]
    }

    fn toi(&self, vel: Vec3) -> Option<f32> {
        self.a.at(&self.ta).toi(&self.b.at(&self.tb), vel)
    }

    fn toi_and_exit(&self, vel: Vec3) -> Option<(f32, f32)> {
        self.a.at(&self.ta).toi_and_exit(&self.b.at(&self.tb), vel)
    }

    fn cast(&self, vel: Vec3) -> Option<CastHit> {
        self.a.at(&self.ta).cast(&self.b.at(&self.tb), vel)
    }

    fn primitives(&self) -> [Primitive<'_>; 2] {
        [self.a.primitive(), self.b.primitive()]
    }

    fn origin(&self) -> DVec3 {
        self.ta.world(Vec3::ZERO)
    }

    fn move_a_to(&mut self, to: Vec3) {
        self.ta = self.ta.translated_to(to);
    }
}

/// `collides` agrees with the truth in both directions, and `penetrates` returns a finite
/// vector exactly when `collides` is true.
pub fn collides(pair: &Pair<dyn Overlaps>, cfg: &Config, n: usize) -> Outcome {
    let label = pair.label("collides", cfg);
    let mut rng = Rng::from_label(&label);
    let mut out = Outcome::new(label, n);
    let tol = cfg.tolerance();
    for _ in 0..n {
        let s = (pair.draw)(&mut rng, cfg);
        let depth = Truth::new(&s.a(), &s.b()).depth(DVec3::ZERO);
        let ([ab, ba], [pab, pba]) = (s.collides(), s.penetrates());
        let consistent = pab.is_some() == ab
            && pba.is_some() == ba
            && pab.is_none_or(|p| p.is_finite())
            && pba.is_none_or(|p| p.is_finite());
        if depth.abs() <= tol && consistent {
            out.skipped += 1;
            continue;
        }
        out.cases += 1;
        let truth = depth > 0.0;
        if (depth.abs() > tol && (ab != truth || ba != truth)) || !consistent {
            out.fail(format!(
                "{}: depth {depth:.6}, a.collides(b) = {ab}, b.collides(a) = {ba}, \
                 a.penetrates(b) = {pab:?}, b.penetrates(a) = {pba:?}",
                s.describe()
            ));
        }
    }
    out
}

/// For overlapping shapes, `penetrates` returns the shortest vector that separates them, in
/// both directions.
pub fn penetrates(pair: &Pair<dyn Overlaps>, cfg: &Config, n: usize) -> Outcome {
    let label = pair.label("penetrates", cfg);
    let mut rng = Rng::from_label(&label);
    let mut out = Outcome::new(label, n);
    let tol = cfg.tolerance();
    // Only overlapping cases count, so draw until there are enough.
    for _ in 0..50 * n {
        if out.cases == n {
            break;
        }
        let s = (pair.draw)(&mut rng, cfg);
        let truth = Truth::new(&s.a(), &s.b());
        let depth = truth.depth(DVec3::ZERO);
        if depth <= tol {
            continue;
        }
        out.cases += 1;
        let [pab, pba] = s.penetrates();
        let slack = 5.0 * tol + 0.01 * depth;
        let reversed = truth.reversed();
        let directions = [
            ("a.penetrates(b)", pab, truth),
            ("b.penetrates(a)", pba, reversed),
        ];
        for (call, p, truth) in directions {
            let ok = p.is_some_and(|p| {
                let p = wide(p);
                (p.length() - depth).abs() <= slack && truth.depth(p).abs() <= slack
            });
            if !ok {
                let after = p.map(|p| truth.depth(wide(p)));
                out.fail(format!(
                    "{}: depth {depth:.6}, {call} = {p:?} (length {:?}), depth left after \
                     moving by it {after:?}",
                    s.describe(),
                    p.map(Vec3::length),
                ));
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Toi,
    ToiAndExit,
    Cast,
}

impl Kind {
    /// The cast's answer for `scene`, with `a` moving at `vel`.
    fn ask(self, scene: &dyn Casts, vel: Vec3) -> Hit {
        match self {
            Kind::Toi => Hit::Time(scene.toi(vel)),
            Kind::ToiAndExit => Hit::Span(scene.toi_and_exit(vel), scene.toi(vel)),
            Kind::Cast => Hit::Contact(scene.cast(vel), scene.toi(vel)),
        }
    }
}

/// A cast's answer.
#[derive(Clone, Copy, Debug)]
enum Hit {
    Time(Option<f32>),
    /// `toi_and_exit`'s span, and the time `toi` gives, which should be its entry.
    Span(Option<(f32, f32)>, Option<f32>),
    /// `cast`'s hit, and the time `toi` gives, which should be the hit's.
    Contact(Option<CastHit>, Option<f32>),
}

impl Hit {
    /// The hit's time, as `Time` has it, for `Contact`.
    fn time(self) -> Option<Option<f32>> {
        match self {
            Hit::Contact(hit, _) => Some(hit.map(|hit| hit.time)),
            _ => None,
        }
    }

    /// Why `toi_and_exit` doesn't enter when `toi` says, to the bit, if it doesn't. That holds
    /// for every case, grazes too.
    fn entry_error(self) -> Option<String> {
        match self {
            Hit::Span(span, toi) if span.map(|(entry, _)| entry) != toi => {
                Some(format!("toi_and_exit gives {span:?}, but toi {toi:?}"))
            }
            _ => None,
        }
    }
}

/// How far off [`contact_error`] lets a contact be.
#[derive(Clone, Copy)]
struct Within {
    /// How far the plane across the normal can cut into the shapes.
    cut: f64,
    /// How far the point can be outside either shape, or from the one where they touch.
    off: f64,
    /// How far the normal can go along `vel`, both unit vectors: a graze goes square on to it.
    graze: f64,
}

impl Within {
    /// A contact as good as the casts' tolerance.
    fn tolerance(tolerance: f64) -> Self {
        Self {
            cut: tolerance,
            off: tolerance,
            graze: 1e-3,
        }
    }
}

/// How far, in radians, the way along which the library finds where a curve touches can be from the
/// contact's normal, as its own `TILT` has it. The point is then that times the curve's radius along
/// the curve from where the shapes touch: within the casts' tolerance on a ball, but not on one
/// stretched until its flat side's radius is 60, as an uneven scale from 0.3 to 3 can, where it was up
/// to 3e-3 off, past the tolerance for 1 cast in 180,000. The point is still on both shapes, to the
/// tolerance.
const TILT: f64 = 1e-4;

/// Why `hit` doesn't touch the way it says, if it doesn't: its normal is a unit vector out of
/// `b`, and once `a` has moved to where they touch, the plane across it through `point` keeps
/// them apart, and `point` is on both. Where they overlap at time 0, `a` moves out along the
/// normal by the depth: if the normal isn't the shortest way out, they still overlap then, and
/// no plane across it keeps them apart. Where they first touch later, `a` moves into `b`, against
/// the normal: where both are flat, as segments are, a plane across the normal keeps them apart
/// either way round.
fn contact_error(
    hit: CastHit,
    vel: Vec3,
    truth: &Truth,
    start: DVec3,
    within: Within,
) -> Option<String> {
    let (a, b) = truth.shapes();
    let n = wide(hit.normal);
    if !hit.point.is_finite() || (n.length() - 1.0).abs() > 1e-5 {
        return Some(format!("normal of length {}", n.length()));
    }
    let shift = start
        + if hit.time > 0.0 {
            wide(vel) * f64::from(hit.time)
        } else {
            // As deep as a search has a stretched shape, unless it goes out this way by less.
            n * truth.depth(start).min(-truth.gap(n, start)).max(0.0)
        };
    let into = n.dot(wide(vel).normalize());
    if hit.time > 0.0 && into > within.graze {
        return Some(format!("the normal goes along vel, by {into:.3e}"));
    }
    let gap = truth.gap(n, shift);
    let p = wide(hit.point);
    let moved = a.shifted(shift);
    let (in_a, in_b) = (depth_of(p, &moved), depth_of(p, b));
    // Where a point or a ball touches, only one point will do.
    let off = contact(&moved, b).map_or(0.0, |q| (p - q).length());
    let outside = (-in_a).max(-in_b);
    let along = within.off + TILT * a.flattest().max(b.flattest());
    (gap < -within.cut || outside > within.off || off > along).then(|| {
        format!(
            "the plane across the normal cuts {:.3e} into them, the point is {:.3e} outside a \
             and {:.3e} outside b, and {off:.3e} from where they touch",
            -gap, -in_a, -in_b
        )
    })
}

fn close(got: f32, want: f64, slack: f64) -> bool {
    (f64::from(got) - want).abs() <= slack + 1e-4 * want.abs()
}

/// The cast `kind`, with `a` moving at a nonzero velocity, agrees with the truth. `a` is placed
/// by a `TA` and `b` by a `TB`.
pub fn cast(pair: &Pair<dyn Casts>, cfg: &Config, n: usize, kind: Kind) -> Outcome {
    let label = pair.label(&format!("{kind:?}"), cfg);
    let mut rng = Rng::from_label(&label);
    let mut out = Outcome::new(label, n);
    let tol = cfg.tolerance();
    for _ in 0..n {
        let s = (pair.draw)(&mut rng, cfg);
        let [from, to] = s.origins();
        let vel = velocity(&mut rng, cfg, from, to);
        let got = kind.ask(&*s, vel);
        if let Some(error) = got.entry_error() {
            out.fail(format!("{}, vel = {vel:?}: {error}", s.describe()));
        }
        let truth = Truth::new(&s.a(), &s.b());
        let sweep = truth.sweep(wide(vel));
        let slack = 5.0 * tol / wide(vel).length();
        // A graze, or a cast that starts just as the shapes separate, could go either way.
        let leaving_now = sweep.overlap.is_some_and(|(_, exit)| exit.abs() < slack);
        if sweep.max_depth.abs() < tol || leaving_now {
            out.skipped += 1;
            continue;
        }
        out.cases += 1;
        // The truth's overlap is over all of time, and the casts answer from now on.
        let want = sweep
            .overlap
            .filter(|&(_, exit)| exit >= 0.0)
            .map(|(entry, exit)| (entry.max(0.0), exit));
        let time = |t: Option<f32>| match (t, want) {
            (None, None) => true,
            (Some(t), Some((entry, _))) => close(t, entry, slack),
            _ => false,
        };
        let mut error = None;
        let ok = match got {
            Hit::Time(t) => time(t),
            Hit::Span(span, _) => match (span, want) {
                (None, None) => true,
                (Some((entry, exit)), Some((want_entry, want_exit))) => {
                    close(entry, want_entry, slack) && close(exit, want_exit, slack)
                }
                _ => false,
            },
            Hit::Contact(hit, toi) => {
                error = hit.and_then(|hit| {
                    contact_error(hit, vel, &truth, DVec3::ZERO, Within::tolerance(tol))
                });
                if let Some(hit) = hit.filter(|hit| hit.time == 0.0 && error.is_none()) {
                    out.way_out(hit.normal, &truth, &*s);
                }
                time(toi) && got.time() == Some(toi) && error.is_none()
            }
        };
        if !ok {
            out.fail(format!(
                "{}, vel = {vel:?}: got {got:?}, want (entry, exit) = {want:?}{}",
                s.describe(),
                error.map_or(String::new(), |e| format!(": {e}"))
            ));
        }
    }
    out
}

/// The cast `kind` at zero velocity reports the overlap the shapes have now: `None` if they are
/// apart, and if they overlap, an overlap that lasts forever: from 0 to infinity.
pub fn cast_at_rest(pair: &Pair<dyn Casts>, cfg: &Config, n: usize, kind: Kind) -> Outcome {
    let label = pair.label(&format!("{kind:?} at rest"), cfg);
    let mut rng = Rng::from_label(&label);
    let mut out = Outcome::new(label, n);
    let tol = cfg.tolerance();
    for _ in 0..n {
        let s = (pair.draw)(&mut rng, cfg);
        let vel = Vec3::new(rng.zero(), rng.zero(), rng.zero());
        let got = kind.ask(&*s, vel);
        if let Some(error) = got.entry_error() {
            out.fail(format!("{}, vel = {vel:?}: {error}", s.describe()));
        }
        let truth = Truth::new(&s.a(), &s.b());
        let depth = truth.depth(DVec3::ZERO);
        if depth.abs() < tol {
            out.skipped += 1;
            continue;
        }
        out.cases += 1;
        let want = (depth > 0.0).then_some((0.0, f32::INFINITY));
        let mut error = None;
        let ok = match got {
            Hit::Time(t) => t == want.map(|(entry, _)| entry),
            Hit::Span(span, _) => span == want,
            Hit::Contact(hit, toi) => {
                error = hit.and_then(|hit| {
                    contact_error(hit, vel, &truth, DVec3::ZERO, Within::tolerance(tol))
                });
                if let Some(hit) = hit.filter(|hit| hit.time == 0.0 && error.is_none()) {
                    out.way_out(hit.normal, &truth, &*s);
                }
                toi == want.map(|(entry, _)| entry) && got.time() == Some(toi) && error.is_none()
            }
        };
        if !ok {
            out.fail(format!(
                "{}, vel = {vel:?}: got {got:?}, depth {depth:.6}{}",
                s.describe(),
                error.map_or(String::new(), |e| format!(": {e}"))
            ));
        }
    }
    out
}

/// How far off [`far`] lets a cast from far away be: `roundings` of how far it came, and
/// `of_size` of how far the two shapes reach together.
#[derive(Clone, Copy)]
pub struct Slack {
    roundings: f64,
    of_size: f64,
}

impl Slack {
    /// Every pair's, as each is exact but for rounding, and for a tolerance of 1e-5 of a size: a
    /// sweep's in its ties, of the shapes', and the ray cast's through the support functions, of
    /// the set of the moves that put one shape onto the other, which can be up to twice as far as
    /// the two reach together.
    pub const EXACT: Self = Self {
        roundings: 8.0,
        of_size: 2e-5,
    };
}

/// Whether the library takes a pair, of geometries `a` and `b`, as a point against a rounded box,
/// by one formula: a point or a ball against any shape but a polyhedron or one of the game's own,
/// where one is rounded, and a capsule against a box, a segment or a capsule turned the same way,
/// or a quarter turn from it.
fn by_formula(shapes: [Primitive<'_>; 2], a: &Geometry, b: &Geometry) -> bool {
    use Primitive::{Ball, Capsule, Other, Point, Poly3d};
    if a.ellipsoid().is_some() || b.ellipsoid().is_some() {
        return false;
    }
    match shapes.into() {
        (Poly3d(_) | Other, _) | (_, Poly3d(_) | Other) => false,
        (Point | Ball(_), _) | (_, Point | Ball(_)) => a.radius() + b.radius() > 0.0,
        (Capsule(_), _) | (_, Capsule(_)) => {
            let axes = |g: &Geometry| match g {
                Geometry::Box { axes, .. } => axes.to_vec(),
                Geometry::Capsule { a, b, .. } => vec![(*b - *a).normalize()],
                _ => unreachable!("neither a box, a segment nor a capsule"),
            };
            (axes(a).iter())
                .all(|u| (axes(b).iter()).all(|w| u.dot(*w).abs().min(u.cross(*w).length()) < 1e-6))
        }
        _ => false,
    }
}

/// How far away [`far`] casts from: from `b`'s middle to `a`'s.
const FAR: [f64; 5] = [10.0, 100.0, 1e3, 1e4, 1e5];

/// From far away, a cast hits as it should: `a`, cast straight through `b`'s middle from each of
/// [`FAR`] away, enters `b`, by `toi_and_exit`, before its middle passes `b`'s, and leaves it
/// after, and the shapes are no further into each other or apart, by the truth, at either time,
/// than `slack`; `cast` hits as `toi_and_exit` enters. A path through `b` that goes no deeper
/// into it than twice that, as through a sliver from far away, is too close to call. Both
/// shapes are placed by a `T`.
///
/// `cast`'s contact is held too, as [`contact_error`] has it, to the casts' tolerance and `slack`,
/// and its point to `slack` over the cosine of the path's angle to the normal: the time is good to
/// `slack` across the face it meets, so `a` is where the time puts it only to that along the path.
/// From 1000 away or more, 2.1% of the points of boxes, segments and polyhedra were past that, up
/// to 5.9 outside `a`, until their tests took the contact again from nearby (#227), and 189 of 1.9
/// million contacts, all of them rounded shapes', were past it at 200 times the cases, until theirs
/// did. A formula's normal, where [`by_formula`] says that one takes it, doesn't: at a corner it is
/// held to `slack` over the radius too.
///
/// By the depth, the shapes are as far into each other as the time is late along the normal of
/// where they touch, and near an edge, along the normal of either face: a polyhedron's cast
/// against a point from 1e4 away took the face whose slab the point entered last, by rounding,
/// 0.017 late along the normal of the other, square on to it, where the shapes overlap by no
/// more than the slack.
///
/// The other checks draw shapes within a few sizes of each other, so none of their casts starts
/// far from what it hits: from 1000 away, a ball's cast against a polyhedron missed it (#162), and
/// from 1e4 and 1e5 away, a ball's came 0.21 late and a capsule's 0.27 early.
pub fn far(pair: &Pair<dyn Casts>, cfg: &Config, n: usize, slack: Slack) -> Outcome {
    let label = pair.label("far", cfg);
    let mut rng = Rng::from_label(&label);
    let mut out = Outcome::new(label, n);
    let narrow = |p: DVec3| Vec3::new(p.x as f32, p.y as f32, p.z as f32);
    let tolerance = cfg.tolerance();
    for _ in 0..n {
        let mut s = (pair.draw)(&mut rng, cfg);
        let vel = rng.direction() * rng.range(0.2, 1.0) * cfg.max_speed;
        let v = wide(vel);
        let (ga, gb) = (s.a(), s.b());
        // Where `a`'s origin is as its middle passes `b`'s, and the truth of `a` there, which
        // takes `a` anywhere else by an offset, worked out in `f64`.
        let through = gb.center() - (ga.center() - s.origin());
        s.move_a_to(narrow(through));
        let middle = s.origin();
        let truth = Truth::new(&s.a(), &gb);
        let size = slack.of_size * (ga.reach() + gb.reach());
        // How far a formula's normal at a corner turns for each `allowed` that the path is off by.
        let turn = if by_formula(s.primitives(), &ga, &gb) {
            1.0 / (ga.radius() + gb.radius())
        } else {
            0.0
        };
        let mut cases = 0;
        for far in FAR
            .into_iter()
            .filter(|&far| far > 2.0 * (ga.reach() + gb.reach()))
        {
            let allowed = slack.roundings * f64::from(f32::EPSILON) * far + size;
            // The scene is `a` where the cast starts from here on, which a failure describes.
            s.move_a_to(narrow(through - v.normalize() * far));
            let start = s.origin() - middle;
            // When `a`'s middle passes `b`'s, and how deep it is in `b` then.
            let passes = -start.dot(v) / v.length_squared();
            if truth.depth_or_bound(start + v * passes, 2.0 * allowed) <= 2.0 * allowed {
                continue;
            }
            cases += 1;
            let (got, hit) = (s.toi_and_exit(vel), s.cast(vel));
            let depth = |t: f32| truth.depth_or_bound(start + v * f64::from(t), allowed);
            let depths = got.map(|(entry, exit)| (depth(entry), depth(exit)));
            let ok = got.is_some_and(|(entry, exit)| {
                f64::from(entry) <= passes && passes <= f64::from(exit)
            }) && depths.is_some_and(|(e, x)| e.abs() <= allowed && x.abs() <= allowed)
                && hit.map(|hit| hit.time) == got.map(|(entry, _)| entry);
            // The time is good to `allowed` across the face it meets, so `a` is where the time
            // puts it to that over the cosine of the path's angle to the normal, along the path,
            // and so is the point.
            let error = hit.filter(|_| ok).and_then(|hit| {
                let cosine = wide(hit.normal).dot(v.normalize()).abs();
                let turn = allowed * turn;
                let exact = Within::tolerance(tolerance);
                let within = Within {
                    cut: exact.cut + allowed + turn * (ga.reach() + gb.reach()),
                    off: exact.off + allowed / cosine,
                    graze: exact.graze + turn,
                };
                contact_error(hit, vel, &truth, start, within)
            });
            if !ok || error.is_some() {
                out.fail(format!(
                    "{}, vel = {vel:?}, {far} away: got {got:?}, cast {hit:?}, the shapes {} \
                     into each other, of {allowed:.2e}, the middles passing at {passes}{}",
                    s.describe(),
                    depths.map_or("none".into(), |(e, x)| format!("({e:.2e}, {x:.2e})")),
                    error.map_or(String::new(), |e| format!(": {e}"))
                ));
                break;
            }
        }
        if cases == 0 {
            out.skipped += 1;
        } else {
            out.cases += 1;
        }
    }
    out
}

/// How near [`deep`] puts `a`'s middle to `b`'s, at most, as a fraction of how far the two shapes
/// reach together.
const DEEP: f64 = 0.02;

/// Deep in each other, `cast` takes the shortest way out: with `a`'s middle within [`DEEP`] of
/// `b`'s, it hits now, as `toi` does, and its contact is the one `a` has once it has moved out by
/// the depth, by the truth, within the casts' tolerance. `a` is at rest half the time. Both shapes
/// are placed by a `T`.
///
/// The other checks draw shapes within a few sizes of each other, so few of theirs are this deep.
/// The set of the moves that put a ball onto another shape is that shape, rounded, and with their
/// middles this near, it is nearly a ball about the origin where the other is small, or a
/// capsule whose core passes near it: every way out is then nearly as short, and the shortest
/// shows only in how far the set reaches. A game's own ball, 51,610 deep in its own capsule with
/// its center 96 from the capsule's core, went out along a way that reached 122 further, of the 20
/// that the `huge` tests allow, on 57% of 2000 nudges of one case, which the other checks pass
/// at 1000 times the cases (#213 to #219). So the ways out aren't counted by their turn, as
/// [`TURNED`]'s are: 17% of the `far` config's are past it.
pub fn deep(pair: &Pair<dyn Casts>, cfg: &Config, n: usize) -> Outcome {
    let label = pair.label("deep", cfg);
    let mut rng = Rng::from_label(&label);
    let mut out = Outcome::new(label, n);
    let tol = cfg.tolerance();
    let narrow = |p: DVec3| Vec3::new(p.x as f32, p.y as f32, p.z as f32);
    for _ in 0..n {
        let mut s = (pair.draw)(&mut rng, cfg);
        let (ga, gb) = (s.a(), s.b());
        let off =
            wide(rng.direction()) * (DEEP * (ga.reach() + gb.reach()) * f64::from(rng.unit()));
        s.move_a_to(narrow(gb.center() - (ga.center() - s.origin()) + off));
        let vel = if rng.chance(0.5) {
            Vec3::new(rng.zero(), rng.zero(), rng.zero())
        } else {
            rng.direction() * rng.range(0.2, 1.0) * cfg.max_speed
        };
        let truth = Truth::new(&s.a(), &gb);
        let depth = truth.depth(DVec3::ZERO);
        if depth < tol {
            out.skipped += 1;
            continue;
        }
        out.cases += 1;
        let (hit, toi) = (s.cast(vel), s.toi(vel));
        let error = match hit {
            Some(hit) if hit.time == 0.0 => {
                contact_error(hit, vel, &truth, DVec3::ZERO, Within::tolerance(tol))
            }
            _ => Some("no hit now".into()),
        };
        if toi != Some(0.0) || error.is_some() {
            out.fail(format!(
                "{}, vel = {vel:?}: cast {hit:?}, toi {toi:?}, depth {depth:.6}{}",
                s.describe(),
                error.map_or(String::new(), |e| format!(": {e}"))
            ));
        }
    }
    out
}

/// `bounding_box` reaches as far as the shape does along each way of each axis: no less, so that
/// it holds the shape, and no more, within a few roundings of where the shape is and of its size,
/// far tighter than the queries' tolerance.
pub fn bounding_box<A: Sample, T: Place>(cfg: &Config, n: usize) -> Outcome {
    let label = format!("bounding_box {} @{} ({})", A::NAME, T::NAME, cfg.name);
    let mut rng = Rng::from_label(&label);
    let mut out = Outcome::new(label, n);
    let far = cfg.offset.length() + 3.0 * cfg.spread + 10.0 * cfg.max_size;
    let tol = 16.0 * f64::from(f32::EPSILON) * f64::from(far);
    for _ in 0..n {
        let (shape, place) = (A::sample(&mut rng, cfg), T::sample(&mut rng, cfg));
        let (min, max) = match shape.geometry(&place) {
            Geometry::Sphere { center, radius } => (center - radius, center + radius),
            Geometry::Box { center, axes, half } => {
                let reach = (0..3).fold(DVec3::ZERO, |sum, i| sum + axes[i].abs() * half[i]);
                (center - reach, center + reach)
            }
            Geometry::Capsule { a, b, radius } => (a.min(b) - radius, a.max(b) + radius),
            Geometry::Stretched { a, b, round } => {
                let reach = DVec3::from(DVec3::AXES.map(|axis| round.reach_along(axis)));
                (a.min(b) - reach, a.max(b) + reach)
            }
            Geometry::Polyhedron(poly) => poly.bounds(),
        };
        let (lo, hi) = shape.at(&place).bounding_box();
        out.cases += 1;
        let off = (wide(lo) - min)
            .abs()
            .max((wide(hi) - max).abs())
            .max_element();
        if off > tol {
            out.fail(format!(
                "{shape:?} at {place:?}: ({lo:?}, {hi:?}), not ({min:?}, {max:?}), off by {off:e}"
            ));
        }
    }
    out
}
