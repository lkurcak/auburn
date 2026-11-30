# auburn

[![CI](https://github.com/lkurcak/auburn/actions/workflows/ci.yml/badge.svg)](https://github.com/lkurcak/auburn/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Fast and simple collision queries for games that do their own movement and physics: whether
two shapes overlap, the shortest way out, when and where a moving shape hits another, and in
2D, `move_and_slide`, which moves a character up to what is in its way and on along it.
auburn has no world and runs no simulation. You call it from your own update, so it fits any
game, from a bullet hell to a platformer.

**[Try auburn2d's queries in your browser](https://lkurcak.github.io/auburn/)**: drag shapes
around and see what each query answers. Or play [a bullet hell](https://lkurcak.github.io/auburn/#bullet-hell)
that casts thousands of bullets against the ship every frame, and shows what that costs, or
[a platformer](https://lkurcak.github.io/auburn/#platformer) on `move_and_slide`, with its
contacts drawn.

## Crates

- [`auburn2d`](./auburn2d) — 2D collision queries: overlaps, the shortest way out, casts and `move_and_slide`
- [`auburn3d`](./auburn3d) — 3D collision queries: overlaps, the shortest way out and casts
- [`playground`](./playground) — try auburn2d's queries by hand, or play a bullet hell or a platformer, on the desktop and in the browser
- [`benches`](./benches) — how fast the basic queries are, next to parry and the formula a game writes by hand

The previous `auburn` crate has been deprecated and split into `auburn2d` and `auburn3d`. Use those crates directly.

## License

This project is licensed under the MIT License.
