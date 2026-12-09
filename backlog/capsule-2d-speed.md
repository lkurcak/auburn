[← Backlog](../BACKLOG.md)

# A 2D capsule at `Vec2`, nearer the formula

A capsule is one of the playground platformer's three characters, and an upright one is the
usual body of a game's character. In 3D, its casts against a box take 1.09 and 1.11 times the
formula's time at `Vec3`, since a capsule's casts take its formula inline (#139) and a point's
or a ball's against a capsule take the capsule's own formula (#141). In 2D, the gap is as it was
in #85 and #88, which the ninth review found still held:

- `collides`, a call in the benchmarks' loops, takes 4.3 ns against a box, 6.3 against a capsule
  and 5.3 against a segment, to the formula's 1.4 to 1.5. A ball's `collides` against a capsule
  takes 3.1, to 1.4.
- `cast` takes 35.9, 35.8 and 45.9, to 13.5, 15.6 and 17.8, where the way out and the contact
  point were calls in #76.
- `toi` takes 18.1, 18.5 and 21.0, to 10.2, 13.6 and 14.9, and `penetrates` 1.2 to 1.8 times the
  formula's time.

`segments2d` times these pairs beside the formula. Time them again first, as other changes have
landed since, and read their loops (`benches/README.md`) for the calls and what they take
through memory, as #139 did in 3D. `move_and_slide` of an upright capsule on a floor of tiles,
in `slide2d`, takes 10.7 ns a tile to a box's 6.6 (#131): it takes the pair grown by the skin,
by the `RoundedPair` of the grown shapes, and may gain from the same change.
