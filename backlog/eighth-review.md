[← Backlog](../BACKLOG.md)

# Eighth review: the API, and what the pull requests since #124 chose

The eighth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
seventh was #124. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`.

## The public API, in both crates

- 0.7.8 to 0.7.11 added no public item. What waits for the next release that breaks the API:
  `Poly2d` taking any points and giving its vertices by `vertices()` (seventh review), and glam
  0.33 (fifth review). Whether 0.8.0 is due, and what else should go out with it: names, two ways
  to do one thing, what nothing uses.

## What the pull requests since #124 chose, against what came of it

- #126: 3D's randomized suite took 44 s of CI's test job on Linux, and 37 to 41 on macOS and
  Windows, from 170 to 204: whether that holds on the runs since.
- #127: the docs' Debug builds, and the Later item on a switch of auburn's own for its forced
  inlining, apart from debug assertions: whether a game of the owner's needs it.
- #130: `slide2d` and `slide3d` check every scene, and allow one of 3D's ball scenes on 16
  tiles, which hits a seam's rounded edge first: whether it still does, against the seam item
  under Later.
- #131: each obstacle's cast is inlined into `move_and_slide`'s loop. Whether its timings hold,
  how much larger each copy of `move_and_slide` got in a game that moves shapes of several types,
  and the 3D ball's and capsule's 21 and 35 ns a tile, to a box's 13 (Later).
- The Benchmarks and Design notes in `CLAUDE.md`, and the timings under Later: measurements that
  no longer hold.
