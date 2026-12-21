[← Backlog](../BACKLOG.md)

# The way out where the set is nearly a ball about the origin

Where a game's own curved shapes overlap so deep that one's middle is near the other's, `cast`
takes a way out that isn't the shortest, by more than the randomized suites allow, since #213
(0.7.40). The suites pass at 1000 times the cases only by rounding: two of their cases are
there, and both come out right on x86-64, where a nudge of 0.01 gets the first wrong more often
than not.

## The case

From 3D's `cast::own_transform3d_huge` at 1000 times the cases: a `Round`, a game's own ball,
whose center is 96 from a `Pill`'s core, a game's own capsule, 51,610 deep. The set of the moves
that put one onto the other is a capsule of radius 51,706 whose core passes 96 from the origin.
EPA's way out is 1.9 rad from the shortest, and reaches 170 further.

How far past the shortest way out `cast`'s reaches, over 2000 nudges of the ball's position, each
coordinate by up to the nudge, on the runner's container (x86-64). The `huge` tests allow 20:

| | as drawn | by 0.01: over 20, most | by 30: over 20, most | by 300: over 20, most |
|---|---:|---:|---:|---:|
| 0.7.29, EPA's way out as it is | 170 | 2000, 170 | 2000, 210 | 1945, 237 |
| ff8f2cb, before #213 | 0.67 | 71, 61 | 137, 102 | 32, 84 |
| 82431c5, after #213 | 0.67 | 1140, 122 | 1093, 150 | 113, 121 |
| 5627ff5, 0.7.40 | 0.67 | 1140, 122 | 1093, 150 | 113, 121 |
| since `Simplex::quick` (#219) | 0.67 | 1140, 122 | 1091, 150 | 111, 121 |

On aarch64, the case as drawn is 21.75 past, by `ci / test (macos-latest)` on #219's first
commit, which had it as a regression test that asked for 2.

The other is `Cast Round-Poly3d @Transform3d (tiny)`, a ball that holds a whole polyhedron.

## Why

`out_along` moves the way out by Newton's method on the turn, how far the set's normal where `a`
leaves turns from the way out. Near the middle of a set that is nearly a ball, the turn is the
tilt times the distance to the middle over the radius: here 96 over 51,706, 2e-3 of it. So the
slope the method probes for is within the normals' own error, and where it finds none it steps
by the turn itself, 2e-3 of what is left, ten times.

#189 doubled that step while the set reached less far, up to 256 times (`OUT_REACH`), and its
comment named this: "along a flat way where `a` touches an edge or an end [the turn] is the depth
over the radius whatever the way out". #213 took the doubling out, as no answer changed at 1000
times the cases (`git show c886c74`). The table says what it was for.

How far the set reaches along a way out is exact to a rounding there, one support point, where
the turn is a ray cast and a contact. And its slope by the way out is the miss that
`Simplex::quick` and `align` go by, how far the set's face along the way out is from the point
straight out from the origin: 96 times the sine of what is left, to a rounding of 51,706.

## What to do

1. Put the doubling back, in both crates, and run the nudges: as many past the slack as before
   #213, or fewer.
2. Try for none: where Newton's method on the turn finds no slope, go down the reach by the miss
   instead, with the step picked by the reach, which costs a support point a try. The set's
   normals jump across a capsule's side, where the answer here is, so the miss is the face's, as
   `quick` takes an edge's in 3D.
3. A check in both randomized suites that draws this: a `Round` or a `Pill` whose middle is
   within a hundredth of its size of the other's, so that 20 times the cases hold it to the
   slack. And a regression test of the nudges, not of one case, which a platform rounds
   otherwise.
4. Both suites whole at 1000 times the cases, and `own2d` and `own3d`, as for any change to the
   steps at a curve.

## The nudges

As `auburn3d/examples/nudge.rs`, a scratch file, with `cargo run --release -p auburn3d --example
nudge`. For another commit, `git archive` it to a folder with a target dir of its own.

```rust
//! Scratch: the Pill-Round case of 1000 times the cases, with `b` nudged.
use auburn3d::prelude::*;
use auburn3d::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
struct Pill(Vec3, Vec3, f32);
impl Shape for Pill {
    fn support(&self, dir: Vec3) -> Vec3 {
        let end = if dir.dot(self.1 - self.0) >= 0.0 {
            self.1
        } else {
            self.0
        };
        end + dir.normalize_or_zero() * self.2
    }
}
#[derive(Clone, Copy, Debug)]
struct Round(f32);
impl Shape for Round {
    fn support(&self, dir: Vec3) -> Vec3 {
        dir.normalize_or_zero() * self.0
    }
}
fn at(t: Vec3, q: [f32; 4], scale: f32) -> Transform3d {
    Transform3d {
        translation: t,
        rotation: Quat::from_xyzw(q[0], q[1], q[2], q[3]),
        scale,
    }
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

fn main() {
    let a = Pill(
        Vec3::new(2377.3818, -5327.553, -1207.7234),
        Vec3::new(1363.9639, -6186.2505, 399.20685),
        15810.473,
    );
    let ta = at(
        Vec3::new(-21017.656, 15132.172, 2091.412),
        [-0.93676066, 0.24453284, -0.24867103, 0.029081438],
        1.9838779,
    );
    let b = Round(10398.621);
    let vel = Vec3::new(63752.34, 63752.34, 63752.34);
    let w = |p: Vec3| (ta.translation + ta.rotation * (p * ta.scale)).as_dvec3();
    let (a0, a1) = (w(a.0), w(a.1));
    for nudge in [0.0f32, 0.01, 1.0, 30.0, 300.0] {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let (mut n, mut over2, mut over20, mut worst, mut sum) = (0, 0, 0, 0.0f64, 0.0f64);
        for _ in 0..2000 {
            let t = Vec3::new(-13378.637, 23753.441, 6169.086)
                + Vec3::new(rng.next(), rng.next(), rng.next()) * nudge;
            let tb = at(t, [0.0, 0.0, 0.70710677, -0.70710677], 1.9560783);
            let Some(hit) = a.at(&ta).cast(&b.at(&tb), vel) else {
                continue;
            };
            if hit.time > 0.0 {
                continue;
            }
            // How far the set reaches along `n`, and along the shortest way out.
            let c = tb.translation.as_dvec3();
            let radii = f64::from(a.2 * ta.scale) + f64::from(b.0 * tb.scale);
            let reach = |n: Vec3| {
                let n = n.as_dvec3();
                (c - a0).dot(n).max((c - a1).dot(n)) + radii
            };
            let d = a1 - a0;
            let s = ((c - a0).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            let depth = radii - (a0 + d * s - c).length();
            let further = reach(hit.normal) - depth;
            n += 1;
            over2 += usize::from(further > 2.0);
            over20 += usize::from(further > 20.0);
            worst = worst.max(further);
            sum += further;
            if nudge == 0.0 {
                break;
            }
        }
        println!(
            "nudge {nudge:6}: {n} overlap, {over2} more than 2 further, {over20} more than 20, {worst:.2} at most, {:.3} on average",
            sum / n as f64
        );
    }
}
```
