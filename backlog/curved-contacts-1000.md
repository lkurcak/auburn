[← Backlog](../BACKLOG.md)

# A game's own curved shapes' `cast` at 1000 times the cases

The thirteenth review ran both randomized suites whole at 1000 times the cases, the first time
since a game's own ball and capsule, `Round` and `Pill`, came into them (#183). Every test passes
but five of 3D's and one of 2D's, all of them `cast` of those shapes. Their times are right: in
every case, the normal or the point where the shapes touch is off. In 3D, 19 of about 33.6 million
casts are wrong, and in 2D, 1 of about 37.8 million. #189 had both suites pass whole at 100 times.

The cases are in [`curved-contacts-1000/cases3d.txt`](curved-contacts-1000/cases3d.txt) and
[`cases2d.txt`](curved-contacts-1000/cases2d.txt), as the suites print them. To run them again,
in about 10 minutes on the runner's 16 CPUs:
`AUBURN_RANDOMIZED_SCALE=1000 cargo test --profile randomized --all-features -p auburn3d --test randomized -- cast::own`.

| test | pair | wrong | at time 0 | how |
|---|---|---:|---:|---|
| 3D `own_transform3d_far` | `Round`–`Box3d` | 2 | 2 | the point 4.0e-2 to 5.9e-2 off |
| | `Round`–`Capsule` | 3 | 2 | the point 3.6e-2 to 4.5e-2 off |
| | `Round`–`Poly3d` | 3 | 2 | the point 3.6e-2 to 4.4e-2 off |
| 3D `own_transform3d_huge` | `Round`–`Poly3d` | 3 | 1 | the point 23 to 26 off, and the normal, the plane across it 6e-3 to 3.1 into them |
| | `Pill`–`Box3d` | 1 | 1 | the normal: the plane across it 50 into them |
| 3D `own_transform3d_tiny` | `Round`–`Poly3d` | 2 | 0 | the point 3.3e-7 and 3.7e-7 off |
| | `Pill`–`Poly3d` | 1 | 0 | the normal: the plane 5.0e-7 into them |
| 3D `own_transform3d` | `Round`–`Poly3d` | 2 | 2 | the point 3.7e-3 and 4.0e-3 off |
| 3D `own_vec3` | `Round`–`Capsule` | 1 | 0 | the point 5.4e-3 off |
| | `Pill`–`Pill` | 1 | 0 | the normal: the plane 2.2e-3 into them |
| 2D `own_transform2d` | `Pill`–`Round` | 1 | 0 | the point 2.3e-3 off |

The shapes are 1 to 6 across, but for `huge`'s, about 1e4, and `tiny`'s, about 1e-4: off by about
1e-2 of their size from far away, and 1e-3 to 3e-3 of it otherwise. From 1e4 away,
`Radii::rounding` is 2.4e-3, so the far ones are 15 to 25 times that.

- 10 of 3D's start where the shapes overlap, moving, and take `out_along`'s way out. The at-rest
  tests sample a game's own shapes only at the base scale and rigid, never from far away or huge,
  and pass.
- `MAX_TILT` is a wash: with `refresh` held to one tilt, `TILT`, 2D's `cast` tests pass at 1000
  times, the case above too, and 3D's get 20 wrong, one more `Round`–`Box3d` from far away. A fix
  that takes these cases can take it out, if the suites agree. Each of `SIDE_STEPS`, `JUMP` and
  `SYMMETRY`, taken out, made a case or more wrong at 100 times, and so did 3D's `OUT_REACH`, where
  2D's at 1000 got the same one case wrong without it as with it (thirteenth review, in a build that
  read the constants from the environment).

What to look at first: the far ones that start in overlap, 6 of the 19, each with the point 4e-2 to
6e-2 off and the normal right: `out_along` finds the way out, and the exit's ray cast the point, by
`Reached::hit`. A fix should take a rule, not a case: #185 to #189 each added a test or a probe for
the cases they traced, and `CLAUDE.md`'s notes on them were cut back to rules in this review.
