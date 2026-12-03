# Third review: the API, and what #69 to #77 chose

The third of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests, and the
one before a release that breaks the API: #73 moved the public types' paths, which go out in
0.6.0. The second was #68. It changes no code: its findings go into `BACKLOG.md`, and what it
settles under Design in `CLAUDE.md`.

## The public API, in both crates

- What #73's paths and the segments and capsules of #74 to #77 add up to before 0.6.0: names,
  constructors, docs and the preludes, and whether 2D and 3D still have the same names for the
  same things, as `Segment`, `Capsule` and `Shape2d`'s variants, with no `Shape3d` in 3D.
- What nothing uses, and two ways to do one thing.

## What the pull requests since #68 chose, against what came of it

- #70 and #71: the benchmarks' order, and branching only where most pairs go one way: the
  numbers in the Later items on the basic pairs.
- #72: 2D's turned boxes by a test of their own, inlined, where 3D's is out of line.
- #74 and #75: the segments' formulas, and where rounding put two flat slabs apart.
- #76 and #77: the capsules. Where each query tests for them moved the basic pairs' code, and so
  did the inline attribute of a function that the basic pairs never call (#77): whether a
  structure that keeps their code as it is by construction would serve better than diffing the
  loops after each change.
- The Benchmarks and Design notes in `CLAUDE.md`: measurements that no longer hold.
