[← Backlog](../BACKLOG.md)

# `move_and_slide` by the pairs' types

`slide2d` and `slide3d` (#130) time a character running on a floor of tiles, under gravity, as a
game moves its player on every step. Each move goes through the tiles three times: for what it
starts in, for its hit on the floor, and for the move along the floor after it. On `main` at
#130, at a load of 3.5:

| character | 1 tile | 4 tiles | 16 tiles | a tile |
| --- | ---: | ---: | ---: | ---: |
| 2D box | 127 ns | 384 ns | 1.32 µs | 80 ns |
| 2D ball | 122 ns | 406 ns | 1.36 µs | 82 ns |
| 2D capsule | 154 ns | 503 ns | 1.69 µs | 102 ns |
| 3D box | 168 ns | 530 ns | 1.69 µs | 102 ns |
| 3D ball | 157 ns | 529 ns | 1.67 µs | 101 ns |
| 3D capsule | 163 ns | 547 ns | 1.76 µs | 106 ns |

"A tile" is what 15 more tiles add, over 15. For each tile, a move tests the grown pair's overlap
once and casts it twice: a box or a ball grown by the skin against a tile is a ball against a
box, and an upright capsule a point against a rounded box. In 2D, a ball's `cast` against a box
takes about 19 ns at `Vec2` as a query, so a tile should take about 40 ns at most: half what it
takes.

## Where it goes

`move_and_slide` finds each tile's form, `Form::of`, and matches on both forms at run time, where
the queries take the basic pairs by their types (#82):

- In 2D, each cast of a tile is a call of `grown_hit`, of about 6,000 instructions and 650
  conditional jumps for a box, which matches on the forms in `shifted`, `grown`, `touch` and
  `contact_point`. The start, `grown_way_out`, is inlined.
- In 3D, `grown_hit` is inlined, but it calls `grown`, `grown_overlap`, `grown_touch`,
  `grown_penetration` and `contact_point` out of line, which take the forms by reference, as do
  `along` and `Slide::hits`. They aren't generic, so they are in auburn3d's own object code, and
  the benchmark calls them through the GOT: `objdump` names them only by the GOT's slots.

It isn't the contact point: the item that the benchmark comes from guessed that every candidate
hit works it out, though only the first one's is kept. With `grown_hit` giving none for a hit
in 2D, a box on 16 tiles took 1.36 µs, to 1.32, within noise.

## What to try

- Take a basic pair grown by the skin by the shapes' types, as the queries do, behind an `if` on
  `Shape::BASIC` and its kin, so that each tile's cast is the pair's formula, inlined, and a
  capsule's the `RoundedPair`'s.
- Measure by `slide2d` and `slide3d`, before and after, and by 3D's random scenes,
  `scenes::never_ends_in_an_obstacle` in `tests/slide.rs`, in a release build, as #100 did: a
  change to how `move_and_slide` is laid out made them 7% slower once.
- Keep its answers: `tests/slide.rs` in both crates, and the benchmarks' check of every scene.
