# Performance

The benchmarks (`cargo bench -p auburn-benches`) cover points, balls and boxes only: time
a change here with a benchmark of the pair it speeds up.

- Poly2d casts under a rotation or a scale collect the polygon's turned vertices into a `Vec`
  on every call. Under a translation alone they don't.
- Through the ray cast, `toi` and `cast` still look for the exit, though Design has a query
  compute only what it answers: `sweep` casts from both sides, over all of time, as the casts
  before #49 needed, and `toi` drops the exit. A hit from outside needs the entry alone. The
  exit, or an overlap test, is needed only when the entry is in the past, to tell shapes that
  overlap now from shapes left behind. That is a 2D ball against a polygon, and any shape
  without a formula, as a ball under an uneven scale or a shape of the game's own (API review,
  #57).
- In #32, two casts were slower than the hand-written casts it replaced: Box2d–Poly2d (1.2×)
  and two Box2d at different angles (1.35×). Those casts are gone, so the ratios can't be
  measured again. Two turned boxes have come down since, from 44 ns to 39 for `toi` (#43,
  #46), and take 84 for `cast`.
- 3D GJK under `Transform3d` takes about 7 times as long as at `Vec3`: `collides` for a point
  and a ball took 146 ns against 21 before it had a formula (benchmarks under load, 28 Nov
  2026). Each support call turns the direction and the point by the quaternion. Since #67, only
  shapes without a formula go through it.
- 3D EPA looks for the closest face by scanning every face, removed ones too; a heap would
  do. Balls take 20 to 60 iterations to converge, and 2.6% of the randomized cases stopped at
  the cap of 64. Built-in balls no longer go through it, only those under an uneven scale or
  against a shape of the game's own.
- 2D EPA scans every edge too. Nearly concentric balls (centres less than about 1% of the
  radii apart) use most or all of its 64 iterations: a near-circle is refined evenly, so
  the closest edge never gets within the tolerance, though the answer is right to about
  1e-6. As in 3D, only balls under an uneven scale or against a shape of the game's own get
  there: treating such a shape as its core plus a radius, as the casts do, would make them
  exact in a step.
- 3D boxes turned different ways (#67): `cast` takes twice `toi`'s time, 142 ns against 68, as
  the contact point works out the pair of boxes in `b`'s frame again, and for boxes that
  overlap now, so does the way out. The slabs take a division each, fifteen. Done three axes at
  a time, as `collides` works out the spans, the speeds along the axes took `toi` from 82 ns to
  68. Keeping the entry's axis as a number rather than a vector didn't help, nor did tests
  without an early exit, for `collides` (50.8 ns against 47.7) or the casts (82 against 68, at a
  load of 8).
