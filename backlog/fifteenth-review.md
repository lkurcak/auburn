[← Backlog](../BACKLOG.md)

# Fifteenth review: the API, and what the pull requests since #203 chose

The fifteenth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
fourteenth was #203, and eighteen have merged since. #215 was a review of the repo, its
dependencies, docs and tests, not of these. It changes no code: its findings go into
`BACKLOG.md`, and what it settles under Design in `CLAUDE.md`, as rules in a few lines.

## The public API, in both crates

- Whether 0.7.37 to 0.7.42 added or changed a public item, by `python3 tools/api-diff.py v0.7.36`,
  and whether 0.8.0 is due.

## What the pull requests since #203 chose, against what came of it

- Both randomized suites whole at 1000 times the cases, as `CLAUDE.md`'s Reviews says, with the
  `deep` tests now among them: on the change that added them, 2D's passed whole, and 3D's but
  for 5 of the `deep` tests' 8 million cases, under Later.
- #213 took `out_along`'s doubled step out, as no answer changed at 1000 times the cases, and
  57% of one case's nudges were then past the slack, where 3.6% had been. Which other rules
  under Design rest on "no answer changed" at 1000 times alone, where the suites draw few of the
  cases the rule was for, and whether a check that draws them, as `deep` does, is due for any.
- #217, #219 and the way out down the reach: `quick` and `lower` come before `align` and
  Newton's method on the turn now. How many of the suites' casts still reach that method, and
  whether `OUT_STEPS`, `OUT_HALVINGS`, the probes and the rule that its tries keep `hit`'s steps
  alone still change an answer, or stayed as workarounds.
- The way out down the reach gave 3D's EPA 128 steps for a curved pair's way out, which two of
  a game's own balls' `cast` pays for under a `Transform3d`. Whether a heap for the
  closest face, or a looser tolerance there, as the steps after it bring the normal the rest of
  the way, takes that back (`backlog/performance.md`).
- #206 and #207: an `if` on a hidden constant is an inline `const`, and the steps at a curve
  are in a pair's code only where its types say a core can curve. Whether `lower` and the loop
  around `quick` are left out of the other pairs too, by `python3 tools/ir-lines.py` of both
  crates.
- #204, #208 and #211: a polygon held in a game's enum by its own type, the suites' checks
  compiled once, and one ray cast for a sweep's entry and exit. Whether the build times and
  sizes `CLAUDE.md`'s Tests has for the suites still hold.
- #216: `own2d` and `own3d`. Whether a benchmark by scene, a miss, a hit and an overlap apart,
  is due, as `backlog/performance.md` asks: the way out's changes show only in the overlaps.
- `CLAUDE.md` itself: Later has it growing back, and Contacts at a curve grew again.
