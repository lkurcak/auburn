[← Backlog](../BACKLOG.md)

# The way out's steps, by the suites' count of its normals

The suites count the ways out more than 1e-2 rad from the shortest near them (`TURNED`, in each
one's `check.rs`), and hold them to 0.2% of a test's. By that count, and by the support points
that `own2d` and `own3d` print, three things in `out_along` can be simpler or better, and one stays.

At 200 times the cases of `cast::own_transform2d_far` and `own_transform3d_far`, 515,606 ways out
in 2D and 310,012 in 3D, those past 1e-2 rad, and the support points `cast` takes of two of a
game's own balls that overlap under a `Transform3d`, on average and at most, with a switch for
each in a scratch copy:

| | 2D | 3D | support points |
| --- | --- | --- | --- |
| as it is | 381 | 202 | 62.0 (787) |
| no steps | 37,373 | 28,595 | 57.0 (261) |
| 3D's `OUT_STEPS` 6, of 10 | | 206 | 62.0 (787) |
| `OUT_HALVINGS` 4, of 8 | 410 | 211 | 62.4 (968) |
| `quick` in the tries | 345 | 184 | 55.6 (193) |
| `OUT_PROBE` 1e-2, of 3e-3 | 228 | 179 | 62.5 (1190) |
| `quick`, 6 steps and 1e-2 | 223 | 162 | 55.6 (193) |

The steps mend nothing near the origin, where no way out is past 1e-2 rad, with them or without.
It is the rounding of a game's own shape's support function 1e4 from the origin, about 1e-3 for
each point of shapes about 1 in size.

## What to do

- The tries by `Reached::touch`, which asks `quick` first, and the rule and the path for the steps
  alone gone: `hit` is then `touch`'s alone.
- `OUT_STEPS` 6 in 3D, as 2D's, and `OUT_PROBE` gone for `PROBE`, the 1e-2 that `align` tilts by.
- `OUT_HALVINGS` stays 8, as 4 saves nothing and leaves a few more normals off.
