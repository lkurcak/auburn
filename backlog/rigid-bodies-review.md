[← Backlog](../BACKLOG.md)

# A review: rigid bodies and `each_touch`, and what the pull requests since #265 chose

One of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The last was #265,
at 0.7.51. It changes no code: its findings go into `BACKLOG.md`, and what it settles under Design in
`CLAUDE.md`, as rules in a few lines.

## The public API

- `auburn3d::dynamics` came in five pull requests within a day (#270 to #276), each for what one game
  asked, and no review has read it whole. `python3 tools/api-diff.py v0.7.51` lists it. Whether its
  names hold together, whether there are two ways to do one thing, and what neither game calls.
  `Contact` has each of its steps twice, `solve` and `solve_between`, `start` and `start_between`.
- `each_touch` (#278), once a game has taken it: whether tarmac's ground and the humanoid's ragdoll
  dropped their own for it, and what they had to write around it. Tarmac leaves out what a hidden side
  gives, and adds a slab's corners back: whether a second game does the same, and so whether that is
  auburn's.
- `Touch` is `#[non_exhaustive]`, where `CastHit` and `SlideHit` aren't. Whether 0.8.0 should have them so.

## What the pull requests since #265 chose, against what came of it

- Both randomized suites whole at 1000 times the cases. `each_touch`'s checks have run at 400 times at
  most, where about 1 in a million scenes was wrong, on slivers: whether that holds, and whether its
  slack, 1e-5s of the shapes' size, is what a game sees.
- #266: a thick tetrahedron where shapes only touch, instead of a ray through their middles.
- #274 and #276: `BENDS`, `TAKES` and the rounds were set by the humanoid's figure alone. Whether they
  hold for a chain, a stack and a figure of other sizes: `tests/resting.rs` stands a stack of ten by 4
  rounds started from the last step's, and one of six by 16 that aren't.
- #278: `SAME`, `SAME_WAY` and `PARALLEL` in `touches.rs`, by what the suite counts at other values, and
  whether each step of `solids` and `line_on` still runs. Its times next to parry's are under Later.
- What each of these cost the suite's build: 3D's was at 5.76 million lines of LLVM IR after #278.

## Beside them

- The city's log, as `CLAUDE.md`'s Reviews says.
- `CLAUDE.md` is at 44 KB, over the 40 it is to stay under.
