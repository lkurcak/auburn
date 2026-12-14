[← Backlog](../BACKLOG.md)

# Eleventh review: the API, and what the pull requests since #156 chose

The eleventh of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
tenth was #156. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`.

## The public API, in both crates

- Whether 0.7.20 to 0.7.23 added or changed a public item, by rustdoc's JSON with every feature,
  as the tenth review checked 0.7.15 to 0.7.19. #165 added a hidden constant, `Shape::CAPSULE`,
  sealed as the others are. What waits for the next release that breaks the API: `Poly2d` taking
  any points and giving its vertices by `vertices()` (seventh review), and glam 0.33 (fifth
  review). Whether 0.8.0 is due, and what else should go out with it: names, two ways to do one
  thing, what nothing uses.

## What the pull requests since #156 chose, against what came of it

- #157 and #163: a capsule at rest against a turned box touches it at the box's point nearest its
  segment, and its `collides` and `penetrates` take their distance by a formula, with near ties
  on a cold path, which 1 in 300,000 of 3D's suite's cases took. Whether the ties' tolerance, a
  rounding of the distance times the shapes' size, still holds at 1000 times the cases.
- #159 and #162: a capsule's cast against a polyhedron beside an edge, at a sliver, and from far
  away, each by a tolerance of its own: whether they could be one, and whether a randomized suite
  should draw casts from far away, which only `tests/polyhedra.rs` and `tests/capsules.rs` try.
- #161 and #165: a 3D capsule's casts against a box, a segment or a capsule turned another way
  sweep its segment, as #134's against a polyhedron sweep its core. Whether the three sweeps share
  what they could: each has its own quadratic four or eight lanes at a time, its own start where
  the path enters, and its own ties by `furthest_apart`. Whether 2D's capsule against a shape
  turned another way, which still casts through support functions (Later), should take one too.
- #165's `segments_way_out`, forced inline into `capsules::way_out` once the sweep called it too,
  and #163's `Turned::way_out`, inlined into the queries: whether a capsule's `collides` and
  `penetrates` still take their time.
- The Benchmarks and Design notes in `CLAUDE.md`, and the timings under Later: measurements that
  no longer hold.
