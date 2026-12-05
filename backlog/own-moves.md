[← Backlog](../BACKLOG.md)

# A game's own moves beside `move_and_slide`, and the skin

From the fifth review, out of the city's friction log ("The skin's thickness is only in the docs",
`FRICTION.md` in the city's repo, `~/repos/games/city`).

## What a game writes

`move_and_slide` slides along every hit, so a game that stands its character at the edge of a
ledge, or steps it up a stair, moves it by its own casts, as the `slide` module's docs say. The
city's walker (`crates/walker/src/body.rs` in the city's repo) moves along the ground with nothing
pulling it down, then down onto the ground by a `cast` straight down, and steps up by three moves
and that cast. A cast leaves it touching, and the next `move_and_slide` first moves it out of the
skin, the shortest way: at the edge of a ledge, that is outwards along the edge's slanted normal,
a little on every step, and it creeps off. So the walker stops short of the hit by twice the skin
along the normal (`CLEAR`, 2/256 of its radius), which it took from the docs.

Measured on `main` at the fifth review, by a program of its own: a capsule of radius 0.3 and
height 1.8, its center 0.2 past the edge of a ledge, stood on it by a cast down after each
`move_and_slide` of a step, at 60 steps a second:

| stopped short of the ground, along the normal | at rest | walking along the edge at 1 |
|---|---|---|
| not at all, touching | creeps 0.10 off and falls after 99 steps | the same |
| by the skin, 1/256 of the radius | stays for all 300 steps | stays |
| by the skin and 1/16 more, as a hit leaves it | stays | stays |
| by 2/256, the city's | stays | stays |

Three more places reckon the skin by hand: the platformer's tests in the playground (`rest` in
`playground/src/platformer.rs`), and `tests/slide.rs` in both crates, as
`size / 256.0 * (1.0 + 1.0 / 16.0)`.

## Ways

1. A move that stops at its first hit: `move_and_slide` without the sliding, which leaves the
   shape where a hit does, beyond the skin, and gives the hit. The walker's cast down would be
   one, and so would the last of the step up's moves: `tests/slide.rs` steps a box up by
   coming down onto the step with a `move_and_slide`, which at a ledge's edge would slide a
   rounded bottom off it. A game keeps the move only if the hit suits it, as it applies `moved`
   itself: the city's ground is a hit that faces up, no further down than it reaches.
2. The skin as a number, as `Collider::skin`: the least API, but each game still works out how
   far short of a hit to stop along a slanted normal (`CLEAR * radius / normal.y`), and has to
   know why.
3. The docs alone: a game that moves a character by its own casts stops it beyond the skin, or
   the next move first moves it out the shortest way.

The review leans to the first, with the docs saying why: it is the move every walker makes down
onto the ground and up onto a step, and it keeps the skin auburn's own, free to change. It needs
a name beside `move_and_slide` that a reader can say, and to settle what `vel` it leaves, as
`Slide` gives one. Whatever it is, 2D has it too.

## The skin's own docs

- 2D's docs on the skin name no capsule, where 3D's give its radius, which 2D's `skin` takes
  too: by the box around it, as the docs have it for any other shape, a capsule turned off the
  axes would have a thicker skin than it does.
- A segment's skin is half the shorter side of the box around it: none along an axis, as a point
  has, and some when it is turned off the axes, though a segment has no width either.
