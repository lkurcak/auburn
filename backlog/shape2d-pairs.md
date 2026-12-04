# Shape2d's pairs at their shapes' speed

A game with shapes of more than one kind holds them in `Shape2d`, as the platformer does, or in an
enum of its own that hands out each one's `primitive`, as a 3D game has to while there is no
`Shape3d`. Its pairs then take the path of the shapes that aren't basic (`Shape::BASIC`), with
every pair's code, though each is a point, a ball or a box. The fourth review (#89) timed them in
a scratch benchmark outside the repo, over `pairs2d.rs`'s pairs and `compare`, each kind of pair
the same variants on every pass, so that the match on them never mispredicts. ns, at a load of
about 2:

| `Vec2` | `Shape2d` | own types | | `Transform2d` | `Shape2d` | own types |
|---|---:|---:|---|---|---:|---:|
| point–box `collides` | 10.4 | 1.05 | | ball–box `collides` | 19.5 | 2.76 |
| point–box `toi` | 19.1 | 1.81 | | ball–box `penetrates` | 34.3 | 14.5 |
| ball–ball `collides` | 5.35 | 0.96 | | ball–box `toi` | 30.9 | 18.0 |
| ball–ball `toi` | 11.7 | 8.06 | | ball–box `cast` | 40.1 | 23.1 |
| ball–box `collides` | 16.4 | 1.19 | | box–box `collides` | 15.1 | 3.97 |
| ball–box `penetrates` | 29.4 | 10.9 | | box–box `penetrates` | 29.3 | 15.4 |
| ball–box `toi` | 26.6 | 15.6 | | box–box `toi` | 26.5 | 16.2 |
| ball–box `cast` | 36.8 | 18.8 | | box–box `cast` | 56.4 | 35.2 |
| box–box `collides` | 13.0 | 0.99 | | box–box `toi_and_exit` | 26.5 | 16.3 |
| box–box `penetrates` | 23.9 | 8.27 | | | | |
| box–box `toi` | 22.0 | 2.11 | | | | |
| box–box `cast` | 29.8 | 12.5 | | | | |
| box–box `toi_and_exit` | 20.6 | 8.42 | | | | |

#82 measured the same 15.3 ns for `Shape2d` ball–box `collides`, before #87's test of a box and a
segment, which `Shape2d` takes too, as it can be either.

- In the benchmark, `collides` and `penetrates` of two `Shape2d`s are out of line, functions of
  4.4 KB and 14 KB at `Vec2`, and 5.8 KB and 15.8 KB under `Transform2d`. The casts are
  inlined whole, with every pair's arms and the support functions' fallback.
- Put `Shape2d`'s pairs in the benchmarks first, next to the same shapes' own types, as a binary
  of their own or in `segments2d`.
- A game that matches on its enum calls the typed query for each pair. The queries could do so
  for a shape that isn't basic: match on the two shapes' primitives first, and hand a pair of
  points, balls and boxes to the basic path with colliders of those types, so that it takes their
  formulas alone. Whether that keeps the other pairs' loops as they are, and how large it makes
  each query.
- The same in 3D, for a game's own enum.
