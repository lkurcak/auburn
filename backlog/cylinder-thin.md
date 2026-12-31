[← Backlog](../BACKLOG.md)

# A cylinder in a thin box or polyhedron goes out by a face where a shorter way is

Found by the eighteenth review, in 0.7.61, with both randomized suites at 1000 times the cases. At 20
times, as CI runs them, every test of a cylinder's passes, and at 60 `penetrates::cylinder_vec3` has
its first wrong scene.

## What happens

A stick, a `Box3d` of half sizes (0.2, 0.2, 2) turned an eighth of a turn about z, and a
`Cylinder3d` of radius 1 across it, from (0.1, -1.5, 1.4) to (0.1, 1.5, 1.4), so 0.6 in from the
stick's end:

| | 0.7.61 | the shortest |
| --- | --- | --- |
| `penetrates` | (0, 0, 1.6), out by the stick's end | (1.1828, 0, 0), off its edge |
| `cast` at rest, the normal | (0, 0, 1) | (1, 0, 0) |

```rust
let stick = Box3d::new(Vec3::new(0.2, 0.2, 2.0));
let turn = Transform3d::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4));
let cylinder = Cylinder3d::new(Vec3::new(0.1, -1.5, 1.4), Vec3::new(0.1, 1.5, 1.4), 1.0);
let (a, b) = (cylinder.at(&Vec3::ZERO), stick.at(&turn));
a.penetrates(&b); // Some(Vec3(0.0, 0.0, 1.6))
a.cast(&b, Vec3::ZERO); // time 0.0, normal Vec3(0.0, 0.0, 1.0)
```

The way given does free the two: it is longer, here by 35%, and in the suite's scenes by 38% and 68%.
A `cast` from such an overlap has time 0 and that face's normal, whose plane cuts 0.11 to 0.37 into the
two.

At 1000 times the cases, by test:

| | wrong | of |
| --- | --- | --- |
| `penetrates::cylinder_vec3`, a `Cylinder3d` in a `Poly3d` | 40, a scene each way round | 1 million |
| `penetrates::cylinder_transform3d`, the same | 2, one scene | 1 million |
| `penetrates::cylinder_transform3d_far`, the same | 2, one scene | 1 million |
| `cast::cylinder::own_vec3_at_rest`, a `Cylinder3d` and a `Poly3d` | 3 | 299,803 |
| `cast::cylinder::own_vec3`, the same | 1 | 299,615 |

Each one printed has a cylinder along an axis, turned by quarter turns if at all, in a prism. With an end
of the cylinder nudged by 1e-6 the two scenes tried are as wrong, and by 1e-4 they are right.

## Why

`FacePair::now` (`auburn3d/src/interactions/cylinders.rs`) gives the way out by the face that the
cylinder is the least deep in, once what of the cylinder is the deepest in that face is as far in from
every other face as it is deep: a ball of that radius about it is in the shape then, so no way is
shorter. `clip` asks it of a line along the cylinder's side, or a chord of its flat end, slab by slab,
each slab drawn in by `inset`, the depth.

A slab thinner than twice the depth has nothing left in it: `lo + inset > hi - inset`. Where the line
runs along the slab, `slope == 0.0`, the test `d < lo || d > hi` refuses any point, rightly. Where it
crosses the slab, the two crossings are sorted by `min` and `max`, which makes an interval of what lies
between the swapped bounds, so `clip` answers with a middle and `now` with the face. For one point of a
rim, `Part::Point`, `along` is zero and the first test holds, which is why only a cylinder that lies or
stands to within `TOLERANCE` goes wrong.

## The fix tried

In `clip`, after the bounds are drawn in:

```rust
let (lo, hi) = (lo + inset, hi - inset);
if lo > hi {
    return None;
}
```

In a scratch copy of the suite at 1000 times the cases, with it:

| | wrong before | with it |
| --- | --- | --- |
| `penetrates::cylinder*` | 45 | 1 |
| `cast::cylinder::own_vec3_at_rest` | 3 | 0 |
| `cast::cylinder::own_vec3` | 1 | 0 |
| `deep::cylinder*`, `moves::cylinder*` | 2, 2 | the same 2, 2 |

And the stick above is right: (1.1828427, 0, 0) and the normal (1, 0, 0).

It gives up the face's exact answer wherever a slab is thinner than twice the depth, also where the face
was right: a cylinder straight above the middle of that stick's end, 0.8 deep, went out by (0, 0,
0.8000002) and goes out by (4e-6, -1e-6, 0.8000034) with it, by the support functions. A narrower test
that keeps those wasn't looked for.

## What to check

- A regression test of the stick in `tests/cylinders.rs`, by `penetrates`, `cast` at rest and a `cast`
  that starts there, with its position nudged as `CLAUDE.md` has it under Tests, on the branch and on
  `main`.
- The cylinder's tests at 20 times the cases, and its `penetrates`, `cast`, `deep` and `moves` tests at
  1000, which take 14 minutes on 14 threads: none wrong but those below.
- What is left is not this, and under Later: in `penetrates::cylinder_transform3d` a cylinder deep in a
  ball, 1.2% longer than the shortest by EPA, and the 2 of `deep` and the 2 of `moves`.
- `benches` has no `Cylinder3d`: time one on a floor before and after, a wheel's `cast` and its
  `penetrates`, as the test is in the loop over the slabs, and keep it as a benchmark.
- A release, 0.7.62, which breaks nothing, before tarmac takes its wheels from one.
