[← Backlog](../BACKLOG.md)

# Tenth review: the API, and what the pull requests since #145 chose

The tenth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
ninth was #145. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`.

## The public API, in both crates

- Whether 0.7.16 to 0.7.19 added or changed a public item, by rustdoc's JSON with every feature,
  as the ninth review checked 0.7.11 to 0.7.15. What waits for the next release that breaks the
  API: `Poly2d` taking any points and giving its vertices by `vertices()` (seventh review), and
  glam 0.33 (fifth review). Whether 0.8.0 is due, and what else should go out with it: names, two
  ways to do one thing, what nothing uses.

## What the pull requests since #145 chose, against what came of it

- #146 and #148: a polyhedron's and two polygons' contact point, where the features that face
  each other miss, by GJK, out of line and cold. Whether GJK still never runs on the benchmarks'
  pairs, and whether 3D's randomized suite passes at 100 times the cases, and 2D's `cast` tests at
  1000, as they did then.
- #150 and #151: the platformer's wall slide and one-way platforms, which needed nothing more of
  the base layer. Whether anything the platformer writes there is what every game would write,
  and belongs in auburn.
- #152: a 2D capsule's casts inlined, behind `can_have_capsule`. What is left of the gap at
  `Vec2` (Later), and whether a capsule in a `Shape2d` or a game's enum should take that path too,
  with a copy out of line for the other pairs, as `collides_others` is.
- #154: the ray cast keeps the new point it finds from where it stands. Whether 3D's suite at
  1000 times the cases still finds a cast that stalls, and whether `settle`, the GJK distance
  that a rounded hit's normal and the contact points of #146 and #148 take, should keep its new
  point too.
- The Benchmarks and Design notes in `CLAUDE.md`, and the timings under Later: measurements that
  no longer hold.
