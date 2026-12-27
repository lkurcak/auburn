[← Backlog](../BACKLOG.md)

# A `Poly3d` or a game's own hull that only touches a point: moved away, or a wrong normal

Where two shapes only touch, a way out through the support functions can go along the face they touch
at. In 3D, by the public API on 0.7.51:

```rust
// The first three corners are the furthest along every axis. Their face is x + y + z = 0.
let corners = [
    Vec3::new(2.0, -1.0, -1.0),
    Vec3::new(-1.0, 2.0, -1.0),
    Vec3::new(-1.0, -1.0, 2.0),
    Vec3::new(1.0, 1.0, 1.0),
];
let hull = Poly3d::new(corners);

// The polyhedron touches a point, asks to move by nothing, and is moved by 1.67.
let on = Vec3::new(-0.19, -0.46, 0.65);
let slide = hull.at(&Vec3::ZERO).move_and_slide([Point.at(&on)], Vec3::ZERO, 0.0);
slide.moved; // (0.813, 0.542, -1.355)

// `Own` has the same corners, by its support function alone. The normal is along the face, 90° off:
// `hull`'s own is -(1, 1, 1) / √3, and right.
let on = Vec3::new(-0.91, -0.505, 1.415);
let hit = Point.at(&on).cast(&own.at(&Vec3::ZERO), Vec3::new(0.5, 1.0, 0.75));
hit.unwrap().normal; // (-0.816, 0.408, 0.408)
```

## How often

From where a first `cast` had the two touch, as the suites' `touching` tests draw it, with `Hull` a
polyhedron of the suites' that hands out its support function alone, as `Round` is a ball
(27 Dec 2026). Each is one way round and the other:

| pair | `cast`'s normal cuts in | moved out too far by `move_and_slide` |
| --- | --- | --- |
| `Hull`–`Point`, `Vec3` | 18 of 10,000, 19 of 9,059 | 14 and 12 of 4,000 |
| `Hull`–`Point`, `Transform3d` | 28 of 10,000, 23 of 9,041 | 15 and 8 of 4,000 |
| `Poly3d`–`Point`, `Vec3` and `Transform3d` | none | 13 and 15 of 4,000, by up to 3.6; a moving point, none |
| `Poly3d`–`Point`, bevy's `Transform`, uneven | 14 of 2,500, 25 of 2,220 | 4 and 3 of 1,000, by up to 1.8 |
| 2D's `Hull`–`Point`, `Transform2d` | 9 of 10,000, 7 of 9,879 | 8 and 2 of 4,000, by up to 3.1 |

A segment in the point's place has it on 1 scene in thousands, and a box, a ball, a capsule and
another hull on none. `toi_and_exit` from there is right, on all of 576,000.

The suites pass, as they draw no hull of a game's own, `moves` and `touching` run at positions and
under a `Transform3d` alone, and `touching` asks that a move doesn't end inside, not how far it went.

## Why

Traced in 3D, on 90 of the wrong normals. The pairs above have no formula, so `cast` takes `way_out`
(`interactions/cast.rs`), and a move does by `grown_support_way_out` (`interactions/slide.rs`).

- **72 of the 90 came by `across_middles`**, where GJK and EPA find no direction. It goes along the
  line through the two shapes' middles, as "any line from a point inside `b` to one inside `a`
  crosses where they touch". But its middle is the mean of the six support points along the axes,
  and on a hull of few corners those can all be on one face. Touched on that face, the line runs
  along it, and leaves at its far edge. It was wrong on 75 of the 740 casts that took it.
- **18 came by `nearest_to_origin`**, where the shapes are apart by a rounding: the way between their
  nearest points is that rounding, and points anywhere (`CLAUDE.md`, The casts). #262 fixed that for
  a segment against a box alone. It was wrong on 23 of the 12,355 casts that took it.

2D has the same two steps, with four support points. It isn't traced.

## What to try

1. A middle that is inside: in a scratch copy, 3D's took the mean with the support points along both
   ways of the normal of the six's plane too. The first two rows' 18, 19, 28 and 23 went to 6, 1, 5
   and 5, and the stretched `Poly3d`'s 14 and 25 to 0 and 17. Neither suite's other tests, nor the
   moves, were run with it.
2. Then the rounding. Sending what is nearer than 16 roundings of the shapes' size to
   `across_middles` as well made it worse, with the better middle too: 23, 14, 22 and 17. Why isn't
   traced. A polyhedron that bevy's `Transform` stretches could keep the separating axis test
   instead, which `Polyhedron::of` takes only at an even scale.

Add to the suites what found this: `Hull` beside `Round` and `Pill`, against a point both ways;
`touching` under bevy's `Transform` with `Config::UNEVEN`; and in `touching`, that a move by nothing
goes no further than 17/16 of the skin and the slack, beyond how deep the two are. `own3d` times these
steps.
