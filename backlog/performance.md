[← Backlog](../BACKLOG.md)

# Performance

The benchmarks (`cargo bench -p auburn-benches`) cover the basic pairs, since #85 the pairs a
game has most of segments and capsules, whose casts against a shape turned another way go through
support functions, but a 3D capsule's against a box ([turned capsules](turned-capsules.md)), and
since #120 a polyhedron's, which all did until its separating axis test
(#121), and a ball's and a capsule's casts until a sweep of their own (#134), and two rocks still
do. Time a change here to any
other pair, as a polygon's or a shape of the game's own, with a benchmark of the pair it speeds
up.

- Poly2d casts under a rotation or a scale collect the polygon's turned vertices into a `Vec`
  on every call. Under a translation alone they don't.
- In a move, a box's casts against a segment turned another way go through the support
  functions, though the sweep of a capsule's segment against a box takes the pair, rounded by the
  skin (#163): its normal is the way between the nearest points, as long as the radius, here the
  skin, 1/256 of the box's size, and rounding turned it by 4e-5 rad for a box falling onto a
  segment's side, where GJK's is exact. An edge's normal along the cross product of the edge and
  the segment, as the way out has it, would leave an end's and a corner's, which have no such
  formula. No game of the owner's moves a box among turned segments.
- A capsule's `move_and_slide` on one upright tile (`slide3d`) takes 1.04 to 1.07 times its time
  before #163, by the start's branch to the way out of a turned box, which it never takes: about
  5 ns a move, and nothing on 4 and 16 tiles. Computing the capsule's segment through the box's
  rotation, so that nothing of the branch is the same for every obstacle, made it worse.
- Through the ray cast, `toi` and `cast` still look for the exit, though Design has a query
  compute only what it answers: `sweep` casts from both sides, over all of time, as the casts
  before #49 needed, and `toi` drops the exit. A hit from outside needs the entry alone. The
  exit, or an overlap test, is needed only when the entry is in the past, to tell shapes that
  overlap now from shapes left behind. That is a 2D ball against a polygon, and any shape
  without a formula, as a ball under an uneven scale or a shape of the game's own (API review,
  #57). In `polyhedra3d` (#120), two rocks' `toi` takes as long as their `toi_and_exit`, 1.48 µs
  at `Vec3` (#154), 3.0 times parry's 0.50: since #121, the other flat shapes' pairs with a polyhedron
  take the separating axis test, but for two of more than about 7 vertices each.
- Two polyhedra of more than about 7 vertices each, as two rocks, go through the support
  functions: the separating axis test takes every pair of an edge direction of each, about 2200
  for two rocks, tests whether their arcs cross on the sphere of directions, as about 80 do, and
  takes each of those across every vertex, and two rocks took 1.2 to 6.6 µs in it, to the support
  functions' 0.17 to 2.4 (#121). The pairs whose arcs cross could be found without testing every
  one, as by walking the arcs of one shape's edges across the other's faces' regions.
- A capsule's `collides` against a rock takes 215 ns at `Vec3`, where GJK's test of whether they
  overlap took 170 before #123: it takes the separating axis test of the capsule's segment, which
  `penetrates` takes too, so that the two agree, and GJK's distance where the segment is outside.
  It takes the rock's faces first, and the segment crossed with its edges only where every face's
  slab holds the segment: with those axes first, it took 332 ns.
- In #32, Box2d–Poly2d casts took 1.2 times as long as the hand-written ones they replaced,
  which are gone. Two 2D boxes turned different ways have a test of their own since #72.
- Two 2D boxes turned different ways (#72): `cast` takes 2.2 times `toi`'s time, 34.7 ns
  against 16.1 (#84), much of it the contact point, which works out the pair in `b`'s frame
  again: left out, `cast` took 28.5 ns, where it took 45 with it, before the far corners went
  branch-free.
- 3D GJK under `Transform3d` takes about 7 times as long as at `Vec3`: `collides` for a point
  and a ball took 146 ns against 21 before it had a formula (benchmarks under load, 28 Nov
  2026). Each support call turns the direction and the point by the quaternion. Since #67, only
  shapes without a formula go through it.
- `settle`, the GJK distance, looks at every face of its simplex after each new point, as the
  ray cast did before #154. Looking only at the new point's faces, as the ray cast does, took a
  3D capsule's `collides` and `penetrates` against a turned box 320 ns, to 340, and a ball's and
  a capsule's against a polyhedron 0.96 to 0.99 times their time, and moved no other benchmark
  by more than 1.3% (tenth review). But where rounding takes it back to the face across from the
  new point, as in 1 to 2% of its calls in 3D's suite, that face is the nearer, by up to 7.8e-4 of
  the distance and 6.9e-4 rad, and it stops there with its answer: so it would go back to the
  simplex it had where none of the new faces is nearer, which the test that stops it finds out
  anyway.
- 3D EPA looks for the closest face by scanning every face, removed ones too; a heap would
  do. Balls take 20 to 60 iterations to converge, and 2.6% of the randomized cases stopped at
  the cap of 64. Built-in balls no longer go through it, only those under an uneven scale or
  against a shape of the game's own.
- 2D EPA scans every edge too. Nearly concentric balls (centers less than about 1% of the
  radii apart) use most or all of its 64 iterations: a near-circle is refined evenly, so
  the closest edge never gets within the tolerance, though the answer is right to about
  1e-6. As in 3D, only balls under an uneven scale or against a shape of the game's own get
  there: treating such a shape as its core plus a radius, as the casts do, would make them
  exact in a step.
- 3D boxes turned different ways (#67): `cast` takes 1.6 times `toi`'s time, 221 ns against 139
  (#70), as the contact point works out the pair of boxes in `b`'s frame again, and for boxes
  that overlap now, so does the way out. The slabs take a division each, fifteen. With the
  pairs in turn, done three axes at a time, as `collides` works out the spans, the speeds along
  the axes took `toi` from 82 ns to 68. Keeping the entry's axis as a number rather than a
  vector didn't help, nor did tests without an early exit, for `collides` (50.8 ns against
  47.7) or the casts (82 against 68, at a load of 8), but that was with the pairs in turn,
  which the branch predictor learned: at random, since #70, each axis's early exit is a branch
  on the pairs. Inlined since #83, the test takes 32.7 ns in `collides`, from 35.6, and `cast`
  219, from 231: unlike 2D's (#72), the call cost little of it.
