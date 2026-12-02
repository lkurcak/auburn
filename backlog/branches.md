# Branches the formula doesn't take

From #70, which draws the benchmarks' pairs in an order the branch predictor can't learn. A
branch on the pairs now costs what it would in a game, and auburn is slower than the formula
where it branches more. Times in ns (2 Dec 2026, at a load of 1.2 to 3), and the conditional
jumps in each loop, auburn's and the formula's, rare paths and the loop's own included:

| query | auburn | formula | jumps |
|---|---:|---:|---:|
| 2D point–box `penetrates` at `Vec2` | 7.51 | 3.59 | 10 / 5 |
| 2D point–box `penetrates` under `Transform2d` | 10.55 | 4.35 | 9 / 5 |
| 3D point–box `penetrates` at `Vec3` | 7.58 | 2.25 | 11 / 7 |
| 3D point–box `penetrates` under `Transform3d` | 12.83 | 5.93 | 13 / 7 |
| 3D box–box `penetrates` at `Vec3` | 15.87 | 8.23 | 9 / 6 |
| 2D box–box `penetrates` at `Vec2` | 11.70 | 9.96 | 6 / 5 |
| 3D point–ball `toi_and_exit` at `Vec3` | 11.98 | 5.39 | 15 / 6 |
| 3D point–ball `toi_and_exit` under `Transform3d` | 12.18 | 6.03 | 15 / 6 |
| 2D ball–ball `toi_and_exit` at `Vec2` | 15.19 | 12.20 | 15 / 6 |
| 2D ball–ball `toi_and_exit` under `Transform2d` | 16.60 | 12.10 | 15 / 6 |

- `penetrates` of a point against a box, and of two boxes turned the same way: `overlaps` tests
  `in_aabb`, `p.abs().cmple(half).all()`, and LLVM splits the `all()` into a branch per axis
  once the way out follows it. The formula works out the depths once and branches on the least.
  In 3D box–box at `Vec3`, auburn branches three times on the overlap and three times on the
  face, where the formula branches once and twice (`aabb::push` in `benches/formula3d.rs`).
  Test the least depth, which the way out needs anyway, in 2D and 3D.
- `toi_and_exit` of a point or a ball against a ball: `chord_times` returns early for a point
  outside that moves away (`!inside && !nearer`), and the formula's `toi_and_exit` has no such
  branch: it works out the chord and tests whether its far end is ahead. The early return took
  3D point–ball `toi` from 5.3 ns to 3.1 with the pairs in turn (`CLAUDE.md`, Benchmarks), where
  the predictor had learned it. Check `toi` and `cast` without it too: the formula's `toi`
  returns early as auburn's does, and takes about its time.
- Where a change makes auburn faster than the formula, keep it: the formula is what a game
  would write, not a bound. Other choices made on times with the pairs in turn, such as the
  rare paths inlined and the early returns in `CLAUDE.md`'s notes, may not hold either: check
  them where a loop above is changed.
