[← Backlog](../BACKLOG.md)

# Seventh review: the API, and what the pull requests since #109 chose

The seventh of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
sixth was #109. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`.

## The public API, in both crates

- What 0.7.4 to 0.7.7 added: every public item's docs (#110), `Shape3d` (#115) and `Poly3d`
  (#117). Whether 2D and 3D still have the same API but for what only one of them has.
- `Poly2d` and `Poly3d`: 2D's takes its corners in order, convex, and a game reads them, or
  changes them, as the public field `points`, where 3D's takes any points, and gives its
  vertices by `vertices()`. Whether 2D should take any points too, and keep them behind a method,
  for 0.8.0, and whether a game drawing a polyhedron needs its faces.
- `Shape2d` and `Shape3d` have no polygon or polyhedron, as they are `Copy`: whether a game with
  both in one enum writes more than it should.

## What the pull requests since #109 chose, against what came of it

- #111: the one `compile_error!` with neither glam nor bevy, and whether `features.yml` still
  checks it.
- #113: 2D's `move_and_slide` stops a slide that turns the move back, as 3D's does.
- #115: the basic pairs in a `Shape3d` take 0.96 to 1.5 times their own types' time, and the
  other pairs go out of line: whether that holds.
- #117: the randomized suite took 3D's tests on one thread from 42 s to 166 s, and CI's macOS
  tests from 1m28s to 5m01s, against 2m16s to 2m35s on Linux: whether macOS's holds on later
  runs, and whether the ground truth's sweeps should be cheaper.
- The Benchmarks and Design notes in `CLAUDE.md`, and the timings under Later: measurements that
  no longer hold.
