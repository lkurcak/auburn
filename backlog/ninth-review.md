[← Backlog](../BACKLOG.md)

# Ninth review: the API, and what the pull requests since #133 chose

The ninth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
eighth was #133. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`.

## The public API, in both crates

- Whether 0.7.12 to 0.7.15 added or changed a public item, by rustdoc's JSON with every feature,
  as the eighth review checked 0.7.8 to 0.7.11. What waits for the next release that breaks the
  API: `Poly2d` taking any points and giving its vertices by `vertices()` (seventh review), and
  glam 0.33 (fifth review). Whether 0.8.0 is due, and what else should go out with it: names, two
  ways to do one thing, what nothing uses.

## What the pull requests since #133 chose, against what came of it

- #134: a ball's and a capsule's casts against a polyhedron sweep the core across the faces'
  slabs, and onto the edges and corners. Whether its timings hold, and the three cases under
  Later that 3D's randomized suite fails at 100 times the cases, on `main` too: whether any is
  #134's own.
- #136: `move_and_slide` finds a hit beside a box's edge only where nothing else is hit sooner.
  A box on one tile took 86 ns, to 81 (Later): whether it still does, and how often the city's
  walker takes the pass beside the edges.
- #138: the benchmarks' formula of a 3D ball's casts against a box, and of an upright capsule's
  against a box or a segment: whether it is still the formula a game would write.
- #139: a 3D capsule's casts inlined, and `rounded_edges_touch` and `rounded_edges_exit` with
  them. A capsule's box no longer reaches them since #141: whether inlining them still pays for
  a ball's casts against a box, and two turned boxes' `toi` under `Transform3d`, which took 137 ns
  to 133.
- #141: a point or a ball against a 3D capsule by the capsule's own formula, with the slab test
  first, and whether it is a capsule set by each arm of `RoundedPair`'s match. What is left of the
  gap (Later), and whether a capsule against a segment along its axis, which keeps the formula of
  a ball against a box, is worth its own.
- The Benchmarks and Design notes in `CLAUDE.md`, and the timings under Later: measurements that
  no longer hold.
