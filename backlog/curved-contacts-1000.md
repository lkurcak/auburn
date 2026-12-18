[← Backlog](../BACKLOG.md)

# A game's own curved shapes' `cast` at 1000 times the cases

The thirteenth review ran both randomized suites whole at 1000 times the cases, the first time
since a game's own ball and capsule, `Round` and `Pill`, came into them (#183): 19 of about 33.6
million of 3D's casts were wrong, and 1 of about 37.8 million of 2D's, the normal or the point
where the shapes touch. The fix of its cases (see `CLAUDE.md`, Contacts at a curve) took 2D's to
none and 3D's to 6, all of them the review's and against a polyhedron, at an edge of it or near
one. Every other test passes at 1000 times.

The cases are in [`curved-contacts-1000/cases3d.txt`](curved-contacts-1000/cases3d.txt), as the
suite prints them. To run them again, in about 11 minutes on the runner's 16 CPUs:
`AUBURN_RANDOMIZED_SCALE=1000 cargo test --profile randomized --all-features -p auburn3d --test randomized -- cast::own`.

| test | pair | wrong | at time 0 | how |
|---|---|---:|---:|---|
| 3D `own_transform3d_far` | `Round`–`Poly3d` | 3 | 2 | the point 3.6e-2 to 4.3e-2 off |
| 3D `own_transform3d_huge` | `Round`–`Poly3d` | 1 | 0 | the point 26 off, and the plane across the normal 5.9e-3 into them |
| 3D `own_transform3d_tiny` | `Round`–`Poly3d` | 1 | 0 | the point 3.3e-7 off |
| | `Pill`–`Poly3d` | 1 | 0 | the normal: the plane 5.0e-7 into them |

The first far one is `a_round_goes_out_past_a_slanted_edge_from_far_away` in
`tests/regressions.rs`, ignored for this item: along each of two ways across the normal, the
support point jumped across a triangle's face, so `align` took the set as flat both ways, where the
point was past the face's slanted edge, on the curve beyond, and the normal 1e-2 rad off.

- Tried: where `align` takes the set as flat both ways but the face misses the cores' point by more
  than the slack, align again from the normal tilted toward it by `MAX_TILT`, kept where it misses
  less. It takes four of the six, that one too, but put nine `Round`–`Poly3d` casts at rest wrong:
  there the shapes touch at an edge, `align` found the same flat way twice, across the edge, where
  the second should have been along it, and the face of two flat ways missed by 0.79. Realigned, a
  right normal went 4e-4 rad onto the face beside. Breaking `align`'s loop where the second flat
  way is the first's, within a cosine of 0.9, took four of the nine back and lost another case. By
  1e-4 or 2.5e-3 in place of `MAX_TILT`, a case stayed wrong.
- So what to look at first: how `align` tells two flat ways from one, at an edge of a polyhedron
  slanted across both of the ways it probes, which a test of whether the set is flat along the edge
  itself, the face's own, would tell.
- `MAX_TILT` is a wash: with `refresh` held to `TILT`, 2D's `cast` tests passed at 1000 times and
  3D's got one more case wrong, before the fix. A fix that takes these cases can take it out, if
  the suites agree.
