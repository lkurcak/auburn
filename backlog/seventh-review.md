[← Backlog](../BACKLOG.md)

# Seventh review: the API, and what the pull requests since #109 chose

The seventh of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
sixth was #109. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`.

## The public API, in both crates

- What 0.7.4 to 0.7.8 added: every public item's docs (#110), `Shape3d` (#115), `Poly3d`
  (#117) and its separating axis test, with a hidden constant, `Shape::POLYHEDRON` (#121).
  Whether 2D and 3D still have the same API but for what only one of them has.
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
- #117: the randomized suite took 3D's tests on one thread from 42 s to 166 s, most of it the
  ground truth's sweeps. CI's macOS test job took 88 to 213 s on the four runs before it, and
  256 to 301 s on the three after, where Linux's and Windows' moved by less than they vary, 105 to
  163 s and 173 to 272 s before: whether that holds, and whether the sweeps should be cheaper.
- #121: one limit of pairs of edge directions for every query, so that a cast at rest agrees
  with `collides`, and `collides` of a box against a rock at `Vec3` takes 248 ns, to GJK's 152:
  whether that agreement is worth it. And 3D's randomized suite at 20 times the cases took 36 s,
  from 26, as the truth finds a point's nearest over every triangle.
- #123: a ball's and a capsule's `collides` against a polyhedron take the test of the core and
  GJK's distance, so that they agree with `penetrates`, which is exact, and capsule–rock
  `collides` at `Vec3` takes 215 ns, to GJK's 170 on its own: whether that holds.
- The Benchmarks and Design notes in `CLAUDE.md`, and the timings under Later: measurements that
  no longer hold.
