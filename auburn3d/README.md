# auburn3d

[![Crates.io](https://img.shields.io/crates/v/auburn3d)](https://crates.io/crates/auburn3d)
[![Docs.rs](https://img.shields.io/docsrs/auburn3d)](https://docs.rs/auburn3d)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../LICENSE)

Fast and simple 3D collision queries for games that do their own movement and physics: whether
two shapes overlap, the shortest way out, when and where a moving shape hits another, and
`move_and_slide`, which moves a character up to what is in its way and on along it.

auburn3d has no world and runs no simulation. A game calls it from its own update, on the shapes
it has, so it fits any game. Points, balls and boxes that don't turn have a formula for every
query, as fast as the one a game would write by hand.

Part of the [`auburn`](https://github.com/lkurcak/auburn) workspace, with
[`auburn2d`](https://crates.io/crates/auburn2d), its 2D counterpart.

## Shapes, and where they are

A shape is in its own frame: a `Point` at its origin, a `Ball` by its radius and a `Box3d` by its
half size, around it, a `Segment` by its two ends, a `Capsule` by the ends of its segment and its
radius, a `Cylinder3d` by the middles of its flat sides and its radius, a convex `Poly3d` by the
points it is the hull of, or a shape of the game's own, which implements `Shape`. `Shape3d` is any
of the built-in ones but a cylinder and a polyhedron.

A shape's `at` puts it somewhere, as a `Collider`: at a `Vec3`, or under a `ScaleTranslate3d`,
which scales it too, or a `Transform3d`, which turns it as well. A collider borrows the two, so
a game keeps its shapes and their places where it likes.

```rust
use auburn3d::prelude::*;

// A cube 2 wide at x = 3, and the same cube turned by 45° about z, its edges out to 3 ± 1.41.
let cube = Box3d::cube(1.0);
let at = Vec3::new(3.0, 0.0, 0.0);
let turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4);
let turned = Transform3d::from_translation(at).with_rotation(turn);

// A point at x = 4.2 is beyond the cube's face, but within the turned cube's edge.
let point_at = Vec3::new(4.2, 0.0, 0.0);
assert!(!Point.at(&point_at).collides(&cube.at(&at)));
assert!(Point.at(&point_at).collides(&cube.at(&turned)));
```

## The queries

Each query is a method of a collider, and takes another:

- `collides`: whether they overlap. Touching counts.
- `penetrates`: the shortest move that parts them.
- `each_touch`: every place where they touch, or nearly, for what one bears of the other.
- `toi`, the time of impact: when one, moving at a velocity, first touches the other.
- `cast`: when, and how: the contact's normal, and a point.
- `toi_and_exit`: when it first touches, and when it comes out the other side, as a bullet
  through a wall.

A cast takes a velocity, and answers in the unit of time it is per, such as seconds: a game
passes the velocity it moves at, and compares the time with its step.

```rust
use auburn3d::prelude::*;

// A ball of radius 1, and a wall 1 thick whose left face is at x = 1.5.
let ball = Ball::new(1.0);
let wall = Box3d::new(Vec3::new(0.5, 4.0, 4.0));
let wall_at = Vec3::new(2.0, 0.0, 0.0);

// At x = 1, the ball is 0.5 into the wall, and moving it left by 0.5 parts them.
let ball_at = Vec3::new(1.0, 0.0, 0.0);
assert!(ball.at(&ball_at).collides(&wall.at(&wall_at)));
let out = ball.at(&ball_at).penetrates(&wall.at(&wall_at));
assert_eq!(out, Some(Vec3::new(-0.5, 0.0, 0.0)));

// From x = 0, moving right at 50 a second, it touches the wall after 0.01 s: within this
// step, of 1/60 s.
let ball_at = Vec3::ZERO;
let vel = Vec3::new(50.0, 0.0, 0.0);
let toi = ball.at(&ball_at).toi(&wall.at(&wall_at), vel);
assert_eq!(toi, Some(0.01));
let dt = 1.0 / 60.0;
assert!(toi.is_some_and(|t| t <= dt));

// It touches at x = 1.5, where the wall's normal points left, out of the wall.
let hit = ball.at(&ball_at).cast(&wall.at(&wall_at), vel).unwrap();
assert_eq!((hit.point, hit.normal), (Vec3::new(1.5, 0.0, 0.0), Vec3::NEG_X));

// Going on through, it is out the other side after 0.07 s, once it has moved by 3.5.
let (entry, exit) = ball.at(&ball_at).toi_and_exit(&wall.at(&wall_at), vel).unwrap();
assert_eq!((entry, exit), (0.01, 0.07));
```

A collider's `bounding_box` is the box along the axes that holds it. auburn has no broad
phase, so a game with many shapes keeps their boxes in a grid of cells, or whatever suits it,
and queries only the pairs whose boxes overlap.

## Moving a character

`move_and_slide` moves a collider at a velocity for a step: up to the first obstacle in its way,
then on along it, as a character walks along a floor and slides along a wall, and along the
crease where two meet. It gives how far it moved, the velocity it is left with, and what it hit.
`move_and_collide` stops at the first obstacle instead, for a game's own moves, as down onto the
ground at the edge of a ledge.

```rust
use auburn3d::prelude::*;

// A character 1.8 tall walks along +x and falls, onto a floor of two boxes side by side,
// whose top is at y = 0, and over the seam between them, at x = 2.
let player = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
let tile = Box3d::new(Vec3::new(2.0, 1.0, 2.0));
let floor = [Vec3::new(0.0, -1.0, 0.0), Vec3::new(4.0, -1.0, 0.0)];
let (mut pos, mut vel) = (Vec3::new(0.0, 1.5, 0.0), Vec3::new(3.0, 0.0, 0.0));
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
// A second later, it has walked 3 and stands on the floor, a skin above it.
assert!((pos.x - 3.0).abs() < 1e-4);
assert!(pos.y > 0.9 && pos.y < 0.91);
assert!(on_floor);
```

## Rigid bodies

The [`dynamics`](https://docs.rs/auburn3d/latest/auburn3d/dynamics) module has a rigid body, what
an impulse does to it, how it moves through a step, its contacts, with friction, with what stands
still and with other bodies, and joints between bodies: a ball joint and a hinge, with limits,
drag and motors, as a ragdoll's or a figure's that stands. It has no world either: a game holds its
bodies and calls these from its own step.

## The same on every machine

Asked the same, every query and all of `dynamics` answer the same to the bit, on x86-64, on ARM and on
the web, whatever the system, in a debug build and in a release build. So a game can replay a run on
another machine from what its player did, if it
[keeps to that too](https://docs.rs/auburn3d/latest/auburn3d/#the-same-on-every-machine).

## Features

- `bevy`: bevy's math types in place of glam's, and bevy's `Transform` as a transformation: its
  scale can stretch and mirror a shape. auburn3d's own shapes and transformations are bevy
  `Component`s.

The default features take glam's vectors. A game on bevy turns them off, so as not to build
glam for nothing. With neither, auburn3d has no vectors, and doesn't build.

```toml
auburn3d = { version = "0.7", default-features = false, features = ["bevy"] }
```

## Debug builds

The queries are generic, so most of their code compiles in the game's crate that calls them, at
its own `opt-level`, not at the one it sets for its dependencies. With those at 3 and its own at a
debug build's 0, a ray's `toi` against a box, in a loop of them, takes 87 ns, where a release
build takes 3.2. A game with many queries a frame sets its own crate's to 1, where the ray takes
26 ns, and builds auburn3d without debug assertions, where it takes 12: auburn3d forces its
queries' parts inline only without them, and with them checks what it is given, such as that a
polyhedron's points are finite.

```toml
[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3

[profile.dev.package.auburn3d]
debug-assertions = false
```

Most of the rest is cargo's incremental compilation, which a debug build takes, and which keeps
the queries' parts out of line: with `incremental = false` too, the ray takes 3.7 ns, but each
build compiles the game's crate whole.

## License

This project is licensed under the MIT License.
