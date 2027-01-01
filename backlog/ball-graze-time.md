[← Backlog](../BACKLOG.md)

# A shape that grazes from a rounding away: a time long after

A ball that a `cast` has brought up to another shape, and that goes on along it, is told of a hit long
after the two have parted, in both crates:

```rust
let ball = Ball::new(294.4982);
let at = Vec3::new(-293.46072, 26.479794, -16.010178);
let point = Vec3::new(-0.5647608, 0.07493751, -0.3919562);
let vel = Vec3::new(0.101031706, 0.95426774, -0.28136396);
// Some(107.08497), and against `Box3d::new(point.abs())` at the origin too, whose corner it is.
ball.at(&at).toi(&Point.at(&point), vel);
```

By `f64`, they are 1.63e-6 apart now, come no nearer than that, 7.2e-5 from now, and are 18.9 apart at
107. So `None` is right, or a touch now, within a rounding: not one at 107.

It isn't rare where a game goes on from where a `cast` stopped, as along a wall or under a ledge. Of the
casts along the surface, square to the hit's normal, from where a `cast` brought a ball or a capsule
(nineteenth review, 1 Jan 2027), this many hit where the two are more than a hundredth of the mover's
radius apart:

| | like sizes | the other 10 times larger |
| --- | --- | --- |
| 2D: a ball, at a ball | 1.2% | 2.1% |
| 2D: a ball, at a point, at a box | 0.6%, 0.3% | |
| 3D: a ball, at a ball | 1.6% | 3.0% |
| 3D: a ball, at a point, at an upright box, at an upright capsule | 0.7%, 0.3%, 1.1% | 0.6%, 0.1%, 1.8% |
| 3D: a capsule, at a ball, at a capsule | 1.1%, 1.1% | 2.5%, 1.9% |
| 3D: a capsule turned another way, at a capsule, a segment, a box, a polyhedron | 0.7%, 0.3%, 0.1%, 0.2% | 1.5%, 0.2%, 0.02%, 0.02% |

At a ball, most of those are more than a radius apart, and the worst 15,000 in 3D and 48,000 in 2D. Within
a step of a tenth of a radius, 1 in 10,000 at most, so a move, which asks only for a hit within its step,
hardly meets one. The randomized suites skip such a path as too close to call.

The entry is `c / far`: `c`, the square of the distance less the radius's, is here one rounding of the
radius squared, and `far`, the half chord less how fast the two near each other, is next to nothing, as
the half chord rounds to 0 on a path that grazes. A rounding over a slant.

## What to do

1. The entry is no later than where the path is nearest the center, `-along / speed_squared`. So take the
   sooner of the two, in `chord_times` of both crates' `cast.rs`, by one division of two lanes:

   ```rust
   let times = Vec2::new(c.max(0.0), -along) / Vec2::new(far, speed_squared);
   // A NaN, from inside, stays one, which `later` makes 0.
   let entry = later(0.0, if times.y < times.x { times.y } else { times.x });
   ```

   And so in the three quadratics of 3D's sweeps, `entry` in `polyhedra.rs` and `entries` in
   `turned_capsules.rs`, whose `a` is one number and so its reciprocal, and in `rounded_segments.rs`.
   Tried in a scratch copy, none of 29 million such casts in the two crates hits where the two are a
   thousandth of a radius apart. Picking what is over what by two selects, with no second division, is as
   right, but LLVM made a branch of them: 2D ball–ball `toi` took 1.8 times as long and 3D's 1.2.
   This costs next to nothing: in turns with `main`'s binary, nearly every loop of the benchmarks below
   takes as long within 3%. Those that don't are 3D ball–ball `toi_and_exit` at `Vec3`, 9% more, 2D
   point–ball's under a `Transform2d`, 7%, a capsule's `toi` at a rock, 6%, and in `slide2d` a box on one
   tile, 5%, and a capsule, 3 to 4%.
2. It is the basic pairs' hot path: `queries2d`, `queries3d`, `segments3d`, `polyhedra3d`, `slide2d` and
   `slide3d` before and after, and `python3 benches/diff-loops.py`, as `CLAUDE.md` says.
3. A regression test in each crate of such casts, from where a `cast` stopped, as the scan made them: no
   hit where the two are apart, by `f64`. And a test of it in both suites, if the cost is small: a cast on
   from where one stopped, along what it hit.
