[← Backlog](../BACKLOG.md)

# 3D's ray cast takes a sliver's normal from its long edges

The twelfth review cast a game's own curved shapes through the support functions alone from far
away, as the randomized suites' `far` tests cast every pair (`check::far`): a ball and a capsule
that implement `Shape` by their support functions and nothing else,

```rust
struct Round(f32);
impl Shape for Round {
    fn support(&self, dir: Vec3) -> Vec3 {
        dir.normalize_or_zero() * self.0
    }
}

struct Pill(Capsule);
impl Shape for Pill {
    fn support(&self, dir: Vec3) -> Vec3 {
        let c = self.0;
        let end = if dir.dot(c.b - c.a) >= 0.0 { c.b } else { c.a };
        end + dir.normalize_or_zero() * c.radius
    }
}
```

with `Sample::geometry` the truth's sphere and capsule, against every shape and each other, at
`Vec3` and under `Transform3d`, at 1000 times the cases.

- **2D's all pass**, and so do 3D's pairs whose set is a ball, or has a radius of its own to round
  by: a `Round` against a point, a ball, a box, a capsule, a polyhedron or another, and a `Pill`
  against a ball, a box, a capsule, a polyhedron or another.
- **3D's pairs whose set is a capsule with no radius to round by miss the slack:** a `Round`
  against a segment, either way round, 52 to 65 of 100,000 at each transformation, a `Pill`
  against a point, 48 and 54, a `Round` against a `Pill`, 19 and 13, and a `Pill` against a
  segment, 1. Each enters early, from 10 away, by up to twice the slack, 2e-5 of how far the
  shapes reach together and 8 roundings of how far it came: 1.03e-4, where the slack is 7.6e-5.
  So the support points' rounding needs no term of its own from far away: these miss by the
  shapes' size, from the nearest of the distances.

## Why

GJK's support points pile up near the touch, and on a capsule's side they come from both of its
ends, so the simplex has slivers: two points 0.02 to 0.04 apart and one 2 to 3 away. A face's
normal is the cross product of the edges at its first corner, which for a sliver is often the far
one, and the two long edges are then nearly parallel: in `f32`, the normal turns by enough to put
the ray's point on the wrong side of the face.

- A `Pill` against a point, the capsule from (-1.4393613, -0.4073673, -1.3272396) to
  (0.587532, 1.3496745, 0.7365986), radius 1.6138351, at (-3.7795446, 4.2114387, 8.644733), the
  point at (0.8205991, 1.0682516, 0.49605227), `vel` (3.8903525, -2.7976313, -6.078788): the
  entry is 1.0679181, where the capsule's own formula has 1.0679324, the shapes 1.03e-4 apart.
  `contains_origin` takes the ray's point as inside a tetrahedron whose four points are on the set
  to 7e-7, though it is 2.28e-4 outside the face of the first three, by the normal at the first
  corner, which `f32` puts at -1.51e-4. By the normal at either of the other two, `f32` puts it at
  2.274e-4.
- A `Pill` against a point, the capsule from (-0.6513758, 0.18563089, -1.4774413) to
  (0.28677645, -0.83233523, 1.040487), radius 0.74782586, at (-1.4374076, 12.691003, -1.7899119),
  the point at (0.53777003, 2.6093946, -1.6594985), `vel` (1.3356357, -6.041072, 0.21598868): the
  entry is 1.4802865, to 1.4802997, the shapes 7.3e-5 apart. `nearest_on_triangle` puts the ray's
  point 1.876e-5 from a sliver, within the ray cast's tolerance, where it is 1.563e-4 from its
  plane: by the normal at either near corner, `f32` puts it at 1.565e-4 and 1.558e-4.

## What to do

- Take each face's normal from the corner across from its longest edge, in `nearest_on_triangle`
  and `contains_origin`, so that one of the two edges is the short one: the cross product is then
  good to a rounding of the face's size.
- Put a game's own ball and capsule, by their support functions alone, into both suites: the `far`
  tests above, and the casts' and `penetrates`' checks, where a curved shape's normal, which no
  check samples now, is under Later.
- Time what takes 3D's ray cast: `polyhedra3d`'s two rocks, and `segments3d`'s box against a
  turned segment.
