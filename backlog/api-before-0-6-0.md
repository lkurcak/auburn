# The API before 0.6.0

From the third review (#78). 0.6.0 breaks the API with #73's paths, so what else breaks goes in
with it, and the docs that docs.rs shows for it say what the code does.

## What breaks

- `Shape2d::box2d(half_width, half_height)` takes two numbers, where `Box2d::new` takes its half
  size as a `Vec2`. Every other constructor of `Shape2d` takes what its shape's `new` does:
  `ball(radius)`, `segment(a, b)`, `capsule(a, b, radius)`. So `box2d` takes `half_size: Vec2`,
  and `square`'s argument is `half_size`, as `Box2d::square`'s is. The constructors are
  `const fn`, as the shapes' own are, for a `Shape2d` in a `static`: the platformer's statics
  spell out `Shape2d::Box2d(Box2d::new(..))` for want of it. Seven calls of `box2d`, all in the
  tests.
- With `bevy`, 2D converts a `Transform2d` into bevy's `Isometry2d`, which drops the scale
  without saying so, where 3D converts a `Transform3d` into bevy's `Transform`, exactly. 2D
  converts into `Transform` as 3D does, and the `Isometry2d` conversion goes: nothing uses it,
  and it has been there since before #6. The Later item on its dropped scale goes with it.
- auburn2d exports `Quat` at its root only for `Rotation2d::from_quaternion` and
  `to_quaternion`. Nothing calls `to_quaternion`. `from_quaternion` has three callers:
  - bevy's `Transform`, as a transformation;
  - the conversion of a `Transform` into a `Transform2d`;
  - the randomized suite's sampler, which makes a quaternion out of a cosine and a sine only to
    get a `Rotation2d` from them without trigonometry (`z_rotation`).

  A 2D game turns its shapes by angles, or passes bevy's `Transform` as it is. So `Quat` goes
  from auburn2d's root, as `auburn2d::Vec3` did (#73), `to_quaternion` goes, and
  `from_quaternion` is the crate's own. `Rotation2d` gets `from_cos_sin`, the counterpart of
  `to_cos_sin`, as it has `radians` and `angle`, and the sampler calls it. The crate's
  `turning_x_to`, which makes one from a unit vector, is the same function.

## The docs it ships with

- The `cast` module's "Points" section, in both crates, reads as if a point that crosses a
  segment gives `None`: "one that misses it, by more than rounding, gives `None`. So does a point
  that crosses a segment". It enters and exits it at the same moment: `toi_and_exit` gives
  `(t, t)`, as `a_ray_hits_a_wall_from_either_side` in `auburn2d/tests/segments.rs` has it. Each
  case says what it gives.
- 2D's `Segment` and `collides` say less than 3D's about the same rule: a segment has no width,
  so a point touches one only where it is on it, as computed, and two segments only where they
  cross or meet. 2D's say it in 3D's words.
