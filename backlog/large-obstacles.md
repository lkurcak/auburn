[← Backlog](../BACKLOG.md)

# A 3D box or `Poly3d` that moves up to an obstacle 30 times its size or more

The `moves` tests of 3D's suite hold `move_and_slide` and `move_and_collide` to the exact truth,
against obstacles as large as what moves, 10 times larger and 100. Against 100 times,
`moves::vec3_100_times` and `moves::transform3d_100_times` are ignored for this:

```sh
AUBURN_RANDOMIZED_SCALE=20 cargo test --profile randomized --all-features -p auburn3d \
  --test randomized -- --ignored moves::
```

## What is wrong

At 20 times the cases, 4 pairs have one scene wrong each, and at 300 times, 69 of 2.2 million scenes
of eleven moves are (27 Dec 2026). How, by the three scenes that a test prints of each pair:

| pair | wrong of 60,000 | how |
| --- | --- | --- |
| `Box3d`–`Poly3d` | 15 | ends up to 67 skins inside, or a normal's plane cuts in by up to 1200 |
| `Poly3d`–`Poly3d` | 9 | the plane cuts in by up to 430 skins |
| `Capsule`–`Poly3d` | 4 | ends up to 27 skins inside, or the point is 3.5 times the check's slack off |
| `Box3d`–`Box3d` | 3 | the plane cuts in by up to 360 skins |
| `Ball`–`Poly3d`, `Round`–`Poly3d` | 1 each | the plane cuts in by up to 450 skins |
| `Box3d`–`Segment`, `Poly3d`–`Segment` | 15, 17 | the point is up to 1.4 times the slack off |
| the other three | 4 | the same |

What the last two rows have is 1e-4 of the obstacle's size, and a wider slack would do for them.
Against obstacles 10 times larger, which pass at 20 times the cases, 10 of 1.5 million scenes have
a normal that cuts in at 200 times.

At 1000 times (28 Dec 2026), 18 scenes are wrong, of 100,000 for each pair: 15 against obstacles 10
times larger, and 3 against ones as large as what moves. A `Box3d` against a `Capsule` has 12 of them,
2 against one as large, and a `Ball` against a `Poly3d` 4. Of the 13 printed, 12 have a normal whose
plane cuts in, by up to 9 skins, or leaves out up to 0.3.

2D passes all three sizes at 20 times the cases, and at 500 times, 9 of 11.4 million scenes have a
hit that isn't where it says, 7 of them against 100 times, and none ends inside. At 1000 times (29 Dec
2026), 19 of 22.8 million do, 17 against 100 times and 2 against 10, and none ends inside: 13 have a
normal whose plane cuts in, by up to 1400 skins, 2 one that leaves out up to 2.6, and 4 a point up to
2.5 times the slack off.

The worst, which the tests found as they were written, is a turned box that comes up to an edge of a
larger one, and goes in with no hit:

```rust
// 151 times its reach: 1.2 skins off, it ends 0.385 in.
let a = Box3d::new(Vec3::new(0.37879866, 0.32700884, 0.45621985));
let ta = Transform3d {
    translation: Vec3::new(-0.93168086, 2.1902945, 2.2438025),
    rotation: Quat::from_xyzw(0.0, 1.0, 0.0, 0.0),
    scale: 2.3305876,
};
let b = Box3d::new(Vec3::new(138.67798, 84.70771, 173.71063));
let tb = Transform3d {
    translation: Vec3::new(-132.15805, 168.10207, 74.05067),
    rotation: Quat::from_xyzw(0.9033815, -0.24194601, 0.13624525, 0.3268045),
    scale: 1.0,
};
let vel = Vec3::new(-3.7545083, 0.3522021, -0.87358856);
a.at(&ta).move_and_collide([b.at(&tb)], vel, 0.12250894); // no hit
a.at(&ta).cast(&b.at(&tb), vel); // time 0.0011, and the right normal
```

With `a` nudged by up to 1e-3, 6.9% of 100,000 such moves have no hit and end inside, and by up to
1e-2, 0.7% of those that start outside. On a slab's face, away from its edges, none of 200,000 boxes
turned any way does, up to 3000 times their size, nor has a normal 0.01 off. Over the slab's edge,
none ends inside, but the plane of the hit's normal cuts in by more than the skin on 0.04% at 100
times, 0.4% at 300 and 2.9% at 1000.

## Why

A box or a polyhedron grown by the skin has no formula, so `grown_cores_hit` casts it through the
support functions, with the skin for its radius. That is 1/256 of the mover's size, so against a
shape 150 times as large it is about 1e-5 of the set that GJK looks in, a few roundings of its
points. In the case above, `first_along` stalls with the simplex's nearest point 0.0077 away, where
the set is 0.0035 away, and takes that for a hit now, along the way to that point, which is 1 rad
off. `vel` goes along that normal, so the move takes `a` for leaving, and has no hit.

`cast` answers the same pairs by the separating axis test, which needs no radius, and is right.

A capsule has the same fault from the other side: 0.41 off a sharp edge of a tetrahedron 1500
across, it hits it at time 0, by the slack that `RoundedCast` widens every face's slab by, 1e-5 of
the polyhedron's size, which reaches 0.4 past an edge that sharp.

## What to try

- Only a hit at time 0 whose normal `vel` goes along loses the hit, and few moves have one. There,
  ask the separating axis test for the shapes as they are: if it has them touch within the step, that
  is the hit, back by the skin along its normal.
- A normal's plane shows whether it is right, by one support point of each shape. Where it cuts in by
  more than the skin, take the separating axis test's.
- A test of the grown shapes by their faces and edges, as the capsule's sweep of a polyhedron, needs
  no GJK, and is the most work.

Time `move_and_slide` before and after (`CLAUDE.md`, Benchmarks). Against obstacles 1000 times larger,
the skin of a small mover is within a rounding of where the obstacle is, so what can be held there
is less: the docs of `move_and_slide` say so.
