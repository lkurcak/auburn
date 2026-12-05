[← Backlog](../BACKLOG.md)

# Sixth review: the API, and what the pull requests since #99 chose

The sixth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
fifth was #99. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`.

## The public API, in both crates

- What 0.7.3 added: `move_and_collide`, in 2D and 3D (#100). Whether 2D and 3D still have the
  same API but for what only one of them has, and whether it and `move_and_slide` are two ways to
  do one thing.
- What a game writes around them: whether the city's walker now stands at the edge of a ledge by
  `move_and_collide`, without keeping twice the skin clear, and what it still works out by hand.
- glam 0.33, under Later: auburn's own glam is 0.32, where bevy 0.20 takes 0.33, and the
  randomized suites' ground truth is in 0.33's vectors since #107. Whether the next release that
  breaks the API should take it.

## What the pull requests since #99 chose, against what came of it

- #100: `move_and_collide` stops back along `vel`, and `move_and_slide` keeps `out_of` and
  `first_hit` written out, as calls made it 3% larger or smaller and 3D's random scenes 7%
  slower: whether that still holds.
- #102: the randomized suites' scaled runs by `--profile randomized`, and whether the Tests
  note's build times and memory still hold.
- #104: one GJK cap per crate, and 2D's turned boxes on the polygons' tolerance.
- #106: `diff-loops.py` numbering blocks in order, and whether it still finds every benchmark's
  loop.
- #107 and #108: the feature sets each crate is built and tested in, by forge's CI and by
  `features.yml`, and whether anything else a game builds, as the examples or the docs with
  `bevy`, is left out.
- The Benchmarks and Design notes in `CLAUDE.md`, and the timings under Later: measurements that
  no longer hold.
