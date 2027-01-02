//! Seeded inputs: a small PRNG plus generators for shapes, transformations and velocities.
//!
//! The generators use only `+`, `-`, `*`, `/` and `sqrt`, which IEEE 754 rounds the same way
//! everywhere, so every platform sees the same cases.

use crate::check::cases;
use crate::truth::{Ellipse, Geometry, convex_hull};
use auburn2d::prelude::*;
use glam::DVec2;
use std::cmp::Ordering;
use std::fmt::Debug;

/// What a scene's lengths and turns are multiples of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grid {
    /// Nothing: they are any.
    Off,
    /// A half and a quarter turn, along the world's axes, as a level's are that is built on a grid: so a
    /// side lies along a side, a corner meets a corner, and a path goes straight on, to the bit or within a
    /// rounding of it, as no two that are drawn anywhere do.
    On,
    /// The same, with each scene turned as a whole, by a turn of its own, which every rounding differs
    /// under. For the shapes that what places them can turn.
    Turned,
}

/// xorshift64*.
pub struct Rng {
    state: u64,
    /// Whether the scene is on a grid, and what turns it there: `(cos, sin)` of an angle.
    on_grid: bool,
    turn: Option<Vec2>,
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
        self.turn = (grid == Grid::Turned).then(|| self.direction());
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

    /// Two [`length`](Self::length)s.
    pub fn vec2(&mut self, lo: f32, hi: f32) -> Vec2 {
        Vec2::new(self.length(lo, hi), self.length(lo, hi))
    }

    /// A way along an axis.
    fn along_an_axis(&mut self) -> Vec2 {
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y][self.below(4)]
    }

    /// A way in a shape's own frame: a uniformly distributed unit vector, by rejection sampling, or on a
    /// grid, of any length, one of the 8 to a neighbor.
    pub fn direction(&mut self) -> Vec2 {
        if self.on_grid {
            let i = self.below(8);
            let i = if i < 4 { i } else { i + 1 };
            return Vec2::from([i % 3, i / 3].map(|k| k as f32 - 1.0));
        }
        loop {
            let v = self.vec2(-1.0, 1.0);
            let len2 = v.length_squared();
            if (0.01..=1.0).contains(&len2) {
                return v / len2.sqrt();
            }
        }
    }

    /// `v`, of the scene before it is turned as a whole, in the world.
    fn turned(&self, v: Vec2) -> Vec2 {
        self.turn.map_or(v, |turn| turn.rotate(v))
    }

    /// A [`direction`](Self::direction) in the world.
    pub fn heading(&mut self) -> Vec2 {
        let way = self.direction();
        self.turned(way)
    }

    /// A unit vector in the world.
    pub fn normal(&mut self) -> Vec2 {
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
    pub fn velocity(&mut self) -> Vec2 {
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
    /// Positions are uniform in `[-spread, spread]²`, shifted by `offset`.
    pub spread: f32,
    pub offset: Vec2,
    /// Radii and half extents are uniform in `[min_size, max_size]`.
    pub min_size: f32,
    pub max_size: f32,
    pub max_speed: f32,
    /// How many times as fast as that the casts go.
    pub faster: f32,
    /// Whether `Transform2d` and bevy `Transform` rotate.
    pub rotate: bool,
    /// How `Transform2d`, `ScaleTranslate2d` and bevy `Transform` scale.
    pub scale: Scale,
    /// What part of the cases a check draws, as one in so many.
    pub one_in: usize,
    pub grid: Grid,
}

impl Config {
    /// Rotation and positive scale, at sizes around 1.
    pub const BASE: Self = Self {
        name: "base",
        spread: 3.0,
        offset: Vec2::ZERO,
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
    /// On a grid, of shapes that can have no size along an axis, or along none: walls with no width, and
    /// points.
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
        offset: Vec2::new(1e4, -1e4),
        ..Self::BASE
    };

    /// What a move goes up to, as a level's walls and floor are: 10 times the base's size, and 100.
    pub const TIMES_10: Self = Self::BASE.scaled("10 times", 10.0);
    pub const TIMES_100: Self = Self::BASE.scaled("100 times", 100.0);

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
    /// grid's. A ball or a capsule of no radius that flies straight into a corner has no answer that its
    /// formula's rounding doesn't decide, and for a shape of no size there are a point and a segment.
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

    fn position(&self, rng: &mut Rng) -> Vec2 {
        let at = rng.vec2(-self.spread, self.spread);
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

    /// `(cos, sin)` of a random angle, or of a multiple of 90° a quarter of the time.
    fn rotation(&self, rng: &mut Rng) -> Vec2 {
        if !self.rotate {
            return Vec2::X;
        }
        let turn = if rng.on_grid || rng.chance(0.25) {
            rng.along_an_axis()
        } else {
            rng.direction()
        };
        rng.turned(turn)
    }
}

/// `f32` to `f64`, exactly.
pub fn wide(v: Vec2) -> DVec2 {
    DVec2::new(f64::from(v.x), f64::from(v.y))
}

/// A transformation the checks can sample and evaluate independently of the library. It borrows
/// nothing, so that a scene can go to a check with its types forgotten.
pub trait Place: Transformation2d + Clone + Debug + 'static {
    const NAME: &'static str;
    fn sample(rng: &mut Rng, cfg: &Config) -> Self;
    /// Where the local point `p` ends up, computed in f64 from the fields.
    fn world(&self, p: Vec2) -> DVec2;
    /// Where the local axes point, as unit vectors, but for a mirror, which a ball and a box don't show.
    fn axes(&self) -> [DVec2; 2] {
        [DVec2::X, DVec2::Y]
    }
    /// The factors by which the transformation scales lengths along the local axes.
    fn length_scales(&self) -> DVec2;
    /// The same, but that it puts the local origin at `translation`.
    fn translated_to(&self, translation: Vec2) -> Self;
}

impl Place for Vec2 {
    const NAME: &'static str = "Vec2";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        cfg.position(rng)
    }
    fn world(&self, p: Vec2) -> DVec2 {
        wide(p) + wide(*self)
    }
    fn length_scales(&self) -> DVec2 {
        DVec2::ONE
    }
    fn translated_to(&self, translation: Vec2) -> Self {
        translation
    }
}

impl Place for ScaleTranslate2d {
    const NAME: &'static str = "ScaleTranslate2d";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let translation = cfg.position(rng);
        ScaleTranslate2d::new(translation, cfg.scale(rng))
    }
    fn world(&self, p: Vec2) -> DVec2 {
        wide(p) * f64::from(self.scale) + wide(self.translation)
    }
    fn length_scales(&self) -> DVec2 {
        DVec2::splat(f64::from(self.scale.abs()))
    }
    fn translated_to(&self, translation: Vec2) -> Self {
        self.with_translation(translation)
    }
}

/// The rotation by the angle whose cosine and sine are `cos_sin`'s x and y.
fn rotation(cos_sin: Vec2) -> Rotation2d {
    Rotation2d::from_cos_sin(cos_sin.x, cos_sin.y)
}

fn rotate((c, s): (f64, f64), p: DVec2) -> DVec2 {
    DVec2::new(c * p.x - s * p.y, s * p.x + c * p.y)
}

impl Place for Transform2d {
    const NAME: &'static str = "Transform2d";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let translation = cfg.position(rng);
        let rotation = rotation(cfg.rotation(rng));
        let scale = cfg.scale(rng);
        Transform2d {
            translation,
            rotation,
            scale,
        }
    }
    fn world(&self, p: Vec2) -> DVec2 {
        let (c, s) = self.rotation.to_cos_sin();
        let p = wide(p) * f64::from(self.scale);
        rotate((f64::from(c), f64::from(s)), p) + wide(self.translation)
    }
    fn length_scales(&self) -> DVec2 {
        DVec2::splat(f64::from(self.scale.abs()))
    }
    fn translated_to(&self, translation: Vec2) -> Self {
        self.with_translation(translation)
    }
}

#[cfg(feature = "bevy")]
impl Place for bevy::prelude::Transform {
    const NAME: &'static str = "bevy Transform";
    /// Mirrored, it flips x and y independently, so it can mirror one axis, which
    /// `Transform2d` can't, and uneven, it scales them independently too. The z translation and z scale are random, and shouldn't matter.
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let pos = cfg.position(rng);
        // As a quaternion about z, by its half angle, with no trigonometry.
        let turn = Transform2d::from_rotation(rotation(cfg.rotation(rng)));
        let rotation = bevy::prelude::Transform::from(turn).rotation;
        let x = cfg.scale(rng);
        let y = match cfg.scale {
            Scale::Uneven => cfg.scale(rng),
            Scale::Mirrored if rng.chance(0.5) => -x,
            _ => x,
        };
        let z = rng.range(-5.0, 5.0);
        bevy::prelude::Transform {
            translation: pos.extend(z),
            rotation,
            scale: bevy::prelude::Vec3::new(x, y, rng.range(0.1, 5.0)),
        }
    }
    fn world(&self, p: Vec2) -> DVec2 {
        let (w, z) = (f64::from(self.rotation.w), f64::from(self.rotation.z));
        let p = wide(p) * wide(self.scale.truncate());
        let norm = w * w + z * z;
        let cos_sin = ((w * w - z * z) / norm, 2.0 * w * z / norm);
        rotate(cos_sin, p) + wide(self.translation.truncate())
    }
    fn axes(&self) -> [DVec2; 2] {
        let (w, z) = (f64::from(self.rotation.w), f64::from(self.rotation.z));
        let along = DVec2::new(w * w - z * z, 2.0 * w * z).normalize();
        [along, along.perp()]
    }
    fn length_scales(&self) -> DVec2 {
        wide(self.scale.truncate()).abs()
    }
    fn translated_to(&self, translation: Vec2) -> Self {
        self.with_translation(translation.extend(self.translation.z))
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
        Geometry::new(vec![place.world(Vec2::ZERO)], 0.0)
    }
}

impl Sample for Ball {
    const NAME: &'static str = "Ball";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Ball::new(cfg.radius(rng))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        rounded(vec![place.world(Vec2::ZERO)], self.radius, place)
    }
}

/// The hull of `points`, already where `place` puts them, inflated by what it makes of a ball of
/// `radius`: an ellipse, where it scales one axis by more than the other.
fn rounded(points: Vec<DVec2>, radius: f32, place: &impl Place) -> Geometry {
    let half = place.length_scales() * f64::from(radius);
    if half.x == half.y {
        return Geometry::new(points, half.x);
    }
    let [x, y] = place.axes();
    Geometry {
        points,
        radius: 0.0,
        ellipse: Some(Ellipse::new([x * half.x, y * half.y])),
    }
}

impl Sample for Box2d {
    const NAME: &'static str = "Box2d";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Box2d::new(rng.vec2(cfg.min_size, cfg.max_size))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        let h = self.half_size;
        let corners = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
        let world = |&(x, y): &(f32, f32)| place.world(Vec2::new(x * h.x, y * h.y));
        Geometry::new(corners.iter().map(world).collect(), 0.0)
    }
}

/// Orders directions by angle, counter-clockwise from +x, without `atan2`.
fn by_angle(a: &Vec2, b: &Vec2) -> Ordering {
    let upper = |v: &Vec2| v.y > 0.0 || (v.y == 0.0 && v.x > 0.0);
    upper(b)
        .cmp(&upper(a))
        .then_with(|| 0.0.partial_cmp(&a.perp_dot(*b)).unwrap_or(Ordering::Equal))
}

impl Sample for Poly2d {
    const NAME: &'static str = "Poly2d";
    /// A random convex polygon with 3 to 8 vertices, either way round, or on a grid, [`hull_on_grid`].
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        if cfg.grid != Grid::Off {
            return hull_on_grid(rng, cfg);
        }
        let directions = loop {
            let n = 3 + rng.below(6);
            let mut d: Vec<Vec2> = (0..n).map(|_| rng.direction()).collect();
            d.sort_by(by_angle);
            // Every turn between neighbors is between about 9° and 171°.
            if (0..n).all(|i| d[i].perp_dot(d[(i + 1) % n]) > 0.15) {
                break d;
            }
        };
        let axes = rng.vec2(cfg.min_size, cfg.max_size);
        let tilt = rng.direction();
        let center = rng.vec2(-0.3 * cfg.max_size, 0.3 * cfg.max_size);
        let mut points: Vec<Vec2> = directions
            .iter()
            .map(|&d| {
                let p = d * axes;
                Vec2::new(tilt.x * p.x - tilt.y * p.y, tilt.y * p.x + tilt.x * p.y) + center
            })
            .collect();
        if rng.chance(0.5) {
            points.reverse();
        }
        Poly2d::new(points)
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        Geometry::new(self.points.iter().map(|&p| place.world(p)).collect(), 0.0)
    }
}

/// The hull of 3 to 8 points of a grid, a polygon or, where the scene's other shapes can be flat, a segment
/// or a point, either way round.
fn hull_on_grid(rng: &mut Rng, cfg: &Config) -> Poly2d {
    loop {
        let half = rng.vec2(cfg.min_size, cfg.max_size);
        let center = rng.vec2(-0.3 * cfg.max_size, 0.3 * cfg.max_size);
        let points = (0..3 + rng.below(6)).map(|_| wide(rng.direction() * half + center));
        let hull = convex_hull(points.collect());
        if hull.len() < 3 && cfg.min_size > 0.0 {
            continue;
        }
        // Halves, exact in an f32.
        let mut points: Vec<Vec2> = (hull.iter())
            .map(|p| Vec2::new(p.x as f32, p.y as f32))
            .collect();
        if rng.chance(0.5) {
            points.reverse();
        }
        return Poly2d::new(points);
    }
}

impl Sample for Segment {
    const NAME: &'static str = "Segment";
    /// A segment whose middle is near its origin, of half length from `min_size` to `max_size`,
    /// along an axis a quarter of the time, as a level's walls are.
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        let dir = if rng.chance(0.25) {
            rng.along_an_axis()
        } else {
            rng.direction()
        };
        let half = dir * rng.length(cfg.min_size, cfg.max_size);
        let middle = rng.vec2(-0.3 * cfg.max_size, 0.3 * cfg.max_size);
        Segment::new(middle - half, middle + half)
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        Geometry::new(vec![place.world(self.a), place.world(self.b)], 0.0)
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
        let ends = vec![place.world(self.a), place.world(self.b)];
        rounded(ends, self.radius, place)
    }
}

/// A ball of a game's own, by its support function alone, as a game's curved shapes are: its
/// pairs go through the support functions, with no radius of their own to round by, and the set of
/// the moves that put it onto a segment or a point is a capsule's, curved, with no radius either.
#[derive(Debug)]
pub struct Round(f32);

impl Shape for Round {
    fn support(&self, dir: Vec2) -> Vec2 {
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
    fn support(&self, dir: Vec2) -> Vec2 {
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

/// A polygon of a game's own, by its support function alone, as [`Round`] is a ball: where it only
/// touches a shape, no formula and no face of its own says the way out.
#[derive(Debug)]
pub struct Hull(Poly2d);

impl Shape for Hull {
    fn support(&self, dir: Vec2) -> Vec2 {
        self.0.support(dir)
    }
}

impl Sample for Hull {
    const NAME: &'static str = "Hull";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        Self(Poly2d::sample(rng, cfg))
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        self.0.geometry(place)
    }
}

impl Sample for Shape2d {
    const NAME: &'static str = "Shape2d";
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        match rng.below(5) {
            0 => Shape2d::Point(Point),
            1 => Shape2d::Ball(Ball::sample(rng, cfg)),
            2 => Shape2d::Box2d(Box2d::sample(rng, cfg)),
            3 => Shape2d::Segment(Segment::sample(rng, cfg)),
            _ => Shape2d::Capsule(Capsule::sample(rng, cfg)),
        }
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        match self {
            Shape2d::Point(s) => s.geometry(place),
            Shape2d::Ball(s) => s.geometry(place),
            Shape2d::Box2d(s) => s.geometry(place),
            Shape2d::Segment(s) => s.geometry(place),
            Shape2d::Capsule(s) => s.geometry(place),
        }
    }
}

/// A game's own enum of the shapes, polygons too, as `Shape2d`'s second example: it hands out each
/// one's `primitive`, so that its queries take each shape it holds by that shape's own type.
#[derive(Debug)]
pub enum Hitbox {
    Shape(Shape2d),
    Poly(Poly2d),
}

impl Shape for Hitbox {
    fn support(&self, dir: Vec2) -> Vec2 {
        match self {
            Hitbox::Shape(shape) => shape.support(dir),
            Hitbox::Poly(poly) => poly.support(dir),
        }
    }

    fn primitive(&self) -> auburn2d::shape::Primitive<'_> {
        match self {
            Hitbox::Shape(shape) => shape.primitive(),
            Hitbox::Poly(poly) => poly.primitive(),
        }
    }
}

impl Sample for Hitbox {
    const NAME: &'static str = "Hitbox";
    /// A polygon half the time, as the `Shape2d` it holds has its own tests.
    fn sample(rng: &mut Rng, cfg: &Config) -> Self {
        if rng.chance(0.5) {
            Hitbox::Poly(Poly2d::sample(rng, cfg))
        } else {
            Hitbox::Shape(Shape2d::sample(rng, cfg))
        }
    }
    fn geometry(&self, place: &impl Place) -> Geometry {
        match self {
            Hitbox::Shape(s) => s.geometry(place),
            Hitbox::Poly(s) => s.geometry(place),
        }
    }
}

/// A nonzero velocity for a shape at `from`, often roughly toward a shape at `to`, sometimes
/// along an axis.
pub fn velocity(rng: &mut Rng, cfg: &Config, from: Vec2, to: Vec2) -> Vec2 {
    let d = rng.turn.map_or(to - from, |turn| {
        (turn * Vec2::new(1.0, -1.0)).rotate(to - from)
    });
    let speed = rng.range(0.2, 1.0) * cfg.max_speed;
    let mut toward = |x: f32| {
        if rng.chance(0.85) {
            x.signum()
        } else {
            -x.signum()
        }
    };
    let (tx, ty) = (toward(d.x), toward(d.y));
    let v = match rng.below(7) {
        0..=2 => d * rng.length(0.2, 3.0) + rng.vec2(-0.5, 0.5) * cfg.max_size,
        3 => rng.vec2(-cfg.max_speed, cfg.max_speed),
        4 => Vec2::new(tx * speed, rng.zero()),
        5 => Vec2::new(rng.zero(), ty * speed),
        _ => Vec2::new(tx, ty) * speed,
    };
    let v = if v.length() < 1e-3 * cfg.max_speed {
        Vec2::new(speed, rng.zero())
    } else {
        v
    };
    rng.turned(v) * cfg.faster
}
