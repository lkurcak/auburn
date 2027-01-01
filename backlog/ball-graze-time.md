[← Backlog](../BACKLOG.md)

# A ball that grazes from a rounding away: a time long after

A ball that starts a rounding short of touching a point, and moves along it, has a `toi` and a `cast`
long after, when the two are far apart (1 Jan 2027, found on the way to
a box's corner at a capsule's side, whose sweep takes a capsule's end by the same formula):

```rust
let ball = Ball::new(294.4982);
let at = Vec3::new(-293.46072, 26.479794, -16.010178);
let point = Vec3::new(-0.5647608, 0.07493751, -0.3919562);
let vel = Vec3::new(0.101031706, 0.95426774, -0.28136396);
// Some(107.08497), and against `Box3d::new(point.abs())` at the origin too, whose corner it is.
ball.at(&at).toi(&Point.at(&point), vel);
```

By `f64`, they are 1.63e-6 apart now, come no nearer than that, 7.2e-5 from now, and are 18.9 apart
at 107. So `None` is right, and a touch now would be within a rounding of it: not one at 107, whose
`cast` has a point 17.5 from the box.

`chord_times`, in both crates' `cast.rs`, has the entry as `c / far`: `c`, the square of the distance
less the radius's, is here one rounding of the radius squared, 0.0078, where it is 9.6e-4, and `far`,
the half chord less how fast the point nears the center, is 7.2e-5, as the half chord rounds to
nothing on a path that grazes. A rounding over a slant.

It does a game little harm: a move asks only whether a hit is within the step, and a hit so far
ahead isn't. The randomized suites skip such a path as too close to call: this one is an end's touch
in the sweep of a capsule's segment against a turned box, the one such among that pair's tests at 100
times the cases, with nothing else ahead of it. 2D's `chord_times` is the same code, and not tried.

## What to do

1. The entry is no later than where the path is nearest the center, `-along / speed_squared`: hold
   it to that, which makes this one 7.2e-5. It is the basic pairs' hot path, a point's and a ball's
   `toi` against a ball, so by a select, with `queries2d`, `queries3d` and
   `python3 benches/diff-loops.py` before and after, as `CLAUDE.md` says.
2. A regression test in each crate, of this scene and 2D's like, nudged along the path.
