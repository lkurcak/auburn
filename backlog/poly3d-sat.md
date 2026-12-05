[← Backlog](../BACKLOG.md)

# A polyhedron's separating axis test

`Poly3d` goes through the support functions, as a game's own shape does (#117): GJK for
`collides`, EPA for `penetrates`, and the ray cast for the casts. 2D's polygons take the
separating axis test, and so do 3D's two boxes turned different ways (#67) and a segment against a
box (#75), whose sweeps are behind a trait of the pair's axes. A polyhedron is a level's ramp or
rock, so what counts is its pairs with what moves against it. This item is its pairs with flat
shapes, a point, a box, a segment and another polyhedron; the next one under Now, with a ball and
a capsule.

## The numbers before (#120)

`polyhedra3d` times a ramp, of 6 vertices and 5 faces, and a rock, of 13 to 20 vertices, 18 on
average, and 31 faces, against a point, a ball, a box and an upright capsule, and two of a kind,
next to parry's `ConvexPolyhedron`. auburn / parry, in ns, at a load of 2.5 to 2.9:

| pair | `collides` | `penetrates` | `toi` | `cast` | `toi_and_exit` |
|---|---|---|---|---|---|
| point–ramp, `Vec3` | 51 / 127 | 57 / 143 | 393 / 145 | 420 / 151 | 390 / 178 |
| ball–ramp, `Vec3` | 127 / 146 | 823 / 221 | 804 / 1950 | 1034 / 1955 | 806 / 2761 |
| box–ramp, `Vec3` | 135 / 270 | 221 / 499 | 1358 / 686 | 1963 / 692 | 1379 / 908 |
| capsule–ramp, `Vec3` | 176 / 340 | 1166 / 2043 | 1125 / 2669 | 1601 / 2711 | 1129 / 3938 |
| ramp–ramp, `Vec3` | 145 / 285 | 230 / 481 | 1415 / 709 | 2063 / 702 | 1408 / 902 |
| point–rock, `Vec3` | 85 / 143 | 92 / 162 | 422 / 155 | 459 / 160 | 431 / 178 |
| ball–rock, `Vec3` | 127 / 163 | 716 / 268 | 757 / 1485 | 980 / 1480 | 748 / 2206 |
| box–rock, `Vec3` | 150 / 258 | 384 / 582 | 2438 / 810 | 3526 / 790 | 2446 / 1099 |
| capsule–rock, `Vec3` | 167 / 293 | 1128 / 1733 | 1302 / 2480 | 1838 / 2350 | 1279 / 3512 |
| rock–rock, `Vec3` | 166 / 213 | 280 / 340 | 1918 / 501 | 2434 / 501 | 1931 / 693 |
| point–ramp, `Transform3d` | 177 / 136 | 185 / 159 | 615 / 152 | 680 / 158 | 621 / 192 |
| ball–ramp, `Transform3d` | 332 / 154 | 1131 / 243 | 1195 / 1834 | 1592 / 1804 | 1184 / 2708 |
| box–ramp, `Transform3d` | 357 / 290 | 667 / 795 | 2630 / 1043 | 4318 / 1049 | 2627 / 1407 |
| capsule–ramp, `Transform3d` | 429 / 339 | 1872 / 2215 | 1614 / 2846 | 2566 / 2788 | 1628 / 4236 |
| ramp–ramp, `Transform3d` | 355 / 285 | 608 / 646 | 2823 / 898 | 4530 / 899 | 2805 / 1217 |
| point–rock, `Transform3d` | 185 / 147 | 191 / 166 | 588 / 163 | 652 / 167 | 587 / 189 |
| ball–rock, `Transform3d` | 269 / 163 | 1022 / 270 | 1036 / 1517 | 1364 / 1527 | 1041 / 2257 |
| box–rock, `Transform3d` | 311 / 263 | 607 / 659 | 2930 / 898 | 4398 / 911 | 2929 / 1245 |
| capsule–rock, `Transform3d` | 369 / 296 | 1496 / 1616 | 1644 / 2255 | 2367 / 2222 | 1619 / 3345 |
| rock–rock, `Transform3d` | 284 / 220 | 473 / 423 | 2537 / 614 | 3511 / 615 | 2543 / 854 |

- `collides` takes 0.4 to 0.9 times parry's time at `Vec3`, and 1.2 to 2.2 times turned.
- The casts of a point, a box and a polyhedron go through the ray cast: `toi` takes 2.0 to 4.1
  times parry's time, and `cast` 2.8 to 5.7. `toi` takes as long as `toi_and_exit`, as it sweeps
  from both sides, over all of time ([Performance](performance.md)). Those of a ball and a
  capsule, which go as a point and a segment rounded by the radius, take 0.3 to 1.1 times
  parry's.
- A ball's `penetrates` takes 2.7 to 4.7 times parry's, 823 ns to 221 against a ramp at `Vec3`,
  and the other shapes' 0.4 to 1.2 times.
- auburn's casts match the randomized suite's truth, in `f64`, on every pair of every kind, the
  time within 1.5e-5 and the normal within 5e-5. parry's are off by up to 5e-4 of time, and 0.05
  of normal, for a ball and a capsule, and two ramps at `Vec3`, whose faces are parallel, touch
  1.2e-3 early, in pair 765 (`benches/README.md`).

## What to do

- The axes are its faces' normals, each plane once, and its edges' directions, each line once.
  `Poly3d` can keep them beside its vertices: the hull knows its triangles, but those in one plane
  have to merge into a face, as a box's corners make 12 triangles and 6 faces.
- Against a point, a box, a segment and another polyhedron, `collides`, `penetrates` and the
  casts can take the sweeps that two turned boxes take, in `b`'s frame.
- The test's work grows with the product of the two shapes' edges, each axis with the span of
  every vertex: a box and the ramp have 3 and 4 directions of edges, 9 cross products that aren't
  zero, a box and a rock 3 and about 47, 141, and two rocks about 2200. So it pays for a ramp,
  and can't for two rocks, whose `collides` takes 166 ns through GJK at `Vec3`. Only the pairs of
  edges whose arcs cross on the Gauss map, from one of the edge's faces' normals to the other's,
  are faces of the set of the moves that put one shape onto the other (Gregorius, "The
  Separating Axis Test between Convex Polyhedra", GDC 2013), a test of a few products a pair:
  the others needn't be tested. Time it on both, and keep the support functions above the size
  where they are faster, if there is one. On a rock, the casts' gap to parry is the ray cast's:
  sweeping only forward would at most halve their time, which would leave two rocks' `toi` twice
  parry's.
- The randomized suite checks every pair already, at 20 times the cases, by a ground truth that
  takes the separating axis test. Its polyhedra are in general position, so each face is a
  triangle: some with faces of more vertices, as a box's corners have, would check that faces in
  one plane merge. The truth's hull, by brute force, doesn't take those as it is: it keeps a
  triangle as a face only if every other point is strictly behind its plane, and rounding puts
  the fourth corner of a face a hair beyond, so it left out faces of `polyhedra3d`'s ramps, and
  had casts 1.07 off where auburn and parry agreed. With every other point behind or within
  1e-9 of the scene's size of it, it took them, and auburn matched it within 1.5e-5.

## Where it stands (5 Dec 2026, branch `feat/poly3d-sat`)

- The test is in `interactions/polyhedra.rs`, and the hull's faces and edges in `poly3d.rs`. The
  randomized suite passes at scale 1 with a quarter of its polyhedra faceted (`faceted` in
  `sample.rs`, prisms and wedges), and the truth's hull takes points within 1e-9 of a plane.
- At scale 20, two Poly3d–Ball casts fail on faceted prisms, a pair that never takes the test.
  auburn's depth and the truth's agree (0.5218). The check's `contact_error` shifts `a` by
  `n * depth`, with `n = (-0.0, -0.0, 1.0)`. Shifted by `(0, 0, 0.5218)`, the point is on `a`;
  by `(-0.0, -0.0, 0.5218)`, it is 0.077 outside it. So `Geometry::shifted` or
  `Polyhedron::nearest` of the truth reads a signed zero differently: look there first.
- Size study, random hulls of 5 to 20 points under `Transform3d` (ns, test / support functions):
  box against one pays at every size for `penetrates` and the casts, and `collides` only up to
  about 10 vertices. Two pay only up to about 6 vertices each, and lose from 8 up. So `pays`
  should take two polyhedra only when the product of their edge directions is small (the
  ramp's 4 × 4 = 16 pays), and maybe leave `collides` to GJK above that.
- Left: thresholds in `pays` and the `Poly3d` docs; the scale-20 run; `diff-loops.py`; timings
  against `main`'s baseline (worktree in the scratchpad, at `target-main`), for the PR; docs in
  `sealed.rs`, `benches/README.md` and a Design entry in `CLAUDE.md`.
