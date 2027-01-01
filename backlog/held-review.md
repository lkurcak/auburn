[← Backlog](../BACKLOG.md)

# The nineteenth review: the casts' held normals, and what the pull requests since #295 chose

One of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The last was #295, at
0.7.61. It changes no code: its findings go into `BACKLOG.md`, and what it settles into `DESIGN.md`, as rules
in a few lines.

## The public API

- Nothing public came or went from 0.7.61 to 0.7.65, and only `slide`'s docs changed, in both crates:
  `python3 tools/api-diff.py v0.7.61`. What the four releases changed is what the queries answer: whether
  the crates' docs say it, of a move's skin since #298 and of a cast's normal at an edge since #301 and
  #303.
- What the games took of them, by their lock files, and what each wrote around auburn that is auburn's.

## What the pull requests since #295 chose, against what came of it

- Both randomized suites whole at 1000 times the cases. Since the eighteenth review's run, the moves go no
  nearer what they touch (#298), and two sweeps hold their first touch's normal (#301, #303): which pairs
  have fewer wrong than its run had, and which more. At 200 times, on #303, 2D's passed whole, and 3D's but
  for `each_touch`'s 22 scenes with a `Poly3d` or a `Rock`, the same on `main`.
- #296: a cylinder's way out by a face is refused under a thin shape, and the rule it left, that such a
  scene is made by hand. Whether the suites draw it now, and what else answers by a formula with a test
  that the suites don't reach.
- #298: what a mover touches, within `TOUCHING` of the skin, it goes no nearer. Whether the city's walker
  and tarmac's car took it, and what moved for them: a gap under 2 skins wider than the mover is shut now.
  What a move costs since, by `slide2d` and `slide3d`, beside the times #298 has.
- #301 and #303: a first touch held to how far apart its normal has the two, in a box's sweep of a
  capsule's segment and in a polyhedron's rounded cast, and not in two segments', which still asks by time
  (`DESIGN.md`, The casts). Whether a capsule against a capsule 100 times its size has the same, by that
  pair's `moves` tests at 1000 times, and whether the three should share the check after all: the eleventh
  review found little to share.
- #303: `across` takes the part along an edge out of an edge's normal, in the polyhedron's cast alone.
  Whether a box's edges, in `turned_capsules.rs` and the upright pairs, give a ball or a capsule 100 times
  smaller a normal as turned, which their `moves` tests at 1000 times would show.
- #303: with `across`, 1907 of 15.6 million touches by an edge or a corner are short of the radius by a
  sixteenth of the tolerance, and 1456 by all of it, which `held` sends to GJK. Whether a quarter of the
  tolerance is the better threshold, as it leaves a plane less far in for 300 more: a nudged ball's plane
  is 0.61 of a skin from a polyhedron 350 times its size, where the tolerance is half a skin. And the one
  touch that GJK's normal left short by more than the tolerance: its scene, and why.
- #303: `held` costs a ball's cast against a ramp 5 ns of 235, by a call to `poly3d::span`, which works out
  the least too, and folds 8 lanes by `f32::max`. Whether the greatest alone, inlined, is cheaper, timed.
- `backlog/ball-graze-time.md`, which #301 found and put under Later: whether it is rare enough to wait.

## Beside them

- The city's log, as `CLAUDE.md`'s Reviews says.
- `DESIGN.md` is 33.5 KB: what in it is a timing or a story, and no rule. `CLAUDE.md` is 12 KB.
