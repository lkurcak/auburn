[← Backlog](../BACKLOG.md)

# Sixteenth review: the API, and what the pull requests since #226 chose

The sixteenth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
fifteenth was #226. It changes no code: its findings go into `BACKLOG.md`, and what it settles
under Design in `CLAUDE.md`, as rules in a few lines.

## The public API, in both crates

- Whether anything a game can name changed since the fifteenth, by
  `python3 tools/api-diff.py v0.7.42`, and whether 0.8.0 is due. From 0.7.44 to 0.7.45, only
  the docs of 3D's `Shape` and its `primitive` did.

## What the pull requests since #226 chose, against what came of it

- Both randomized suites whole at 1000 times the cases, as `CLAUDE.md`'s Reviews says. #232 ran
  only a game's own shapes' tests at that, and #237 3D's suite at 20 times.
- #227: a far cast's contact is taken again from nearby once the path is more than 4 of the
  shapes' sizes long, where neither shape is rounded. Whether the two contacts still wrong, a
  [rounded shape's](far-rounded-contacts.md) and [an edge along a face](edge-along-face.md),
  come right by the same means, and what `cast` costs two turned 2D boxes 40 apart, 1.09 times
  `main`'s time then.
- #229: `CLAUDE.md` went from 63 KB to 34, and what is about one function to its docs. Whether
  the changes since kept to that.
- #230: `own2d` and `own3d` by scene, and the whole suite of benchmarks about forty minutes.
  Whether the scenes and their support points were what the changes since went by.
- #231 and #232: the ways out more than 1e-2 rad from the shortest are held to 0.2% of a test's,
  and `out_along`'s tries take `quick` first, with 6 of Newton's steps in 3D and one probe of
  1e-2 rad. Whether the share at 1000 times leaves the limit a use.
- #233 and #235: only a pull request that releases tests macOS, and the actions are pinned.
  Whether a failure on macOS has shown on `main` since, and whether Dependabot's monthly pull
  request came.
- #237: a `Shape3d`'s copies out of line call a function of each pair's own, where 2D's have the
  pairs inlined. Whether 2D's should do the same, so that the crates take one method: Later has
  what that may gain. And whether 3% more LLVM IR in 3D's suite left its build within what
  `CLAUDE.md`'s Tests says.
