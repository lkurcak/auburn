[← Backlog](../BACKLOG.md)

# A polyhedron's `cast` onto a capsule, wrong at 200 times the cases

At 200 times the cases, 3D's `cast::vec3_and_transform3d` gets 1 `Poly3d`–`Capsule` cast of
59,934 wrong. It passes at 20 times and at 1000, which don't draw the same cases, so neither a
pull request's run nor a review's finds it. It is the same on 0.7.40 (5627ff5) and since
`Simplex::quick`, found on 21 Dec 2026 beside that change, which it takes none of:

```sh
AUBURN_RANDOMIZED_SCALE=200 cargo test --profile randomized --all-features -p auburn3d \
  --test randomized -- --exact cast::vec3_and_transform3d
```

The case, as the suite prints it:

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

## What to do

1. Find which feature of the polyhedron the capsule's side touches there, and what the cast takes
   for the normal: a regression test of the case, in `tests/regressions.rs`.
2. Run that test's pairs at 200 times the cases again, and the whole of both suites at a scale
   between a pull request's 20 and a review's 1000, to see what else those two miss.
