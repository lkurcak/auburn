[← Backlog](../BACKLOG.md)

# A capsule at rest deep in a turned 3D box: the contact point 1.27 outside it

Found by the tenth review, with 3D's randomized suite at 1000 times the cases:

```sh
AUBURN_RANDOMIZED_SCALE=1000 cargo test --profile randomized --all-features -p auburn3d --test randomized -- cast::bevy_transform_at_rest
```

One case of 299,796. #145's code gives the same answer, so it is older than #146 to #154.

- A capsule of radius 5.26 in the world, its segment about 6 long, overlaps a thin box, about 1.9
  by 0.9 by 8.4, by 2.51, each turned another way. `cast` at rest gives the right normal and
  depth: the plane across the normal, once the capsule has moved out by the depth, cuts 2.8e-4
  into them, within the suite's slack of 2e-3. But its point is on the box, 9e-7 outside it, and
  1.27 outside the capsule, 600 times that.
- That pair's point is `capsules::contact_point`, through `hit_by_cores`' path at rest: the
  segment moved back towards the box by the radius, less the depth, and
  `segment_contact_point` against the box. Where to look first: whether the segment, moved,
  meets the box where the way out's separating axis says, as a segment far longer than the
  box is thin crosses it.

The case, as the suite gives it:

```text
a = Capsule { a: Vec3(0.29489943, 1.2814798, -0.49675098), b: Vec3(-0.7762989, -0.29699618, 0.36152354), radius: 1.7574216 } at Transform { translation: Vec3(-2.9295409, -0.68369484, 2.117876), rotation: Quat(-0.2024912, 0.2353717, 0.7799119, -0.5434472), scale: Vec3(2.990559, 2.990559, 2.990559) }, b = Box3d { half_size: Vec3(0.37920013, 0.17606923, 1.7175235) } at Transform { translation: Vec3(1.7629395, -1.4098241, -0.07909155), rotation: Quat(-0.17212348, -0.63880235, -0.585009, 0.4691158), scale: Vec3(2.4385712, 2.4385712, 2.4385712) }, vel = Vec3(0.0, 0.0, -0.0)
got Contact(Some(CastHit { time: 0.0, normal: Vec3(-0.5009184, -0.32911715, 0.8004765), point: Vec3(2.6367075, -5.6308146, -0.11212325) }), Some(0.0)), depth 2.514071: the plane across the normal cuts 2.816e-4 into them, the point is 1.272e0 outside a and 9.191e-7 outside b, and 0.000e0 from where they touch
```

Both are bevy `Transform`s, of an even scale: a regression test takes them as they are, behind
`#[cfg(feature = "bevy")]`, as `tests/regressions.rs` does for its bevy cases.
