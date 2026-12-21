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
build in turn on the runner's container, at a load of 1.3 to 2.5, and parry's of one run, with
`main` at c886c74, after #213:

| 3D `cast` | 0.7.29 | `main` | ratio | parry | `main` to parry |
|---|---:|---:|---:|---:|---:|
| `own_ball-box`, `Vec3` | 3,132 | 33,331 | 10.6 | 2,510 | 13.3 |
| `own_ball-box`, `Transform3d` | 3,522 | 39,207 | 11.1 | 2,339 | 16.8 |
| `own_box-box`, `Vec3` | 1,066 | 2,260 | 2.1 | 770 | 2.9 |
| `own_box-box`, `Transform3d` | 2,384 | 4,443 | 1.9 | 1,506 | 3.0 |
| `own_ball-own_ball`, `Vec3` | 3,206 | 31,942 | 10.0 | 2,973 | 10.7 |
| `own_ball-own_ball`, `Transform3d` | 4,687 | 72,369 | 15.4 | 2,736 | 26.5 |
| `own_ball-own_box`, `Vec3` | 3,119 | 28,628 | 9.2 | 2,512 | 11.4 |
| `own_ball-own_box`, `Transform3d` | 3,907 | 44,961 | 11.5 | 2,352 | 19.1 |

| 2D `cast` | 0.7.29 | `main` | ratio | parry | `main` to parry |
|---|---:|---:|---:|---:|---:|
| `own_ball-box`, `Vec2` | 691 | 2,894 | 4.2 | 560 | 5.2 |
| `own_ball-box`, `Transform2d` | 727 | 3,385 | 4.7 | 574 | 5.9 |
| `own_box-box`, `Vec2` | 320 | 628 | 2.0 | 273 | 2.3 |
| `own_box-box`, `Transform2d` | 467 | 881 | 1.9 | 372 | 2.4 |
| `own_ball-own_ball`, `Vec2` | 826 | 9,594 | 11.6 | 822 | 11.7 |
| `own_ball-own_ball`, `Transform2d` | 938 | 11,337 | 12.1 | 837 | 13.5 |
| `own_ball-own_box`, `Vec2` | 665 | 2,858 | 4.3 | 577 | 5.0 |
| `own_ball-own_box`, `Transform2d` | 746 | 3,582 | 4.8 | 576 | 6.2 |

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
- Where the shapes overlap, `cast` now takes 32 times `penetrates`' time. Measured against the
  built-in ball's exact way out, `cast`'s goes out within 2.4e-7 of the true depth, and
  `penetrates`', EPA's, within 3.2e-5. Their directions still differ by up to 2.8e-2 rad, so
  that is where two ways out nearly tie, as at an edge.

## What to do

1. Bring their time down within what the suites hold them to at 1000 times the cases. Leads:
   fewer tries in `out_along`, or a cheaper normal in each, as the point is a tenth of a try at
   most; and stop the steps once `align`'s first probes find the set flat, as a polytope's always
   is. Working out the point only for the way out `out_along` keeps saves that tenth.
2. If the steps can't keep both suites passing at 1000 times the cases in much less time, ask
   the owner, in the decision format, how exact a game's own curved shape has to be against
   its speed. `penetrates` already stops at EPA's tolerance.
