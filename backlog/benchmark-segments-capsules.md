# Segments and capsules in the benchmarks

The benchmarks (`benches/queries2d.rs`, `benches/queries3d.rs`) time points, balls and boxes
only, next to parry and the formula a game would write. Segments (#74, #75) and capsules (#76,
#77) were timed once by hand, with scratch benchmarks that weren't committed, so
`benches/diff-loops.py` can't see their loops, and the items under Later on their speed have
no benchmark to check a change against.

## What to add

- The pairs a game has most: a ray (a point's cast) against a segment, a ball and a box against
  a segment, and a capsule against a box, a segment and a capsule, upright and turned, in 2D and
  3D, at positions and under a transformation that turns.
- A formula for each that has a short one, as for the basic pairs: a ray against a segment, and
  a point against a rounded box for a capsule's pairs turned the same way. The others go next to
  parry alone, as two turned boxes do.
- Each benchmark checks first that the formula and parry agree on every pair (`benches/README.md`).

## Timed by hand

- 2D: a ray's `toi` against a segment takes 17.4 ns, against the formula's 15.8 and parry's
  27.2, and its `cast` 18.8, against 16.1 and 28.3. A box's `toi` takes 64 ns, against parry's
  257, and its `collides` 25, against 120 (#74).
- 3D, turned: a segment's `toi` against a box takes 87 ns, against parry's 525, and against a
  segment 46, against 248 (#75).
- 2D, at `Vec2`: an upright capsule's `toi` against a box takes 18.6 ns, against the formula's
  17.2 and parry's 608, and a ball's against a segment 15.7, against 18.9 and 371 (#76).
- 3D, at `Vec3`: an upright capsule's `toi` against a box takes 20.6 ns, against parry's 1216,
  and turned, a ball's against a segment 63.5, against 1236 (#77).

## Where parry is off

- parry's `penetrates` of two capsules is short where their ends meet, on 3 pairs of 1024 at
  `Vec2`, as of a capsule and a box turned different ways on 4: compare with the formula there.
- In 3D, parry's casts have a capsule touch a segment that it misses by 4e-5, and its
  `toi_and_exit` a ball that overlaps a segment never touch it (#77).
