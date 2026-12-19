[← Backlog](../BACKLOG.md)

# Fourteenth review: the API, and what the pull requests since #191 chose

The fourteenth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
thirteenth was #191. It changes no code: its findings go into `BACKLOG.md`, and what it settles
under Design in `CLAUDE.md`, as rules in a few lines.

## The public API, in both crates

- Whether 0.7.33 to 0.7.36 added or changed a public item, by rustdoc's JSON with every feature,
  as the thirteenth review checked 0.7.28 to 0.7.32, and whether 0.8.0 is due.

## What the pull requests since #191 chose, against what came of it

- #192 and #194: a game's own curved shapes' `cast` measures Newton's miss from the set's face
  along the normal, found by GJK in its plane. Whether both suites still pass whole at 1000 times
  the cases, and whether two rocks' `cast` takes as long as on 0.7.33.
- #196: a game on glam builds auburn with glam alone. Whether it still does, by `cargo tree` of a
  crate that depends on auburn2d and auburn3d with their default features.
- #198 and #199: the bevy example and the playground's segment and capsule. Whether the example
  and Copy as test still compile against the API as it is.
- #200: each query hands a pair of which either shape can be any, as a `Shape2d`, to a copy of
  itself out of line, which hands a point, a ball, a box, a segment or a capsule on as its own
  type, and a game's enum's polygon by the forms. Whether a polygon held in a game's enum is slow
  enough to take its own type too, and whether `either_can_be_any`, true where a type can be both
  a box and a segment, still says what it means once the hidden constants change.
- `CLAUDE.md`'s measurements that no longer hold: Tests has 2D's suite build in 86 s at 2.0 GB in
  the `randomized` profile, where #200 measured the suite's crate alone at 149 s and 3.0 GB on
  `main`.
