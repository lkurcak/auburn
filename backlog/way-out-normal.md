[← Backlog](../BACKLOG.md)

# The way out's normal, which the suites can't see

The suites hold a way out by its length: `contact_error` moves `a` out along the normal by the
true depth, and asks that the plane across it cut no more than the slack into the shapes. That
is how much further the set reaches along the normal than along the shortest way, which grows
with the square of the angle between them: on a curve of radius 1, a normal 0.06 rad off is
within the `base` tests' slack of 2e-3. So a step that only turns the normal changes no answer
of theirs, whatever it does. #213 took `out_along`'s doubled step out on "no answer changed at
1000 times the cases", and only the nudges of one case showed what it had done.

## What the fifteenth review measured

Newton's method on the turn, `out_along`'s last step, is such a step. At 20 times the cases,
6.7% of `cast::own`'s overlapping casts reach it in 3D and 3.6% in 2D, and 9.4% and 2.4% of
`deep`'s, and it moves the way out by 1e-3 rad or more in 4.9% of 3D's. With no steps at all,
`OUT_STEPS` 0 in a scratch copy, both suites' tests of a game's own shapes answer as they do
with it at 1000 times the cases: the same 5 `deep` cases wrong in 3D, none in 2D. So do they
with `quick` in its tries, with no `align` before it, and with neither. 3D's took 196 s
without the steps, and 345 to 349 with them, on 14 threads.

What it does shows in the angle from each way out to the nearest way along which the set
reaches least, found by a search from it with the truth's own support functions, below. Of
`cast::own`'s 171,274 ways out in 3D and 312,439 in 2D, at 20 times the cases, those further
off than 3e-3 rad and than 1e-2:

| | 3D, 3e-3 | 3D, 1e-2 | 2D, 3e-3 | 2D, 1e-2 |
| --- | --- | --- | --- | --- |
| as it is: 10 steps in 3D, 6 in 2D | 250 | 20 | 135 | 35 |
| no steps | 5384 | 2848 | 7434 | 3707 |
| 1 step | 619 | 84 | 678 | 176 |
| 3 steps | 282 | 26 | 168 | 42 |
| 6 steps | 253 | 19 | 135 | 35 |
| 20 steps | 249 | 19 | 134 | 35 |
| `OUT_HALVINGS` 1, of 8 | 260 | 22 | 194 | 56 |
| `OUT_HALVINGS` 4 | 252 | 21 | 134 | 35 |
| `OUT_PROBE` 1e-3, of 3e-3 | 275 | 30 | 222 | 59 |
| `OUT_PROBE` 1e-2 | 236 | 19 | 118 | 26 |
| `quick` in the tries | 254 | 17 | 131 | 33 |
| `OUT_TOLERANCE` 1e-3, of 1e-4 | 268 | 16 | 167 | 32 |
| `OUT_TOLERANCE` 1e-5 | 221 | 22 | 148 | 48 |
| no `align` before it | 285 | 22 | 159 | 50 |
| neither `align` nor the steps | 11,127 | 5274 | 15,109 | 6926 |
| no `quick` in `out_along` | 228 | 19 | 164 | 34 |

So the method is no leftover: without it 3.1% of 3D's ways out and 2.4% of 2D's are more than
3e-3 rad off, where 0.15% and 0.04% are. Its first step does most of that. 3D's 10 steps do
what 6 do, 8 halvings what 4 do, and its tries with `quick`'s normals are as good as with the
steps' alone, which `Reached::touch` keeps for 2 casts at 1000 times the cases from before
`lower`. A probe of 1e-2 does a little better than 3e-3 in both crates.

In the `deep` tests the angle says nothing: 2% of their ways out are 0.1 rad or more from that
way with the steps and without, as the reach is nearly level there.

In `own3d`, the steps cost two of a game's own balls' `cast` 7% under a `Transform3d` and 3%
at `Vec3`, and no other loop of `own2d`'s or `own3d`'s more than 2%, at a load of 8 to 18.

By the support points that `own3d` counts since
([its README](../benches/README.md#support-points)), only the casts of shapes that overlap move
with these constants, and only a ball's. With a switch for each, `cast` takes of two of a game's
own balls, on average and at most:

| | `Vec3` | `Transform3d` |
| --- | --- | --- |
| as it is | 59.4 (862) | 62.0 (787) |
| no steps | 55.7 (269) | 57.0 (261) |
| `OUT_STEPS` 6 | 59.4 (862) | 62.0 (787) |
| `OUT_HALVINGS` 4 | 59.3 (862) | 62.4 (968) |
| both | 59.3 (862) | 62.4 (968) |
| `OUT_PROBE` 1e-2 | 60.2 (894) | 62.5 (1190) |

So of those three constants none saves a benchmark's pair anything: `OUT_STEPS` 6 and
`OUT_HALVINGS` 4 would be for less to explain, and the probe for its normals. What there is to
save is in few pairs: 38 and 41 of the 1024 take more than 100 support points, where the median
is 49, and no hit from outside takes more than 85.

## What to do

- A check in both suites that holds the way out's normal by that angle, where the reach rises
  enough around it to tell: not in `deep`, or weighed by how far the reach rises 0.1 rad off.
  What it allows is a choice: 1e-2 rad passes all but 20 of 171,274 in 3D today.
- Then, by it and by the benchmarks, each in a change of its own: 3D's `OUT_STEPS` 6, as 2D's;
  `OUT_HALVINGS` 4; the tries by `Reached::touch`, and the rule and the path for the steps
  alone gone; `OUT_PROBE` 1e-2.

The search, in 3D's `contact_error` where `hit.time == 0.0`; 2D's turns `best.1` by its
`perp()` either way:

```rust
let reach = |n| -truth.gap(n, DVec3::ZERO);
let mut best = (reach(n), n);
let mut step = 0.05;
for _ in 0..2000 {
    if step < 1e-8 {
        break;
    }
    let (t1, t2) = best.1.any_orthonormal_pair();
    let mut moved = false;
    for way in [t1, -t1, t2, -t2, t1 + t2, t1 - t2, t2 - t1, -t1 - t2] {
        let next = (best.1 + way * step).normalize();
        let r = reach(next);
        if r < best.0 {
            best = (r, next);
            moved = true;
        }
    }
    if !moved {
        step *= 0.5;
    }
}
let angle = n.cross(best.1).length().atan2(n.dot(best.1));
```

The switches were constants read from the environment, one build for every value, as
`CLAUDE.md`'s Reviews says.
