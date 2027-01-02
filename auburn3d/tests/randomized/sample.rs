//! Seeded inputs: a small PRNG plus generators for shapes, transformations and velocities.
//!
//! The generators use only `+`, `-`, `*`, `/` and `sqrt`, which IEEE 754 rounds the same way
//! everywhere, so every platform sees the same cases.

use crate::check::cases;
use crate::truth::{Ellipsoid, Geometry, Polyhedron};
use auburn3d::prelude::*;
use auburn3d::shape::Primitive;
use glam::{DQuat, DVec3};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Debug;

/// What a scene's lengths and turns are multiples of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grid {
    /// Nothing: they are any.
    Off,
    /// A half and a quarter turn, along the world's axes, as a level's are that is built on a grid: so a
    /// face lies along a face, an edge meets an edge, and a path goes straight on, to the bit or within a
    /// rounding of it, as no two that are drawn anywhere do.
    On,
    /// The same, with each scene turned as a whole, by a turn of its own, which every rounding differs
    /// under. For the shapes that what places them can turn.
    Turned,
}

/// xorshift64*.
pub struct Rng {
    state: u64,
    /// Whether the scene is on a grid, and what turns it there.
    on_grid: bool,
    turn: Option<Quat>,
}

impl Rng {
    /// Seeds from a label, so each check draws the same cases however the tests are grouped.
    pub fn from_label(label: &str) -> Self {
        let fnv1a = label.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        Self {
            state: fnv1a | 1,
            on_grid: false,
            turn: None,
        }
    }

    /// Starts a scene on `grid`, turned by a turn of its own if that is [`Grid::Turned`].
    pub fn lay_out(&mut self, grid: Grid) {
        self.on_grid = false;
        self.turn = (grid == Grid::Turned).then(|| self.rotation());
        self.on_grid = grid != Grid::Off;
    }

    fn next(&mut self) -> u64 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// A length of the scene, or where along an axis something is: uniform in `[lo, hi)`, and on a grid,
    /// the nearest multiple of a half.
    pub fn length(&mut self, lo: f32, hi: f32) -> f32 {
        let x = self.range(lo, hi);
        if self.on_grid {
            (2.0 * x).round() / 2.0
        } else {
            x
        }
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    /// Three [`length`](Self::length)s.
    pub fn vec3(&mut self, lo: f32, hi: f32) -> Vec3 {
        Vec3::new(
            self.length(lo, hi),
            self.length(lo, hi),
            self.length(lo, hi),
        )
    }

    /// A quarter turn about an axis, or a half one, or none.
    fn quarter_turn(&mut self) -> Quat {
        // (sin, cos) of half of 0°, 90°, 180° and 270°.
        let h = 0.5f32.sqrt();
        let (s, c) = [(0.0, 1.0), (h, h), (1.0, 0.0), (h, -h)][self.below(4)];
        let mut axis = [0.0; 3];
        axis[self.below(3)] = s;
        Quat::from_xyzw(axis[0], axis[1], axis[2], c)
    }

    /// A uniformly distributed rotation, by rejection sampling in the unit 4-ball, or on a grid, a
    /// [`quarter_turn`](Self::quarter_turn).
    pub fn rotation(&mut self) -> Quat {
        if self.on_grid {
            return self.quarter_turn();
        }
        loop {
            let q = Quat::from_xyzw(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            let len2 = q.length_squared();
            if (0.01..=1.0).contains(&len2) {
                return q * (1.0 / len2.sqrt());
            }
        }
    }

    /// A way in a shape's own frame: a uniformly distributed unit vector, by rejection sampling in the unit
    /// ball, or on a grid, of any length, one of the 26 to a neighbor.
    pub fn direction(&mut self) -> Vec3 {
        if self.on_grid {
            let i = self.below(26);
            let i = if i < 13 { i } else { i + 1 };
            return Vec3::from([i % 3, i / 3 % 3, i / 9].map(|k| k as f32 - 1.0));
        }
        loop {
            let v = self.vec3(-1.0, 1.0);
            let len2 = v.length_squared();
            if (0.01..=1.0).contains(&len2) {
                return v * (1.0 / len2.sqrt());
            }
        }
    }

    /// `v`, of the scene before it is turned as a whole, in the world.
    fn turned(&self, v: Vec3) -> Vec3 {
        self.turn.map_or(v, |turn| turn * v)
    }

    /// A [`direction`](Self::direction) in the world.
    pub fn heading(&mut self) -> Vec3 {
        let way = self.direction();
        self.turned(way)
    }

    /// A unit vector in the world.
    pub fn normal(&mut self) -> Vec3 {
        let way = self.heading();
        if self.on_grid { way.normalize() } else { way }
    }

    /// How far to go of `reach`: any part of it, or on a grid, up to the largest size there.
    pub fn part_of(&mut self, reach: f64) -> f64 {
        if self.on_grid {
            f64::from(self.length(0.0, Config::GRID.max_size))
        } else {
            reach * f64::from(self.unit())
        }
    }

    /// A velocity any way, at a speed that [`Config::BASE`] draws.
    pub fn velocity(&mut self) -> Vec3 {
        self.heading() * (self.range(0.2, 1.0) * Config::BASE.max_speed)
    }

    /// `0.0` or `-0.0`, which take different paths in some casts.
    pub fn zero(&mut self) -> f32 {
        if self.chance(0.5) { 0.0 } else { -0.0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Scale {
    One,
    Positive,
    /// Positive or negative.
    Mirrored,
    /// Positive or negative, and of its own along each axis, where the transformation has one for each.
    Uneven,
}

/// The kind of scene a check samples.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub name: &'static str,
    /// Positions are uniform in `[-spread, spread]³`, shifted by `offset`.
    pub spread: f32,
    pub offset: Vec3,
    /// Radii and half extents are uniform in `[min_size, max_size]`.
    pub min_size: f32,
    pub max_size: f32,
    pub max_speed: f32,
    /// How many times as fast as that the casts go.
    pub faster: f32,
    /// Whether `Transform3d` and bevy `Transform` rotate.
    pub rotate: bool,
    /// How `Transform3d`, `ScaleTranslate3d` and bevy `Transform` scale.
    pub scale: Scale,
    /// What part of the cases a check draws, as one in so many: see [`Self::fewer`] and [`Self::SLOW`].
    pub one_in: usize,
    pub grid: Grid,
}

impl Config {
    /// Rotation and positive scale, at sizes around 1.
    pub const BASE: Self = Self {
        name: "base",
        spread: 3.0,
        offset: Vec3::ZERO,
        min_size: 0.1,
        max_size: 2.0,
        max_speed: 10.0,
        faster: 1.0,
        rotate: true,
        scale: Scale::Positive,
        one_in: 1,
        grid: Grid::Off,
    };
    /// On a grid.
    pub const GRID: Self = Self {
        name: "grid",
        min_size: 0.5,
        scale: Scale::Mirrored,
        grid: Grid::On,
        ..Self::BASE
    };
    /// On a grid, of shapes that can have no size along an axis, or along none: panes, rods and points.
    pub const GRID_FLAT: Self = Self {
        name: "flat grid",
        min_size: 0.0,
        ..Self::GRID
    };
    /// The same, on a turned one.
    pub const GRID_TURNED: Self = Self {
        name: "turned grid",
        grid: Grid::Turned,
        ..Self::GRID_FLAT
    };
    /// Rotation, no scale.
    pub const RIGID: Self = Self {
        name: "rigid",
        scale: Scale::One,
        ..Self::BASE
    };
    /// Neither rotation nor scale.
    pub const AXIS_ALIGNED: Self = Self {
        name: "axis-aligned",
        rotate: false,
        scale: Scale::One,
        ..Self::BASE
    };
    /// Rotation and scale of either sign.
    pub const MIRRORED: Self = Self {
        name: "mirrored",
        scale: Scale::Mirrored,
        ..Self::BASE
    };
    /// Rotation, and a scale of either sign for each axis.
    #[cfg_attr(
        not(feature = "bevy"),
        expect(dead_code, reason = "only bevy's has a scale for each axis")
    )]
    pub const UNEVEN: Self = Self {
        name: "uneven",
        scale: Scale::Uneven,
        ..Self::BASE
    };
    /// Everything 10⁴ times smaller.
    pub const TINY: Self = Self::BASE.scaled("tiny", 1e-4);
    /// Everything 10⁴ times larger.
    pub const HUGE: Self = Self::BASE.scaled("huge", 1e4);
    /// So slow, and so fast, that the square of the speed isn't a normal number: what takes that square
    /// goes in other units then. A few cases say whether it does.
    pub const SLOW: Self = Self {
        name: "slow",
        faster: 1e-30,
        one_in: 10,
        ..Self::BASE
    };
    pub const FAST: Self = Self {
        name: "fast",
        faster: 1e30,
        ..Self::SLOW
    };
    /// Sizes around 1, about 10⁴ away from the origin.
    pub const FAR: Self = Self {
        name: "far",
        offset: Vec3::new(1e4, -1e4, 1e4),
        ..Self::BASE
    };

    /// What a move goes up to, or a body lies on, as a level's walls and floor are: 10 times the base's
    /// size, and 100.
    pub const TIMES_10: Self = Self::BASE.scaled("10 times", 10.0);
    pub const TIMES_100: Self = Self::BASE.scaled("100 times", 100.0);

    /// Whether it is [`Self::TIMES_10`] or [`Self::TIMES_100`], whose shapes one of [`Self::BASE`] moves
    /// up to or lies on.
    pub fn is_larger(&self) -> bool {
        [Self::TIMES_10.name, Self::TIMES_100.name].contains(&self.name)
    }

    const fn scaled(self, name: &'static str, k: f32) -> Self {
        Self {
            name,
            spread: self.spread * k,
            min_size: self.min_size * k,
            max_size: self.max_size * k,
            max_speed: self.max_speed * k,
            ..self
        }
    }

    /// The same with one in ten of the cases, for two cylinders: the search for how deep they are, or how
    /// far apart, takes 20 to 100 times as long as another pair's.
    pub const fn fewer(self) -> Self {
        Self { one_in: 10, ..self }
    }

    /// How many cases a check draws of it: `base`, by [`cases`], or a quarter of them where the scales
    /// are uneven, as the search for how deep two stretched shapes are takes most of the suite's time.
    pub fn cases(&self, base: usize) -> usize {
        let base = cases(base) / self.one_in;
        match self.scale {
            Scale::Uneven => base / 4,
            _ => base,
        }
    }

    /// Cases whose true depth is within this distance of zero are too close to call: the
    /// library may answer either way. It also bounds the error allowed in vectors and times.
    pub fn tolerance(&self) -> f64 {
        let far = f64::from(self.offset.length() + 3.0 * self.spread);
        1e-3 * f64::from(self.max_size) + far * 16.0 * f64::from(f32::EPSILON)
    }

    /// The least size of what is round: [`min_size`](Self::min_size), but where a shape can be flat, the
    /// grid's. A ball or a capsule of no radius that flies straight into an edge or a corner has no answer
    /// that its formula's rounding doesn't decide, and for a shape of no size there are a point and a segment.
    fn least_round(&self) -> f32 {
        if self.min_size > 0.0 {
            self.min_size
        } else {
            Self::GRID.min_size
        }
    }

    /// The radius of what is round.
    fn radius(&self, rng: &mut Rng) -> f32 {
        rng.length(self.least_round(), self.max_size)
    }

    fn position(&self, rng: &mut Rng) -> Vec3 {
        let at = rng.vec3(-self.spread, self.spread);
        rng.turned(at) + self.offset
    }

    fn scale(&self, rng: &mut Rng) -> f32 {
        let magnitude = match self.scale {
            Scale::One => return 1.0,
            _ if rng.chance(0.3) => 1.0,
            _ => rng.length(0.3, 3.0),
        };
        match self.scale {
            Scale::Mirrored | Scale::Uneven if rng.chance(0.5) => -magnitude,
            _ => magnitude,
        }
    }

    /// The scale along each axis: the same for all three, unless the config's is uneven.
    #[cfg(feature = "bevy")]
    fn scales(&self, rng: &mut Rng) -> Vec3 {
        match self.scale {
            Scale::Uneven => Vec3::new(self.scale(rng), self.scale(rng), self.scale(rng)),
            _ => Vec3::splat(self.scale(rng)),
        }
    }

    /// A random rotation, or a quarter turn about an axis a fifth of the time.
    fn rotation(&self, rng: &mut Rng) -> Quat {
        if !self.rotate {
            return Quat::IDENTITY;
        }
        let turn = if rng.chance(0.2) {
            rng.quarter_turn()
        } else {
            rng.rotation()
        };
        rng.turn.map_or(turn, |whole| (whole * turn).normalize())
    }
}

/// `f32` to `f64`, exactly.
pub fn wide(v: Vec3) -> DVec3 {
    DVec3::new(f64::from(v.x), f64::from(v.y), f64::from(v.z))
}

/// A transformation the checks can sample and evaluate independently of the library. It borrows
/// nothing, so that a scene can go to a check with its types forgotten.
pub trait Place: Transformation3d + Clone + Debug + 'static {
    const NAME: &'static str;
    fn sample(rng: &mut Rng, cfg: &Config) -> Self;
    /// Where the local origin ends up, computed in f64 from the fields.
    fn origin(&self) -> DVec3;
    /// Where the local axes point, as unit vectors.
    fn axes(&self) -> [DVec3; 3] {
        [DVec3::X, DVec3::Y, DVec3::Z]
    }
    /// The factors by which the transformation scales lengths along the local axes.
    fn length_scales(&self) -> DVec3 {
        DVec3::ONE
    }
    /// Where the local point `p` ends up, computed in f64 from the fields, mirrored by a
    /// negative scale.
    fn world(&self, p: Vec3) -> DVec3;
    /// The same, but that it puts the local origin at `translation`.
    fn translated_to(&self, translation: Vec3) -> Self;
    /// The same, turned by `by` after, if it can turn a shape.
    fn turned(&self, _by: Quat) -> Self {
        self.clone()
    }
}

impl Place for Vec3 {
    const NAME: &'static str = "Vec3";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        cfg.position(rng)
    }
    fn origin(&self) -> DVec3 {
        wide(*self)
    }
    fn world(&self, p: Vec3) -> DVec3 {
        self.origin() + wide(p)
    }
    fn translated_to(&self, translation: Vec3) -> Self {
        translation
    }
}

impl Place for ScaleTranslate3d {
    const NAME: &'static str = "ScaleTranslate3d";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let translation = cfg.position(rng);
        ScaleTranslate3d::new(translation, cfg.scale(rng))
    }
    fn origin(&self) -> DVec3 {
        wide(self.translation)
    }
    fn length_scales(&self) -> DVec3 {
        DVec3::splat(f64::from(self.scale.abs()))
    }
    fn world(&self, p: Vec3) -> DVec3 {
        self.origin() + wide(p) * f64::from(self.scale)
    }
    fn translated_to(&self, translation: Vec3) -> Self {
        self.with_translation(translation)
    }
}

/// The columns of a rotation, in f64. Balls and boxes are symmetric, so a mirroring scale needs
/// no extra care for them; a segment's and a capsule's ends go through [`Place::world`].
fn columns(q: Quat) -> [DVec3; 3] {
    let q = DQuat::from_xyzw(
        f64::from(q.x),
        f64::from(q.y),
        f64::from(q.z),
        f64::from(q.w),
    )
    .normalize();
    [q * DVec3::X, q * DVec3::Y, q * DVec3::Z]
}

impl Place for Transform3d {
    const NAME: &'static str = "Transform3d";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let translation = cfg.position(rng);
        let rotation = cfg.rotation(rng);
        let scale = cfg.scale(rng);
        Transform3d {
            translation,
            rotation,
            scale,
        }
    }
    fn origin(&self) -> DVec3 {
        wide(self.translation)
    }
    fn axes(&self) -> [DVec3; 3] {
        columns(self.rotation)
    }
    fn length_scales(&self) -> DVec3 {
        DVec3::splat(f64::from(self.scale.abs()))
    }
    fn world(&self, p: Vec3) -> DVec3 {
        let [x, y, z] = self.axes();
        let p = wide(p) * f64::from(self.scale);
        self.origin() + x * p.x + y * p.y + z * p.z
    }
    fn translated_to(&self, translation: Vec3) -> Self {
        self.with_translation(translation)
    }
    fn turned(&self, by: Quat) -> Self {
        self.with_rotation((by * self.rotation).normalize())
    }
}

#[cfg(feature = "bevy")]
impl Place for bevy::prelude::Transform {
    const NAME: &'static str = "bevy Transform";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let translation = cfg.position(rng);
        let rotation = cfg.rotation(rng);
        let scale = cfg.scales(rng);
        bevy::prelude::Transform {
            translation,
            rotation,
            scale,
        }
    }
    fn origin(&self) -> DVec3 {
        wide(self.translation)
    }
    fn axes(&self) -> [DVec3; 3] {
        columns(self.rotation)
    }
    fn length_scales(&self) -> DVec3 {
        wide(self.scale.abs())
    }
    fn world(&self, p: Vec3) -> DVec3 {
        let [x, y, z] = self.axes();
        let p = wide(p) * wide(self.scale);
        self.origin() + x * p.x + y * p.y + z * p.z
    }
    fn translated_to(&self, translation: Vec3) -> Self {
        self.with_translation(translation)
    }
    fn turned(&self, by: Quat) -> Self {
        self.with_rotation((by * self.rotation).normalize())
    }
}

/// A shape the checks can sample and describe exactly. It borrows nothing, as a [`Place`].
pub trait Sample: Shape + Debug + Sized + 'static {
    const NAME: &'static str;
    fn sample(rng: &mut Rng, cfg: &Config) -> Self;
    fn geometry(&self, place: &impl Place) -> Geometry;
}

impl Sample for Point {
    const NAME: &'static str = "Point";
    fn sample(_: &mut Rng, _: &Config) -> Self {
        Point
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        Geometry::Sphere {
            center: place.origin(),
            radius: 0.0,
        }
    }
}

impl Sample for Ball {
    const NAME: &'static str = "Ball";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Ball::new(cfg.radius(rng))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        let (center, scales) = (place.origin(), place.length_scales());
        match stretched(self.radius, place) {
            Some(round) => Geometry::Stretched {
                a: center,
                b: center,
                round,
            },
            None => Geometry::Sphere {
                center,
                radius: f64::from(self.radius) * scales.x,
            },
        }
    }
}

/// What a ball of `radius` becomes about its center where `place` scales it unevenly: `None` where it
/// stays a ball.
fn stretched(radius: f32, place: &impl Place) -> Option<Ellipsoid> {
    let half = place.length_scales() * f64::from(radius);
    let [x, y, z] = place.axes();
    (half != DVec3::splat(half.x)).then(|| Ellipsoid::new([x * half.x, y * half.y, z * half.z]))
}

impl Sample for Box3d {
    const NAME: &'static str = "Box3d";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Box3d::new(rng.vec3(cfg.min_size, cfg.max_size))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        let h = wide(self.half_size) * place.length_scales();
        Geometry::Box {
            center: place.origin(),
            axes: place.axes(),
            half: [h.x, h.y, h.z],
        }
    }
}

impl Sample for Segment {
    const NAME: &'static str = "Segment";
    /// A segment whose middle is near its origin, of half length from `min_size` to `max_size`,
    /// along an axis a quarter of the time, as a level's beams are.
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let dir = if rng.chance(0.25) {
            let axes = [Vec3::X, Vec3::Y, Vec3::Z];
            let axis = axes[rng.below(3)];
            if rng.chance(0.5) { axis } else { -axis }
        } else {
            rng.direction()
        };
        let half = dir * rng.length(cfg.min_size, cfg.max_size);
        let middle = rng.vec3(-0.3 * cfg.max_size, 0.3 * cfg.max_size);
        Segment::new(middle - half, middle + half)
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        Geometry::Capsule {
            a: place.world(self.a),
            b: place.world(self.b),
            radius: 0.0,
        }
    }
}

impl Sample for Capsule {
    const NAME: &'static str = "Capsule";
    /// A segment as [`Segment`] samples it, along an axis a quarter of the time, as an upright
    /// character's is, rounded by a radius from `min_size` to `max_size`.
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let Segment { a, b } = Segment::sample(rng, cfg);
        Capsule::new(a, b, cfg.radius(rng))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        let (a, b) = (place.world(self.a), place.world(self.b));
        match stretched(self.radius, place) {
            Some(round) => Geometry::Stretched { a, b, round },
            None => Geometry::Capsule {
                a,
                b,
                radius: f64::from(self.radius) * place.length_scales().x,
            },
        }
    }
}

impl Sample for Cylinder3d {
    const NAME: &'static str = "Cylinder3d";
    /// From one end of a segment as [`Segment`] samples it to the other, along an axis a quarter of the
    /// time, as a wheel's axle is, of a radius from `min_size` to `max_size`. Its ends are apart, and it is
    /// no line, where the others can be flat too.
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let cfg = &Config {
            min_size: cfg.least_round(),
            ..*cfg
        };
        let Segment { a, b } = Segment::sample(rng, cfg);
        Cylinder3d::new(a, b, rng.length(cfg.min_size, cfg.max_size))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        let scales = place.length_scales();
        assert_eq!(
            scales,
            DVec3::splat(scales.x),
            "a cylinder that is stretched has no truth"
        );
        Geometry::Cylinder {
            a: place.world(self.a),
            b: place.world(self.b),
            radius: f64::from(self.radius) * scales.x,
        }
    }
}

/// A ball of a game's own, by its support function alone, as a game's curved shapes are: its
/// pairs go through the support functions, with no radius of their own to round by, and the set of
/// the moves that put it onto a segment or a point is a capsule's, curved, with no radius either.
#[derive(Debug)]
pub struct Round(f32);

impl Shape for Round {
    fn support(&self, dir: Vec3) -> Vec3 {
        dir.normalize_or_zero() * self.0
    }
}

impl Sample for Round {
    const NAME: &'static str = "Round";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Self(Ball::sample(rng, cfg).radius)
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        Ball::new(self.0).geometry(place)
    }
}

/// A capsule of a game's own, by its support function alone, as [`Round`] is a ball.
#[derive(Debug)]
pub struct Pill(Capsule);

impl Shape for Pill {
    fn support(&self, dir: Vec3) -> Vec3 {
        let c = self.0;
        let end = if dir.dot(c.b - c.a) >= 0.0 { c.b } else { c.a };
        end + dir.normalize_or_zero() * c.radius
    }
}

impl Sample for Pill {
    const NAME: &'static str = "Pill";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Self(Capsule::sample(rng, cfg))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        self.0.geometry(place)
    }
}

/// A polyhedron of a game's own, by its support function alone, as [`Round`] is a ball: where it only
/// touches a shape, no formula and no face of its own says the way out.
#[derive(Debug)]
pub struct Hull(Poly3d);

impl Shape for Hull {
    fn support(&self, dir: Vec3) -> Vec3 {
        self.0.support(dir)
    }
}

impl Sample for Hull {
    const NAME: &'static str = "Hull";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Self(Poly3d::sample(rng, cfg))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        self.0.geometry(place)
    }
}

/// A polyhedron with more edges than the separating axis test takes against another, or a box: the hull
/// of 24 points on an ellipsoid, one of 64 made for each kind of scene. In a type of its own, as a
/// game's enum holds one, which hands it out by `primitive`.
#[derive(Debug)]
pub struct Rock(Poly3d);

impl Shape for Rock {
    fn support(&self, dir: Vec3) -> Vec3 {
        self.0.support(dir)
    }
    fn primitive(&self) -> Primitive<'_> {
        self.0.primitive()
    }
}

thread_local! {
    static ROCKS_OF: RefCell<HashMap<&'static str, Vec<Poly3d>>> = RefCell::default();
}

impl Sample for Rock {
    const NAME: &'static str = "Rock";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let i = rng.below(64);
        ROCKS_OF.with_borrow_mut(|of| {
            let rocks = of.entry(cfg.name).or_insert_with(|| {
                let mut rng = Rng::from_label(&format!("rocks ({})", cfg.name));
                let mut rock = |_| {
                    let axes = 2.0 * rng.vec3(cfg.min_size, cfg.max_size);
                    let points: Vec<Vec3> = (0..24).map(|_| rng.direction() * axes).collect();
                    Poly3d::new(points)
                };
                (0..64).map(&mut rock).collect()
            });
            Self(rocks[i].clone())
        })
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        self.0.geometry(place)
    }
}

/// How many polyhedra each kind of scene draws from, times `AUBURN_RANDOMIZED_SCALE`.
const POLYHEDRA: usize = 256;

thread_local! {
    /// The polyhedra each kind of scene draws from, by its name.
    static POLYHEDRA_OF: RefCell<HashMap<&'static str, Vec<Poly3d>>> = RefCell::default();
    /// The truth's hull of each polyhedron, in its own frame, by its vertices' bits.
    static HULLS: RefCell<HashMap<Vec<[u32; 3]>, Polyhedron>> = RefCell::default();
}

impl Sample for Poly3d {
    const NAME: &'static str = "Poly3d";
    /// One of the [`POLYHEDRA`] made for the kind of scene, the same on every run: making one
    /// takes tens of microseconds in a debug build, which a check that draws many scenes for each
    /// it keeps, as `penetrates` keeps those that overlap, would spend most of its time on.
    ///
    /// Of each kind, three in four have 4 to 8 vertices on an ellipsoid whose half axes are twice
    /// from `min_size` to `max_size`, so that it is about as large as a box of those half sizes,
    /// each vertex a twentieth of the least of them from the plane of each face it isn't a corner
    /// of, so that each face is a triangle. The others have faces of more corners, by
    /// [`faceted`]. On a grid, the three in four have any faces that their points make, and on a flat
    /// grid, many are a polygon, a segment or a point.
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let count = cases(POLYHEDRA);
        let i = rng.below(count);
        POLYHEDRA_OF.with_borrow_mut(|of| {
            let polyhedra = of.entry(cfg.name).or_insert_with(|| {
                let mut rng = Rng::from_label(&format!("polyhedra ({})", cfg.name));
                rng.lay_out(cfg.grid);
                (0..count).map(|_| polyhedron(&mut rng, cfg)).collect()
            });
            polyhedra[i].clone()
        })
    }
    /// Its hull, found in its own frame the first time, and placed.
    fn geometry(&self, place: &impl Place) -> Geometry {
        let vertices = self.vertices();
        // In a line, it is a segment, or a point.
        if let [a] | [a, _] = *vertices {
            let b = vertices[vertices.len() - 1];
            return Segment { a, b }.geometry(place);
        }
        let points = vertices.iter().map(|&p| place.world(p)).collect();
        let key = vertices
            .iter()
            .map(|p| p.to_array().map(f32::to_bits))
            .collect();
        HULLS.with_borrow_mut(|hulls| {
            let hull = (hulls.entry(key))
                .or_insert_with(|| Polyhedron::new(vertices.iter().map(|&p| wide(p)).collect()));
            Geometry::Polyhedron(hull.placed(points))
        })
    }
}

/// A polyhedron for [`Poly3d::sample`].
fn polyhedron(rng: &mut Rng, cfg: &Config) -> Poly3d {
    if cfg.grid != Grid::Off {
        return hull_on_grid(rng, cfg);
    }
    if rng.chance(0.25) {
        return faceted(rng, cfg);
    }
    loop {
        let (points, least) = scattered(rng, cfg);
        let hull = Polyhedron::new(points.iter().map(|&p| wide(p)).collect());
        if hull.is_in_general_position(points.len(), 0.05 * f64::from(least)) {
            return Poly3d::new(points);
        }
    }
}

/// From 4 to 8 points on an ellipsoid whose half axes are twice from `min_size` to `max_size`, and the
/// least of those.
fn scattered(rng: &mut Rng, cfg: &Config) -> (Vec<Vec3>, f32) {
    let n = 4 + rng.below(5);
    let axes = 2.0 * rng.vec3(cfg.min_size, cfg.max_size);
    let tilt = rng.rotation();
    let center = rng.vec3(-0.3 * cfg.max_size, 0.3 * cfg.max_size);
    let points = (0..n)
        .map(|_| tilt * (rng.direction() * axes) + center)
        .collect();
    (points, axes.min_element())
}

/// A polyhedron for [`Poly3d::sample`] on a grid, where any four of its corners can be in a plane, and
/// all of them, where the scene's other shapes can be flat.
fn hull_on_grid(rng: &mut Rng, cfg: &Config) -> Poly3d {
    loop {
        let hull = if rng.chance(0.25) {
            faceted(rng, cfg)
        } else {
            Poly3d::new(scattered(rng, cfg).0)
        };
        if cfg.min_size == 0.0 || hull.volume() > 0.0 {
            return hull;
        }
    }
}

/// A polyhedron with faces of more than three corners, as a level's crates, pillars and ramps
/// have: a prism along z, whose ends are 3 to 6 points on an ellipse, or a ramp, which rises
/// along x, of half sizes 1.5 times from `min_size` to `max_size`, so that it is about as large as
/// the others, about a center drawn as for them.
/// Some have a point inside, and one in a face, which aren't vertices.
///
/// Two in three have their faces in planes exactly, in their own frame, as each side is two edges
/// along z, or its corners have a coordinate the same, so that the hull merges their triangles into
/// one face, and their parallel edges give one direction. The others are turned, their corners
/// rounded far from their middle, as a wall's are that a game counts from there once it has it in
/// its place: a side is then two faces, and opposite ones parallel, but for a rounding.
fn faceted(rng: &mut Rng, cfg: &Config) -> Poly3d {
    let half = 1.5 * rng.vec3(cfg.min_size, cfg.max_size);
    let center = rng.vec3(-0.3 * cfg.max_size, 0.3 * cfg.max_size);
    let ends: Vec<(f32, f32)> = if rng.chance(0.5) {
        (0..3 + rng.below(4))
            .map(|_| {
                let (x, y) = (rng.length(-1.0, 1.0), rng.length(-1.0, 1.0));
                let length = match cfg.grid {
                    Grid::Off => (x * x + y * y).sqrt().max(1e-3),
                    _ => 1.0,
                };
                (x / length, y / length)
            })
            .collect()
    } else {
        vec![(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)]
    };
    let mut points: Vec<Vec3> = (ends.iter())
        .flat_map(|&(x, y)| [-1.0, 1.0].map(|z| Vec3::new(x, y, z) * half + center))
        .collect();
    if rng.chance(0.5) {
        let [p, q] = [points[0], points[2]];
        points.push(Vec3::new(0.5 * (p.x + q.x), 0.5 * (p.y + q.y), p.z));
        points.push(center);
    }
    if rng.chance(1.0 / 3.0) {
        let (tilt, at) = (rng.rotation(), 40.0 * cfg.max_size * rng.direction());
        for p in &mut points {
            *p = (at + tilt * *p) - at;
        }
    }
    Poly3d::new(points)
}

/// A nonzero velocity for a shape at `from`, often roughly toward a shape at `to`, sometimes
/// along an axis.
pub fn velocity(rng: &mut Rng, cfg: &Config, from: Vec3, to: Vec3) -> Vec3 {
    let d = rng
        .turn
        .map_or(to - from, |turn| turn.inverse() * (to - from));
    let speed = rng.range(0.2, 1.0) * cfg.max_speed;
    let mut toward = |x: f32| {
        if rng.chance(0.85) {
            x.signum()
        } else {
            -x.signum()
        }
    };
    let t = Vec3::new(toward(d.x), toward(d.y), toward(d.z));
    let v = match rng.below(8) {
        0..=2 => d * rng.length(0.2, 3.0) + rng.vec3(-0.5, 0.5) * cfg.max_size,
        3 => rng.vec3(-cfg.max_speed, cfg.max_speed),
        4 => Vec3::new(t.x * speed, rng.zero(), rng.zero()),
        5 => Vec3::new(rng.zero(), t.y * speed, rng.zero()),
        6 => Vec3::new(rng.zero(), rng.zero(), t.z * speed),
        _ => t * speed,
    };
    let v = if v.length() < 1e-3 * cfg.max_speed {
        Vec3::new(speed, rng.zero(), rng.zero())
    } else {
        v
    };
    rng.turned(v) * cfg.faster
}
