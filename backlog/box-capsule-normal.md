[← Backlog](../BACKLOG.md)

# A box's corner at a capsule's side, beside its end: the end's normal

A `Box3d` that moves up to a `Capsule` many times its size can hit it by a normal whose plane cuts
into the capsule. At 1000 times the cases, 12 of 600,000 such scenes of 3D's `moves` tests did, by
up to 52 skins (eighteenth review). At 20 times, one of `moves::transform3d_10_times`'s 2000 does,
by 3.1 skins, since a mover that touches goes no nearer, which changed where each scene's ten moves
go: so that pair's test is ignored there,
`moves::transform3d_10_times_of_a_box3d_at_a_capsule`.

```sh
AUBURN_RANDOMIZED_SCALE=20 cargo test --profile randomized --all-features -p auburn3d \
  --test randomized -- --ignored --exact moves::transform3d_10_times_of_a_box3d_at_a_capsule
```

## The scene

The move is the same to the bit on 0.7.62, and `cast` has the same normal to 1e-4:

```rust
let a = Box3d::new(Vec3::new(0.36986378, 0.2013586, 0.14826642));
let ta = Transform3d {
    translation: Vec3::new(-0.30667555, -2.5671887, 1.2798512),
    rotation: Quat::from_xyzw(-0.27983883, -0.30309632, 0.6007569, 0.68477297),
    scale: 1.0,
};
let b = Capsule::new(
    Vec3::new(1.7896824, -17.42632, 5.502448),
    Vec3::new(1.7896824, 11.598551, 5.502448),
    2.8411903,
);
let tb = Transform3d {
    translation: Vec3::new(9.457433, -12.192066, 3.212698),
    rotation: Quat::from_xyzw(0.33982083, 0.33743617, 0.8409197, -0.2520172),
    scale: 0.76669776,
};
let vel = Vec3::new(1.9291722, 4.761095, -0.2290936);
// The hit is at 0.00057595223, by the normal (-0.7208766, -0.6900106, 0.06498009).
a.at(&ta).move_and_slide([b.at(&tb)], vel, 0.030422918);
```

By `f64`, the time is right: the box's corner `(+, -, -)` is 1.003 skins from the capsule then, the
skin being 1/256 of the box's least half size, 5.8e-4. The corner is over the capsule's core 2.4e-4
from its first end, of 22.25, so what it meets is the side, whose normal is square to the core. The
hit's normal is the end's instead, from the core's end to the corner to 8e-7, and 1.1e-4 rad from
square. The capsule is 150 times as long as the box's least half size, so its far end is 2.4e-3
further along that normal than the near one, and 1.8e-3 past the plane across it through the corner,
3.1 skins, which is what the test counts.

It is the flaw of [a ball's or a capsule's `cast` against a polyhedron's edge](poly-capsule-normal.md),
the other way round: of a side and an end that a corner meets within a rounding of the same moment,
the normal is to be the one that has the shapes the further apart.

## What to do

1. Find where a box's `cast` against a capsule takes the end's normal for a corner within a rounding
   of where the side begins, and take the side's there. Time `own3d` and the capsule's casts before
   and after, as `CLAUDE.md` says of a change to the casts.
2. A regression test of the scene, nudged as `CLAUDE.md` says, and the ignored test's pair put back
   into `moves::transform3d_10_times`. Then the pair's `moves` tests at 1000 times the cases, for the
   other 11.
