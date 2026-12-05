# Fifth review: the API, and what the pull requests since #89 chose

The fifth of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
fourth was #89, before 0.7.0. It changes no code: its findings go into `BACKLOG.md`, and what it
settles under Design in `CLAUDE.md`.

## The public API, in both crates

- What 0.7.0 to 0.7.2 added: 3D's `move_and_slide`, `Slide` and `SlideHit` (#93), and
  `Collider::bounding_box` (#96). Whether 2D and 3D still have the same API but for what only
  one of them has, and what nothing uses, or two ways to do one thing.
- What a game writes around `move_and_slide`: the city keeps only what of `Slide::vel` goes up or
  down, drops it while it stands, steps up, and moves down onto the ground after a step off a curb
  (`FRICTION.md` in the city's repo). Whether the docs (#98) say what such a game needs, and what
  of it every game writes alike.

## What the pull requests since #89 chose, against what came of it

- #91: the hidden constants sealed, as `sealed::Flag`, and whether the `compile_fail` doctests
  still fail for the reason each gives.
- #93: the creases and the guard against a slide that turns the move back, and 2D's lack of one,
  under Later.
- #94: the basic pairs held in an enum, by `by_types!`, `collides_others` out of line, and 3D's
  casts of each pair out of line with `vel` as three `f32`s: whether the reasons still hold.
- #96: each shape's bounding box by its formula, and the support function for the rest.
- The Benchmarks and Design notes in `CLAUDE.md`, and the timings under Later: measurements that
  no longer hold.
