# Fourth review: the API, and what the pull requests since #78 chose

The fourth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests, and the
one before 0.7.0, whose breaking changes are queued: `Shape`, `Transformation2d` and
`Transformation3d` are no longer dyn compatible (#82 to #84). The third was #78. It changes no
code: its findings go into `BACKLOG.md`, and what it settles under Design in `CLAUDE.md`.

## The public API, in both crates

- What 0.7.0 breaks, and whether anything else that breaks should go with it: the hidden
  constants `Shape::BASIC`, `Shape::BOX` and `TURNS`, which a game's own shapes and
  transformations see in rustdoc's source, and what a game with shapes of several kinds of its
  own writes, now that `Shape` takes no `dyn`.
- What nothing uses, and two ways to do one thing.

## What the pull requests since #78 chose, against what came of it

- #81 and #85: `diff-loops.py` and the segments' benchmarks, as binaries of their own: whether
  the loops they list moved for the reasons the pull requests gave.
- #82 to #84: the pairs by their shapes' and transformations' types: whether the structure keeps
  the basic pairs' loops as they are by construction, as #86 found it did, and what it costs the
  other pairs.
- #86, and what comes after it before this review: segments' pairs by formulas and selects, with rare paths out of line and cold,
  against the Benchmarks notes' rule that a rare path kept as a call slows the loop.
- The Benchmarks and Design notes in `CLAUDE.md`: measurements that no longer hold.
