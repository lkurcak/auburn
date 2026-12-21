[← Backlog](../BACKLOG.md)

# A game's own shapes' `cast`, as fast as before the steps at a curve

A game's own shape is what takes the steps at a curve (#185 to #194), with a ball or a capsule
under bevy's uneven scale: `Form::can_curve` holds for any shape without a primitive, as auburn
can't see into its support function. No pull request timed a shape that takes them: #185 timed
two rocks and a capsule against a box, which don't, and #213 found nothing to time. `own2d` and
`own3d` time them now: a ball and a box of a game's own, by their support functions alone,
against a box and against each other, beside parry's queries of two support maps with the same
shapes.

## What they take

Only `cast` slowed, as only `cast` takes the steps, in `Reached::hit` and `out_along`: the other
four queries take 0.92 to 1.02 times their time on 0.7.29. In ns, the best of two runs of each
build in turn on the runner's container, at a load of 1.3 to 2.9, and parry's of one run:
c886c74 is `main` after #213, and now is since `out_along` stops at a turn of 1e-4 rad.

| 3D `cast` | 0.7.29 | c886c74 | now | now to 0.7.29 | parry | now to parry |
|---|---:|---:|---:|---:|---:|---:|
| `own_ball-box`, `Vec3` | 3,132 | 32,970 | 10,008 | 3.2 | 2,510 | 4.0 |
| `own_ball-box`, `Transform3d` | 3,522 | 39,040 | 10,265 | 2.9 | 2,339 | 4.4 |
| `own_box-box`, `Vec3` | 1,066 | 2,251 | 2,254 | 2.1 | 770 | 2.9 |
| `own_box-box`, `Transform3d` | 2,384 | 4,484 | 4,480 | 1.9 | 1,506 | 3.0 |
| `own_ball-own_ball`, `Vec3` | 3,206 | 31,924 | 15,424 | 4.8 | 2,973 | 5.2 |
| `own_ball-own_ball`, `Transform3d` | 4,687 | 72,869 | 28,060 | 6.0 | 2,736 | 10.3 |
| `own_ball-own_box`, `Vec3` | 3,119 | 28,756 | 9,216 | 3.0 | 2,512 | 3.7 |
| `own_ball-own_box`, `Transform3d` | 3,907 | 45,203 | 11,457 | 2.9 | 2,352 | 4.9 |

| 2D `cast` | 0.7.29 | c886c74 | now | now to 0.7.29 | parry | now to parry |
|---|---:|---:|---:|---:|---:|---:|
| `own_ball-box`, `Vec2` | 691 | 2,870 | 1,612 | 2.3 | 560 | 2.9 |
| `own_ball-box`, `Transform2d` | 727 | 3,409 | 1,892 | 2.6 | 574 | 3.3 |
| `own_box-box`, `Vec2` | 320 | 628 | 630 | 2.0 | 273 | 2.3 |
| `own_box-box`, `Transform2d` | 467 | 890 | 885 | 1.9 | 372 | 2.4 |
| `own_ball-own_ball`, `Vec2` | 826 | 9,582 | 4,001 | 4.8 | 822 | 4.9 |
| `own_ball-own_ball`, `Transform2d` | 938 | 11,285 | 4,532 | 4.8 | 837 | 5.4 |
| `own_ball-own_box`, `Vec2` | 665 | 2,871 | 1,621 | 2.4 | 577 | 2.8 |
| `own_ball-own_box`, `Transform2d` | 746 | 3,565 | 1,879 | 2.5 | 576 | 3.3 |

On 0.7.29, a game's own ball's `cast` took 1.0 to 1.7 times parry's time. What the steps bought:
in pair 443 of `own3d`, two of the game's own balls at `Vec3`, the normal is 9e-5 rad from the
truth, where 0.7.29's was 3.1e-3 and parry's 2.3e-2, as parry's cast hits 2.3e-4 late.

The review of 21 Dec timed the scenes apart, in a scratch example of its own: in 3D, where the
shapes overlap now, a game's own ball's `cast` against a box took 15 times its time on 0.7.29,
116 µs, and on a hit from outside 1.8 times.

## Where it goes

- In a scratch copy with `Form::can_curve` false, 3D's own ball takes 1,242 ns a `cast`, as on
  0.7.29, and the own box 644. So the steps are all of it, and a game's own polytope, which
  they only find flat, pays 1.8 times for them (the review of 21 Dec, in its own scenes).
- With `OUT_STEPS` at 0, 3D's `cast` of shapes that overlap now takes 13.8 µs: `out_along`'s
  steps are 102 of its 116 µs. Each way out it tries is an `exit_along`, which works out the
  whole contact: `align` for the normal, and `face`, `by_shapes` and `refresh` for the point.
  `out_along` keeps the point only of the best way out, so the point of every other try is
  thrown away. Worked out only for the way out it keeps, in a scratch copy, 3D's `cast` of a
  game's own ball took 0.89 to 0.97 times as long in `own3d`: each try's time is its normal, by
  `align`, and its ray cast.
- In 3D, `out_along` took 17 to 44 tries of a way out, each a ray cast and `align`, as it
  stopped only once the normal where `a` leaves turned from the way out by a few roundings of a
  unit vector, which that normal's own rounding seldom let it reach: two of a game's own balls
  ended on a step that found nothing better, after 2 probes and up to 16 halved tries, at a turn
  of 1e-6 to 1e-4. Stopped at 1e-4 now, it takes 3.1 to 3.7 tries for a ball against a box, and
  11 for two balls. Each step probes once along each way across, a try each, for Newton's method.
- Where the shapes overlap, `cast` took 32 times `penetrates`' time, before `out_along` stopped at
  1e-4. Measured against the built-in ball's exact way out, `cast`'s goes out within 2.4e-7 of the
  true depth, and `penetrates`', EPA's, within 3.2e-5. Their directions still differ by up to
  2.8e-2 rad, so that is where two ways out nearly tie, as at an edge.

## What to do

1. Bring their time down within what the suites hold them to at 1000 times the cases. Leads:
   stop the steps once `align`'s first probes find the set flat, as a polytope's always is, for
   a game's own box's 1.9 to 2.1 times; fewer tries in `out_along`, as by a Jacobian updated
   from each step taken, where each step now probes twice; and the point only for the way out
   that `out_along` keeps, a tenth of each try at most. A hit from outside takes 1.8 times its
   time on 0.7.29, by `align` and the point in `Reached::hit` (the review of 21 Dec).
2. If the steps can't keep both suites passing at 1000 times the cases in much less time, ask
   the owner, in the decision format, how exact a game's own curved shape has to be against
   its speed. `penetrates` already stops at EPA's tolerance.
