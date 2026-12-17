[← Backlog](../BACKLOG.md)

# Thirteenth review: the API, and what the pull requests since #180 chose

The thirteenth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
twelfth was #180. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`, as rules in a few lines.

## The public API, in both crates

- Whether 0.7.28 and later added or changed a public item, by rustdoc's JSON with every feature,
  as the twelfth review checked 0.7.24 to 0.7.27, and whether 0.8.0 is due.

## What the pull requests since #180 chose, against what came of it

- #181: 2D's `toi_and_exit` hands the span on with no cut. Whether the basic pairs' loops are
  where #181 left them, by `benches/diff-loops.py` against #181's commit.
- #183 to the contacts at a curve: a game's own curved shapes' `cast` now takes `Simplex::align`,
  `face`, `by_shapes`, `refresh` and `out_along`, each with tolerances and probes of its own
  (`PROBE`, `JUMP`, `SIDE_STEPS`, `TILT`, `OUT_STEPS`, `OUT_REACH`). Whether both suites pass whole
  at 1000 times the cases, which pairs and configurations miss there, whether a constant can go,
  and whether two rocks' `cast` still takes as long as on 0.7.28.
- `CLAUDE.md`: how far its Design notes on contacts at a curve have grown, and whether they are
  still rules, not a history of the cases traced.
