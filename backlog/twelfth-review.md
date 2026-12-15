[← Backlog](../BACKLOG.md)

# Twelfth review: the API, and what the pull requests since #167 chose

The twelfth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
eleventh was #167. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`, as rules in a few lines, as the notes have been since they were cut to them.

## The public API, in both crates

- Whether 0.7.24 to 0.7.27 added or changed a public item, by rustdoc's JSON with every feature,
  as the eleventh review checked 0.7.19 to 0.7.23. What waits for the next release that breaks the
  API: `Poly2d` taking any points and giving its vertices by `vertices()`, and glam 0.33. Whether
  0.8.0 is due, and what else should go out with it: names, two ways to do one thing, what nothing
  uses.

## What the pull requests since #167 chose, against what came of it

- #168 and #174: one slack for every pair's casts from far away, 8 roundings of how far it came and
  2e-5 of how far the shapes reach together, and the polyhedron's sweep trying the slabs it crosses
  within the tolerance, by each face's `bend`. Whether both suites' `far` tests pass at 1000 times
  the cases, and whether a curved shape of a game's own, through the support functions, needs the
  term for its support points' rounding that #174 left out.
- #171: `Features::of` compares directions up to 64 and hashes past that, and finds bends pair by
  pair up to 512 faces: whether those limits still fit the hulls' times, beside the Later item on
  each face's reach by `span`.
- #177: one ray for the entry, from now on. Whether 2D's `toi_and_exit` still needs
  `from_span::toi_and_exit` around its span to keep the basic pairs' loops where they are.
- The cut of `CLAUDE.md` to the rules: whether a change since lost a rule the cut dropped (a loop
  that moved, a way tried again), how far `CLAUDE.md` has grown since, and whether Benchmarks, which
  stayed whole, should be cut the same way.
- The Benchmarks notes in `CLAUDE.md`, and the timings under Later: measurements that no longer
  hold.
