[← Backlog](../BACKLOG.md)

# A polyhedron's cast puts its contact point outside the shapes

At 100 times the cases, 3D's randomized suite fails on three casts against a polyhedron, one in
about 30,000 of each kind: the time is right, and so is the normal, as the plane across it cuts
no more than 1e-6 into the shapes, but the point is up to 0.81 outside them. A game that puts a
spark, a decal or an impulse where two shapes touch puts it off them.

```sh
AUBURN_RANDOMIZED_SCALE=100 cargo test --profile randomized --all-features -p auburn3d \
  --test randomized cast::
```

They fail on #133 too, the same cases with the same answers, so they come from #121's contact
point, `touching`, and not from #134's sweep. #134 fixed two more there, a capsule's casts at rest
against a polyhedron, whose point was 0.89 outside it, by taking two sides as parallel where the
gap between them changes by no more than a rounding along the longer (ninth review).

## The cases

As the suite prints them, `a` moving at `vel` against `b`:

- `Box3d`–`Poly3d` under `ScaleTranslate3d` (`cast::scale_translate3d`): a box of half size
  `(1.3061653, 0.94949937, 1.0309426)` at `(0.9114251, -2.624297, 0.0033640862)`, scale
  `1.3423436`, against the hull of `(-0.39990526, -0.60893565, 0.16287035)`,
  `(-0.23013222, -0.95342636, -0.4998062)`, `(1.5592408, -0.95499873, -1.5914519)` and
  `(-1.1442654, 0.81360227, 1.0557585)` at `(2.594296, 1.3395877, 0.43551564)`, scale
  `2.6344318`, `vel = (1.2753928, 4.1514945, 1.2540207)`. It hits at 0.042623457, as the truth's
  0.0426235, with the normal `(-0.00088, -0.99999964, 0)`, nearly along the box's face, and the
  point `(3.5320642, -1.1735058, -1.1311541)`, 0.81 outside `a` and 0.35 outside `b`.
- `Poly3d`–`Poly3d` under `Transform3d` (`cast::transform3d_rigid`): `a`, a thin prism of 8 points,
  against a prism of 10, `vel = (-2.0837212, -6.1491995, 5.8632946)`:
  the point is 3.4e-2 outside `b`.
- `Poly3d`–`Poly3d` under a mirrored bevy `Transform` (`cast::bevy_transform_mirrored`): a wedge
  of 6 points against a hull of 6, `vel = (0, 8.5432205, 0)`: the point is 3.2e-3 outside `a`.

The suite prints each one's vertices and transformations in full, for a regression test of each
in `tests/polyhedra.rs`.
