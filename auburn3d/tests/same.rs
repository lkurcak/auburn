//! Every query's answer is the same on every machine, to the bit, as the crate's docs promise: many
//! of them, mixed into a number for each query.
//!
//! A change to the queries changes a number, on purpose: put in the one that the failure prints. A
//! machine, a build or a feature that gives another with no change is a bug, and the number stays.
//! The failure prints a number for each kind of pair too, so that two machines' output says which
//! pairs differ.

use auburn3d::prelude::*;

/// Mixes numbers into one, in order (FNV-1a).
#[derive(Clone, Copy)]
struct Mix(u64);

impl Mix {
    const NEW: Self = Self(0xcbf2_9ce4_8422_2325);

    fn number(&mut self, number: u64) {
        for byte in number.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn float(&mut self, x: f32) {
        assert!(!x.is_nan());
        self.number(x.to_bits().into());
    }

    fn vec(&mut self, v: Vec3) {
        for x in v.to_array() {
            self.float(x);
        }
    }

    fn slide(&mut self, slide: &Slide) {
        self.vec(slide.moved);
        self.vec(slide.vel);
        for hit in slide.hits() {
            self.number(hit.obstacle as u64);
            self.float(hit.time);
            self.vec(hit.normal);
            self.vec(hit.point);
        }
    }
}

/// A small generator (SplitMix64), so that every run draws the same scenes: by sums, products and
/// roots alone, which are the same everywhere.
struct Rng(u64);

impl Rng {
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let unit = ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32;
        lo + (hi - lo) * unit
    }

    fn one_in(&mut self, n: u32) -> bool {
        self.range(0.0, n as f32) < 1.0
    }

    fn vec3(&mut self, reach: f32) -> Vec3 {
        Vec3::from([0; 3].map(|_| self.range(-reach, reach)))
    }

    /// Any turn, or now and then none, or a quarter turn about y.
    fn turn(&mut self) -> Quat {
        if self.one_in(8) {
            return Quat::IDENTITY;
        }
        let [x, y, z, w] = if self.one_in(8) {
            [0.0, 1.0, 0.0, 1.0]
        } else {
            [0; 4].map(|_| self.range(-1.0, 1.0))
        };
        let length = (x * x + y * y + z * z + w * w).sqrt();
        Quat::from_xyzw(x / length, y / length, z / length, w / length)
    }

    /// A velocity: now and then none, or along an axis.
    fn vel(&mut self) -> Vec3 {
        let vel = self.vec3(4.0);
        if self.one_in(16) {
            Vec3::ZERO
        } else if self.one_in(4) {
            Vec3::new(0.0, vel.y, 0.0)
        } else {
            vel
        }
    }

    /// One of the built-in shapes but a cylinder and a polyhedron. A segment and a capsule are upright now and then.
    fn shape(&mut self) -> Shape3d {
        let half = self.vec3(1.0).abs() + 0.1;
        let end = if self.one_in(4) {
            Vec3::Y * half.y
        } else {
            self.vec3(1.0)
        };
        match self.range(0.0, 5.0) as u32 {
            0 => Shape3d::point(),
            1 => Shape3d::ball(half.x),
            2 => Shape3d::box3d(half),
            3 => Shape3d::segment(-end, end),
            _ => Shape3d::capsule(-end, end, half.x),
        }
    }

    /// A cylinder, now and then along y, as a barrel that stands.
    fn cylinder(&mut self) -> Cylinder3d {
        let half = self.vec3(1.0).abs() + 0.1;
        let end = if self.one_in(4) {
            Vec3::Y * half.y
        } else {
            self.vec3(1.0)
        };
        Cylinder3d::new(-end, end, half.x)
    }

    /// A polyhedron: of 4 to 24 points, or a box with a corner a little off, so that it has faces nearly
    /// in one plane.
    fn polyhedron(&mut self) -> Poly3d {
        if self.one_in(2) {
            let points = self.range(4.0, 25.0) as usize;
            return Poly3d::new((0..points).map(|_| self.vec3(1.5)).collect::<Vec<_>>());
        }
        let half = self.vec3(1.5).abs() + 0.1;
        let bump = self.range(0.0, 1e-3);
        Poly3d::new([0, 1, 2, 3, 4, 5, 6, 7].map(|k| {
            let side = |bit: i32| if k & bit == 0 { -1.0 } else { 1.0 };
            let corner = Vec3::new(side(1), side(2), side(4)) * half;
            corner + Vec3::Y * if k == 3 { bump } else { 0.0 }
        }))
    }
}

/// A shape of the game's own, by its support function alone: a ball, flat on top and below.
struct Bun(f32);

impl Shape for Bun {
    fn support(&self, dir: Vec3) -> Vec3 {
        let up = 0.6 * self.0;
        let round = self.0 * dir.normalize_or_zero();
        if round.y.abs() <= up {
            return round;
        }
        let out = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
        0.8 * self.0 * out + Vec3::Y * up.copysign(dir.y)
    }
}

/// A transformation of the game's own, which stretches a shape along its axes, as bevy's can.
struct Stretched {
    at: Vec3,
    turn: Quat,
    scale: Vec3,
}

impl Transformation3d for Stretched {
    fn apply_to_origin(&self) -> Vec3 {
        self.at
    }

    fn apply(&self, point: Vec3) -> Vec3 {
        turned(self.turn, self.scale * point) + self.at
    }

    fn support_direction(&self, dir: Vec3) -> Vec3 {
        self.scale * turned(self.turn.inverse(), dir)
    }

    fn rotation_and_scale(&self) -> Option<(Quat, Vec3)> {
        Some((self.turn, self.scale))
    }
}

/// `v` turned by `q`: since 0.33, which bevy takes, glam's `*` rounds less often on some processors.
fn turned(q: Quat, v: Vec3) -> Vec3 {
    let axis = q.xyz();
    v * (q.w * q.w - axis.dot(axis)) + axis * (v.dot(axis) * 2.0) + axis.cross(v) * (q.w * 2.0)
}

/// A number for each query, of all its answers.
const WANT: [(&str, u64); 9] = [
    ("bounding_box", 0x5a2c_52fa_510e_5b6a),
    ("collides", 0x1fa0_50d0_ed4c_001a),
    ("penetrates", 0x2aca_956d_ede6_e332),
    ("toi", 0xb139_6020_81f8_7c13),
    ("cast", 0xf092_53f3_c712_7921),
    ("toi_and_exit", 0xfbf5_04f3_4967_c90d),
    ("each_touch", 0x46f8_330f_171a_c1b1),
    ("move_and_slide", 0xf9bd_185e_6ccc_7ea6),
    ("move_and_collide", 0x29e4_b40d_efd3_3870),
];

/// Mixes each query's answers about two shapes into its number.
fn answers<A: Shape, S: Transformation3d, B: Shape, T: Transformation3d>(
    mixes: &mut [Mix; 9],
    a: &Collider<'_, A, S>,
    b: &Collider<'_, B, T>,
    vel: Vec3,
) {
    let [
        boxes,
        collides,
        penetrates,
        toi,
        cast,
        exits,
        touches,
        slides,
        stops,
    ] = mixes;
    for (least, greatest) in [a.bounding_box(), b.bounding_box()] {
        boxes.vec(least);
        boxes.vec(greatest);
    }
    collides.number(a.collides(b).into());
    if let Some(out) = a.penetrates(b) {
        penetrates.vec(out);
    }
    if let Some(time) = a.toi(b, vel) {
        toi.float(time);
    }
    if let Some(hit) = a.cast(b, vel) {
        cast.float(hit.time);
        cast.vec(hit.normal);
        cast.vec(hit.point);
    }
    if let Some((entry, exit)) = a.toi_and_exit(b, vel) {
        exits.float(entry);
        exits.float(exit);
    }
    a.each_touch(b, 0.1, |touch| {
        touches.vec(touch.point);
        touches.vec(touch.normal);
        touches.float(touch.depth);
    });
    slides.slide(&a.move_and_slide([*b], vel, 0.5));
    stops.slide(&a.move_and_collide([*b], vel, 0.5));
}

/// Each query's number, of what `of` draws and asks about, so many times.
fn many(times: u32, seed: u64, mut of: impl FnMut(&mut Rng, &mut [Mix; 9])) -> [Mix; 9] {
    let (mut rng, mut mixes) = (Rng(seed), [Mix::NEW; 9]);
    for _ in 0..times {
        of(&mut rng, &mut mixes);
    }
    mixes
}

/// Where two shapes are, each turned twice, by a transformation of a transformation.
fn places(rng: &mut Rng) -> [Transform3d; 2] {
    [0; 2].map(|_| {
        let at = Transform3d {
            translation: rng.vec3(1.5),
            rotation: rng.turn(),
            scale: rng.range(0.5, 2.0),
        };
        at * Transform3d::from_rotation(rng.turn())
    })
}

#[test]
fn every_query_answers_the_same_on_every_machine() {
    let kinds = [
        (
            "built-in shapes",
            many(6000, 1, |rng, mixes| {
                let (a, b, [at_a, at_b]) = (rng.shape(), rng.shape(), places(rng));
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
        (
            "built-in shapes that don't turn",
            many(6000, 2, |rng, mixes| {
                let (a, b) = (rng.shape(), rng.shape());
                let (at_a, at_b) = (rng.vec3(1.5), rng.vec3(1.5));
                let at_b = ScaleTranslate3d::new(at_b, rng.range(0.5, 2.0));
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
        (
            "a built-in shape and a polyhedron",
            many(3000, 3, |rng, mixes| {
                let (a, b, [at_a, at_b]) = (rng.shape(), rng.polyhedron(), places(rng));
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
        (
            "two polyhedra",
            many(1000, 4, |rng, mixes| {
                let (a, b, [at_a, at_b]) = (rng.polyhedron(), rng.polyhedron(), places(rng));
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
        (
            "a game's own shape and a built-in one",
            many(1000, 5, |rng, mixes| {
                let (a, b, [at_a, at_b]) = (Bun(rng.range(0.2, 1.0)), rng.shape(), places(rng));
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
        (
            "a cylinder and a built-in shape",
            many(2000, 7, |rng, mixes| {
                let (a, b, [at_a, at_b]) = (rng.cylinder(), rng.shape(), places(rng));
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
        (
            "a cylinder and a polyhedron",
            many(1000, 9, |rng, mixes| {
                let (a, b, [at_a, at_b]) = (rng.cylinder(), rng.polyhedron(), places(rng));
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
        (
            "two cylinders",
            many(1000, 8, |rng, mixes| {
                let (a, b, [at_a, at_b]) = (rng.cylinder(), rng.cylinder(), places(rng));
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
        (
            "built-in shapes, one of them stretched",
            many(1000, 6, |rng, mixes| {
                let (a, b, [at_a, _]) = (rng.shape(), rng.shape(), places(rng));
                let at_b = Stretched {
                    at: rng.vec3(1.5),
                    turn: rng.turn(),
                    scale: rng.vec3(1.5).abs() + 0.2,
                };
                answers(mixes, &a.at(&at_a), &b.at(&at_b), rng.vel());
            }),
        ),
    ];

    let mut all = [Mix::NEW; 9];
    let mut by_kind = String::new();
    for (kind, mixes) in &kinds {
        by_kind += &format!("{kind}:\n");
        for ((all, mix), (query, _)) in all.iter_mut().zip(mixes).zip(WANT) {
            all.number(mix.0);
            by_kind += &format!("  {query}: {:#018x}\n", mix.0);
        }
    }
    let mut got = String::new();
    for (mix, (query, _)) in all.iter().zip(WANT) {
        got += &format!("    (\"{query}\", {:#018x}),\n", mix.0);
    }
    assert!(
        all.map(|mix| mix.0) == WANT.map(|(_, number)| number),
        "the numbers are now\n{got}and by kind\n{by_kind}"
    );
}
