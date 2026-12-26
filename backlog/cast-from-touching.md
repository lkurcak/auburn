[← Backlog](../BACKLOG.md)

# A 2D ball's or capsule's `cast` from where it touches a box

A game that moves by its own casts goes to where a hit has its shape touch, turns its velocity along
the normal, and casts again from there. In 2D, a ball or an upright capsule on a flat floor then gets
a hit at 0 with the normal of a wall: ±x, against `vel`, where the floor's is +y.

```rust
let (ball, floor) = (Ball::new(0.59339637), Box2d::new(Vec2::new(1.8721138, 0.7295706)));
let (at, floor_at) = (Vec2::new(-0.798077, -0.7128918), Vec2::new(-0.009120226, -2.0358589));
let hit = ball.at(&at).cast(&floor.at(&floor_at), Vec2::new(1.0, -1.0)).unwrap();
assert_eq!(hit.normal, Vec2::Y); // (-1, 0), at time 0, with a point 0.59 above the floor
```

## How often

- By casts from where a first `cast` had the shapes touch, 20,000 a pair, judged as the suites judge
  a hit: 1,257 of a ball's against a box at `Vec2` and 872 under a `Transform2d`, 345 and 9 of a
  capsule's against a box, and 18 to 30 of a capsule's against a segment or a capsule. The normal is
  a quarter or a half turn off. Every other pair in 2D, and every one in 3D, has none.
- Walked over flat floors by such casts, 3 a step, a ball lost over half of a step, stopped by a wall
  that isn't there, on 183 of 2000 walks of a second, and a capsule on 1200.
- `move_and_slide` takes the same formula for its grown shape. Near the origin its step back keeps it
  clear, but far out it doesn't: against boxes 1000 times the shape's size, 316 of 20,000 runs of a
  ball ended inside, up to 248 skins, where 256 is its radius. The first was a ball of radius 0.13 at
  460 from the origin. `slide`'s docs say that the skin is lost to rounding there, but not that the
  ball goes in, and 3D's scan at the same sizes went in by 0.26 skins at most.

## Why

`ball_rect_touch`, in `auburn2d/src/interactions/cast.rs`. The ball isn't in the rounded box, by
`in_rounded_aabb`, but its center is in the widened box, by a rounding, so `point_aabb_entry` has it
enter at 0 along both axes, and takes the x axis's side for the tie. 3D's `ball_cuboid_touch` takes
the normal from where the center is then, by `outside_aabb`, and has the face right.

## What cleared it

In a scratch copy, on the branch the function has already, for a ball at rest there: where `time` is
0, the normal is out of the side that the center is outside of, ±x if `q.x.abs() > half.x`, and
otherwise ±y. Then every count above is 0, but for 2D's box against a segment 1000 times its size,
which isn't this, and the suite passes at 20 times the cases. It adds no branch to the paths that hit
later than 0, but it is the hot path: run `diff-loops.py`, `queries2d`, `segments2d` and `slide2d`.

Add the case above as a test, for a ball and a capsule, and the walk over a flat floor. The suites
never draw a cast from there: see [the moves in the suites](moves-in-the-suites.md).
