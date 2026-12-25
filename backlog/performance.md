[← Backlog](../BACKLOG.md)

# Performance

The benchmarks (`cargo bench -p auburn-benches`) cover the basic pairs, since #85 the pairs a
game has most of segments and capsules, whose casts against a shape turned another way go through
support functions, but a 3D capsule's against a box (#161), a segment or a capsule (#165), and
since #120 a polyhedron's, which all did until its separating axis test
(#121), and a ball's and a capsule's casts until a sweep of their own (#134), and two rocks still
do. `own2d` and `own3d` time a
game's own ball and box, which take GJK, EPA, the ray cast and the steps at a curve. Time a
change here to any other pair, as a polygon's, with a benchmark of the pair it speeds up.

- A game's own shapes' `cast` (`own2d`, `own3d`), since `Simplex::quick` took the steps at a
  curve off most of their contacts: by scene, a hit from outside takes 1.06 to 1.14 times its time
  on 0.7.29 for a game's own ball in 3D, 5.3 µs to 4.9 against a box at `Vec3`, and 1.18 to 1.36
  for its box, 1.05 µs to 0.78, where shapes that overlap now take 0.75 to 1.02. By support
  points, as `own3d` counts them, the ball's hit takes 23.5 to 0.7.29's 16.5, and the box's
  8.3 to 5.5: `quick` asks for the set's face along the normal, 3 points on a box's face, where
  the ray cast's simplex may hold the point already. Where two balls overlap, EPA takes about half
  of their 59 support points, and the cast runs GJK three times, for the entry's ray from inside,
  `nearest_to_origin` and EPA's start. Counts in pull requests before `own3d`'s, as 47 and 17 for
  those two hits, are twice these, as they counted what both shapes were asked.
- A game's own shapes' casts from outside are where auburn is slower than parry, in 3D most: a
  hit's `toi` takes 1.46 to 2.17 times parry's time in `own3d` and its `cast` 1.58 to 2.55, and a
  miss 1.0 to 2.2, where in 2D a hit's take 0.93 to 1.38 and 1.10 to 1.60 (the scenes' first run,
  at a load of 6 to 30). Where the shapes overlap, `cast` takes 0.88 to 1.12 times parry's in 3D,
  but for two balls under a `Transform3d`, 1.6. Most of a hit is the ray cast, 16 to 20 of a
  ball's 23 to 27 support points in 3D: how many parry's takes would say whether auburn's needs
  fewer points or less work for each.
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
- Two polyhedra of more than about 7 vertices each, as two rocks, go through the support
  functions: the separating axis test takes every pair of an edge direction of each, about 2200
  for two rocks, tests whether their arcs cross on the sphere of directions, as about 80 do, and
  takes each of those across every vertex, and two rocks took 1.2 to 6.6 µs in it, to the support
  functions' 0.17 to 2.4 (#121), whose casts take 0.42 to 0.66 of that since they cast the entry
  from now on, from one side. The pairs whose arcs cross could be found without testing every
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
- 3D EPA looks for the closest face by scanning every face, removed ones too. A binary heap in
  its place, the removed faces left in it until they come up, is slower: `own3d`'s `cast` took
  1.08 to 1.19 times as long with one, and `penetrates` 1.20 to 1.33, as the scan is over a few
  hundred floats at most (fifteenth review). Balls take 20 to 60 iterations to converge, and
  2.6% of the randomized cases stopped at the cap of 64. Built-in balls no longer go through
  it, only those under an uneven scale or against a shape of the game's own. A cast's way out
  of a curved pair takes up to 128 since the suites' `deep` tests, which two of a game's own
  balls' `cast` pays 1.06 times its time for under a `Transform3d` in `own3d`, as their
  overlaps come within the tolerance at about 64: with 128 for `penetrates` too, that took 1.09
  times. The scan grows with the square of the steps.
- A looser tolerance than 1e-5 for that way out alone takes the 128 steps' time back, and
  more, as `out_along` brings EPA's normal most of the rest of the way (fifteenth review, in a
  scratch copy that reads it from the environment). At 3e-5, two of a game's own balls' `cast`
  takes 0.91 to 0.92 times as long in `own3d` and a ball's against a box 0.95 to 0.99; at
  1e-4, 0.81 to 0.85 and 0.94 to 0.98. At 1000 times the cases, the suites' tests of a game's
  own shapes answer the same at 3e-5, and at 1e-4 one more is wrong, a `Round`'s cast against
  a polyhedron in `huge`; at 1e-3, 59 are at 100 times. The ways out come nearer the slack,
  though: of `cast::own`'s 171,274 at 20 times the cases, 1 is more than a tenth of the slack
  longer than the shortest at 1e-5, 249 at 3e-5, and 2481 at 1e-4, 49 of them more than three
  tenths, and 250, 407 and 680 turn more than 3e-3 rad from it. The suites hold the normal since,
  by how many of a test's ways out turn more than 1e-2 rad (`TURNED`, in their `check.rs`): so
  compare that count, and count and time `own3d`'s overlaps, before choosing.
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
