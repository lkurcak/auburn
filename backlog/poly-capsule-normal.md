[← Backlog](../BACKLOG.md)

# A ball's or a capsule's `cast` against a polyhedron's edge, its normal off

At 200 times the cases, `cast::vec3_tiny` gets 1 `Poly3d`–`Capsule` cast of 59,938 wrong, and
`cast::bevy_transform_and_transform3d` 1 `Capsule`–`Poly3d` of 59,958, on 0.7.47 (25 Dec 2026):

```sh
AUBURN_RANDOMIZED_SCALE=200 cargo test --profile randomized --all-features -p auburn3d \
  --test randomized -- --exact cast::vec3_tiny cast::bevy_transform_and_transform3d
```

Before the suites drew walls whose sides are nearly parallel faces, which changed their cases, it
was 1 of `cast::vec3_and_transform3d`'s, found on 21 Dec 2026, which passed at 20 times and at 1000.
Those don't draw the same cases as 200, so neither a pull request's run nor a review's need find
one. It was the same on 0.7.40 (5627ff5), and `Simplex::quick` has no part in it. The case, as the
suite printed it:

```text
a = Poly3d { vertices: [Vec3(0.8466431, -0.49536777, 1.5023704), Vec3(-1.1013713, 1.0465535, 0.62920713), Vec3(-0.86635876, 0.13499326, 2.4874148), Vec3(1.0382509, -1.1721015, 2.4813948), Vec3(2.2799773, -1.2315462, -1.293022), Vec3(1.3513612, -1.3463986, 2.1281168)], volume: 1.0604678, .. } at Vec3(-1.8827373, -1.8951924, 2.2526789)
b = Capsule { a: Vec3(0.15770704, -0.09685391, -1.9764585), b: Vec3(0.15770704, -0.09685391, 1.11724), radius: 0.7272037 } at Transform3d { translation: Vec3(-0.37877154, -2.8430343, -1.024116), rotation: Quat(-0.13205357, -0.95831555, -0.1622017, 0.19463785), scale: 0.8520215 }
vel = Vec3(0.0, -6.5815945, 0.0)
got Contact(Some(CastHit { time: 0.03653407, normal: Vec3(0.58996993, 0.21902214, 0.7771517), point: Vec3(0.39724004, -3.367191, 0.95965683) }), Some(0.03653407))
want (entry, exit) = Some((0.03653427527370603, 0.09197661383472022))
the plane across the normal cuts 2.076e-3 into them, the point is 8.860e-8 outside a and 3.411e-7 outside b, and 0.000e0 from where they touch
```

The time is right, 2.1e-7 early, and the point is on both shapes. The normal is what is off:
moved to where they touch, the plane across it cuts 2.076e-3 into them, where the `base` tests
allow 2e-3.

At 1000 times the cases, since the suites draw walls whose sides are nearly parallel faces, 8 more
are so, one in each of 8 pairs of a ball or a capsule and a `Poly3d`, of 300,000 casts each, in
`cast::vec3`, `transform3d`, `scale_translate3d`, `bevy_transform` and three more. They are on
ordinary hulls, and the same to the bit with that change's fix as without: the time and the point
are right, and the normal 4e-4 to 1.2e-3 rad from the nearest one that has the shapes only touch.
Two of them, a ball's, 1.9 times past the slack, and a capsule's:

```text
a = Poly3d { vertices: [Vec3(-0.77851224, 1.7843462, -1.115842), Vec3(1.6980712, -1.6048782, 2.023818), Vec3(-1.382521, 1.9000837, -1.9067934), Vec3(1.2660787, -1.3001575, 0.8990477), Vec3(1.3478339, -2.3242688, 2.051579)], volume: 0.69198257, .. } at Transform3d { translation: Vec3(-2.1531672, 1.49792, -1.8697575), rotation: Quat(0.0, 0.0, 0.0, 1.0), scale: 1.0 }, b = Ball { radius: 0.30120024 } at Transform3d { translation: Vec3(0.917222, -0.6254492, -0.74089384), rotation: Quat(0.0, 0.0, 0.0, 1.0), scale: 1.0 }, vel = Vec3(6.3208256, -3.4808223, 1.6550431)
a = Capsule { a: Vec3(0.3254801, -0.075908944, 0.57011545), b: Vec3(0.11286117, -0.096068576, 0.24724326), radius: 1.7310344 } at Vec3(-1.0685549, 1.12183, 0.6516104), b = Poly3d { vertices: [Vec3(2.447189, -2.8328032, 1.7885075), Vec3(0.36253995, 3.2280436, -0.06321216), Vec3(2.4831948, 1.0727531, 1.2666657), Vec3(-1.5224631, -0.69310504, -0.2968346)], volume: 0.19838141, .. } at Vec3(1.4983554, 2.06847, -1.8126372), vel = Vec3(0.0, 0.0, -3.6330414)
```

That is about the square root of a rounding, by which `SegmentIn::edges_touch` says an end's or a
corner's touch turns the normal where rounding puts it before the sides': it then takes whichever
has the shapes the further apart, but only against the sides', and `PointIn`'s, a ball's, not at
all. That is where to look first.

## A ball's, traced

Against a polyhedron 100 times its size, the same is worse, as the edge is longer. A move's ball, 1 of
2000 at 20 times the cases, for which `moves::vec3_100_times_of_a_ball_at_a_poly3d` is ignored
(29 Dec 2026):

```rust
let a = Ball::new(1.6588705);
let ta = Vec3::new(3.8825018, 2.3049672, 1.7536209);
let b = Poly3d::new([
    Vec3::new(4.8802795, -229.62257, 314.38132),
    Vec3::new(-48.581333, -147.17764, -216.70125),
    Vec3::new(-22.688305, -128.81087, -267.14023),
    Vec3::new(147.15208, -357.17764, -83.69147),
]);
let tb = Vec3::new(-144.69188, 358.6782, 85.76784);
let vel = Vec3::new(1.4303559, -2.405465, 7.0273623);
// Its normal is (0.85421735, 0.48275754, -0.1930233), the way to the ball from the corner.
a.at(&ta).move_and_slide([b.at(&tb)], vel, 0.20634936);
```

It comes up to the edge between the last two corners, 339 long, 4.0e-3 from the last. By `f64`, its
center is 1.6655832 from the edge and 1.6655880 from the corner, so it touches the two within a rounding
of the same moment, and `point_edges_touch` has the corner first. The way from there is 1.8e-3 rad from
the edge's, whose length has the plane across it cut 0.57 into the polyhedron, 88 skins. The capsule's
way would do for it: of a side and a corner within a rounding of each other, the one whose normal has
the shapes the further apart.

## At 1000 times the cases

What the eighteenth review's run of the whole suite found of it, beside the 8 casts above (31 Dec 2026):

- A ball that moves up to a `Poly3d` 100 times its size hits it by a normal whose plane cuts in by up to
  1055 skins, in 4 of 100,000 scenes.
- A ball's or a capsule's move up to a `Poly3d` of its own size or 10 times it has 5 more, by a quarter
  of a skin to 7.
- A `Poly3d` cast at a capsule from 1000 away: its plane cuts 3.4e-3 into the two, 1 of the `far` tests'
  scenes, which found none before. Of 2000 starts within 0.01 of that one, 40 cut 2.4e-3 or more, up to
  6.8e-3, and 44 on 0.7.57: not new, only drawn.

## What to do

1. Take a ball's normal so, and a capsule's end's, and time a ball's casts against a ramp, whose
   edges and corners are found with no branch: a regression test of one of each, in
   `tests/regressions.rs`, and `moves`' ignored test put back into `vec3_100_times`.
   A box's sweep of a capsule's segment had the same, the other way round, a box's corner at a
   capsule's side beside its end, and asks no longer which touches tie: it holds the first touch to
   how far apart its normal has the two, the radius for the right one, and short of that by more than
   its tolerance takes the way between their nearest points (`Core::touch_by_nearest` in
   `turned_capsules.rs`). A tie by time missed a path that grazes, whose touches are a rounding over
   its slant apart. Here, the way between the nearest points is GJK's, as `way_out` takes it.
2. Run that test's pairs at 200 times the cases again, and the whole of both suites at a scale
   between a pull request's 20 and a review's 1000, to see what else those two miss.
