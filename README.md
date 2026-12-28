# auburn

[![CI](https://github.com/lkurcak/auburn/actions/workflows/ci.yml/badge.svg)](https://github.com/lkurcak/auburn/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Fast and simple collision queries for games that do their own movement and physics: whether
two shapes overlap, the shortest way out, when and where a moving shape hits another, and
`move_and_slide`, which moves a character up to what is in its way and on along it.
auburn has no world and runs no simulation. You call it from your own update, so it fits any
game, from a bullet hell to a platformer.

**[Try auburn2d's queries in your browser](https://lkurcak.github.io/auburn/)**: drag shapes
around and see what each query answers. Or play [a bullet hell](https://lkurcak.github.io/auburn/#bullet-hell)
that casts thousands of bullets against the ship every frame, and shows what that costs, or
[a platformer](https://lkurcak.github.io/auburn/#platformer) on `move_and_slide`, with its
contacts drawn.

## In a few lines

Each query is a method of a collider: a shape `at` a place, which a `Vec2` gives, or a
transformation that scales and turns it too. A cast takes a velocity, and answers in the unit of
time it is per, such as seconds: a game passes the velocity it moves at, and compares the time
with its step.

```rust
use auburn2d::prelude::*;

// A ball of radius 1, and a wall 1 thick whose left side is at x = 1.5.
let ball = Ball::new(1.0);
let wall = Box2d::new(Vec2::new(0.5, 4.0));
let wall_at = Vec2::new(2.0, 0.0);

// At x = 1, the ball is 0.5 into the wall, and moving it left by 0.5 parts them.
let ball_at = Vec2::new(1.0, 0.0);
assert!(ball.at(&ball_at).collides(&wall.at(&wall_at)));
let out = ball.at(&ball_at).penetrates(&wall.at(&wall_at));
assert_eq!(out, Some(Vec2::new(-0.5, 0.0)));

// From x = 0, moving right at 50 a second, it touches the wall after 0.01 s: within this
// step, of 1/60 s.
let ball_at = Vec2::ZERO;
let vel = Vec2::new(50.0, 0.0);
let toi = ball.at(&ball_at).toi(&wall.at(&wall_at), vel);
assert_eq!(toi, Some(0.01));
let dt = 1.0 / 60.0;
assert!(toi.is_some_and(|t| t <= dt));

// It touches at x = 1.5, where the wall's normal points left, out of the wall.
let hit = ball.at(&ball_at).cast(&wall.at(&wall_at), vel).unwrap();
assert_eq!((hit.point, hit.normal), (Vec2::new(1.5, 0.0), Vec2::NEG_X));

// Going on through, it is out the other side after 0.07 s, once it has moved by 3.5.
let (entry, exit) = ball.at(&ball_at).toi_and_exit(&wall.at(&wall_at), vel).unwrap();
assert_eq!((entry, exit), (0.01, 0.07));
```

auburn3d's queries are the same in 3D. `move_and_slide` moves a character at a velocity for a
step: up to what is in its way, then on along it, and in 3D along the crease where two meet.

```rust
use auburn2d::prelude::*;

// A character runs right and falls, onto a floor of two boxes side by side, whose top is
// at y = 0, and over the seam between them, at x = 2.
let player = Box2d::new(Vec2::new(0.5, 1.0));
let tile = Box2d::new(Vec2::new(2.0, 1.0));
let floor = [Vec2::new(0.0, -1.0), Vec2::new(4.0, -1.0)];
let (mut pos, mut vel) = (Vec2::new(0.0, 1.5), Vec2::new(3.0, 0.0));
let mut on_floor = false;
let dt = 1.0 / 60.0;
for _ in 0..60 {
    vel.y -= 20.0 * dt;
    let obstacles = floor.iter().map(|at| tile.at(at));
    let slide = player.at(&pos).move_and_slide(obstacles, vel, dt);
    pos += slide.moved;
    // Keeping what of `vel` is left, it stops falling once it lands.
    vel = slide.vel;
    // It is on the floor if something below it stopped it.
    on_floor = slide.hits().iter().any(|hit| hit.normal.y > 0.7);
}
// A second later, it has run 3 and stands on the floor, a skin above it.
assert!((pos.x - 3.0).abs() < 1e-4);
assert!(pos.y > 1.0 && pos.y < 1.01);
assert!(on_floor);
```

More of each is in the crates' READMEs and docs:
[auburn2d](https://docs.rs/auburn2d) and [auburn3d](https://docs.rs/auburn3d).

## Crates

- [`auburn2d`](./auburn2d) — 2D collision queries: overlaps, the shortest way out, casts and `move_and_slide`
- [`auburn3d`](./auburn3d) — 3D collision queries: overlaps, the shortest way out, casts and `move_and_slide`, and rigid bodies for a game that steps its own physics
- [`playground`](./playground) — try auburn2d's queries by hand, or play a bullet hell or a platformer, on the desktop and in the browser
- [`benches`](./benches) — how fast the queries are, next to parry and, where there is one, the formula a game writes by hand, and how fast `move_and_slide` is

The previous `auburn` crate has been deprecated and split into `auburn2d` and `auburn3d`. Use those crates directly.

## Contributing

What a second game could use belongs here: [CONTRIBUTING.md](CONTRIBUTING.md) says what, and how.

## License

This project is licensed under the MIT License.
