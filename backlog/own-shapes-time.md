[← Backlog](../BACKLOG.md)

# A game's own shapes, timed

No benchmark has a game's own shape: the only one in them, `enums2d`'s `Hitbox`, hands out
built-in primitives. Yet a game's own shape is what takes the steps at a curve (#185 to #194),
with a ball or a capsule under bevy's uneven scale: `Form::can_curve` holds for any shape
without a primitive, as auburn can't see into its support function. None of those pull requests
timed a shape that takes them. #185 timed two rocks and a capsule against a box, which don't,
and #213 found nothing to time. [Performance](performance.md) asks a change to a shape of the
game's own for a benchmark of it.

Timed by the review of 21 Dec, the steps cost a game's own shapes up to 15 times their time on
0.7.29, the last release before them.

## What they take

A game's own ball of radius 0.6 by its support alone, `dir.normalize_or_zero() * r`, and a box
by `copysign`. Each is cast against a box of half size (1, 0.5, 0.75) at the origin, or against
a game's own ball of radius 1. The 1024 scenes are drawn once, at positions in [-3, 3] and
velocities in [-4, 4] on each axis, and queried 200,000 times in an order that doesn't come
round. The rows on overlaps and hits query only those scenes, 20,000 times: 73 and 106 of them
in 3D, 177 and 196 in 2D. In ns, release, on the runner's container at a load of 2 to 6, one
run each:

| 3D | 0.7.29 | `main`, 040b6eb | ratio |
|---|---:|---:|---:|
| own ball `cast` box, every scene | 1,234 | 9,324 | 7.6 |
| own ball `cast` box, overlapping now | 7,582 | 115,769 | 15.3 |
| own ball `cast` box, a hit from outside | 4,525 | 7,959 | 1.8 |
| own ball `toi` box, every scene | 727 | 722 | 1.0 |
| own ball `penetrates` box, overlapping | 3,567 | 3,565 | 1.0 |
| own ball `cast` own ball | 1,576 | 15,919 | 10.1 |
| own box `cast` box | 579 | 1,163 | 2.0 |
| built-in ball `cast` box, for scale | 17.5 | 17.6 | 1.0 |

| 2D | 0.7.29 | `main`, 040b6eb | ratio |
|---|---:|---:|---:|
| own ball `cast` box, every scene | 387 | 1,240 | 3.2 |
| own ball `cast` box, overlapping now | 1,159 | 5,543 | 4.8 |
| own ball `cast` box, a hit from outside | 600 | 1,104 | 1.8 |
| own ball `cast` own ball | 570 | 6,012 | 10.6 |
| own box `cast` box | 209 | 377 | 1.8 |

## Where it goes

- In a scratch copy with `Form::can_curve` false, 3D's own ball takes 1,242 ns a `cast`, as on
  0.7.29, and the own box 644. So the steps are all of it, and a game's own polytope, which
  they only find flat, pays 1.8 times for them.
- With `OUT_STEPS` at 0, 3D's `cast` of shapes that overlap now takes 13.8 µs: `out_along`'s
  steps are 102 of its 116 µs. Each way out it tries is an `exit_along`, which works out the
  whole contact: `align` for the normal, and `face`, `by_shapes` and `refresh` for the point.
  `out_along` keeps the point only of the best way out, so the point of every other try is
  thrown away.
- Where the shapes overlap, `cast` now takes 32 times `penetrates`' time. Measured against the
  built-in ball's exact way out, `cast`'s goes out within 2.4e-7 of the true depth, and
  `penetrates`', EPA's, within 3.2e-5. Their directions still differ by up to 2.8e-2 rad, so
  that is where two ways out nearly tie, as at an edge.

## What to do

1. A benchmark of a game's own shapes, in 2D and 3D: a ball and a box by their support alone,
   against a box and against each other, in `toi`, `cast` and `penetrates`.
2. Bring their time down within what the suites hold them to at 1000 times the cases. Two
   leads: work out the point only for the way out `out_along` keeps, and stop the steps once
   `align`'s first probes find the set flat, as a polytope's always is.
3. If the steps can't keep both suites passing at 1000 times the cases in much less time, ask
   the owner, in the decision format, how exact a game's own curved shape has to be against
   its speed. `penetrates` already stops at EPA's tolerance.

Re-time after #213, which changes `out_along`, before starting.
