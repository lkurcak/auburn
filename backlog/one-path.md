# One path for each public type, a plain name for 2D's rotation, and 2D and 3D alike

From the second review. It breaks paths, so it goes out with the next release that breaks the
API, and comes before the segment and the capsule, so that they land where they belong.

## One path for each type

Each shape and transformation has a public module of its own, so its path is long, or one of
two:

- `auburn2d::shape::ball::Ball`, and so `box2d::Box2d`, `point::Point`, `poly2d::Poly2d` and
  `shape2d::Shape2d` in `shape`, and in 3D `ball::Ball`, `box3d::Box3d` and `point::Point`:
  docs.rs shows `shape` as modules of one type each.
- `transformation` re-exports its types, where `shape` doesn't: `Transform2d` is at
  `transformation::Transform2d` and at `transformation::transform2d::Transform2d`, and so is
  each transformation in both crates.
- `transformation::vec2`, `vec3` and, with `bevy`, `bevy_transform` hold nothing but trait impls:
  empty pages on docs.rs.
- `auburn2d::rotor2d::Rotor2d` is 2D's rotation, where 3D's, `Quat`, is at the crate root.

The modules of one type become private, and each type has one path: the shapes and `Primitive`
in `shape`, the transformations in `transformation`, and 2D's rotation at the root beside
`Vec2`. The prelude keeps what it has, with the rotation's new name. The tests', the playground's and the docs' paths change with it.

## `Rotor2d` is `Rotation2d`

The owner asked whether `Rotor2d` is a good name beside `Quat` (2 Dec 2026). It becomes
`Rotation2d`, in the same change, so that a game's paths and names change once:

- It says what it is in plain words, as a game's author says it, where "rotor" is geometric
  algebra's word. It is the type of `Transform2d`'s `rotation`, which `with_rotation` and
  `from_rotation` take: one name for one thing.
- It ends in `2d`, as auburn2d's own types do: `Box2d`, `Transform2d`.
- Not `Complex`: it is always of unit length, and a type named so promises sums and scaling,
  which would leave it no rotation. nalgebra calls it `UnitComplex`, a mathematician's name.
- `Quat` is glam's name, which auburn3d takes as it is, as a game has its own quaternions
  already. A 2D rotation has no type in glam, so auburn2d names its own. bevy's is `Rot2`, but
  it can't be the same type, as `Vec2` is with the `bevy` feature: bevy's is its own, in
  bevy_math, and glam has none. A `Rot2` of auburn's own beside bevy's would be two types of
  one name. bevy's `Rot2` lists "rotation2d" among its doc aliases, so a bevy user who searches
  for it finds the same word.

## What nothing uses

- `auburn2d::Vec3`: nothing in auburn2d takes or gives one. `Quat` stays, for the rotation's
  `from_quaternion` and `to_quaternion`.
- `Box2d`'s `top_right`, `top_left`, `bottom_left` and `bottom_right`: only `From<Box2d> for
  Poly2d` calls them, `Box3d` has none, and a game has `half_size`.

## 2D and 3D alike

- 3D's prelude has no `Quat`, which `Transform3d::from_rotation` and `with_rotation` take, so
  the front page's example imports it beside the prelude. 2D's prelude has its rotation.
- `ScaleTranslate2d` has `with_scale` and `with_translation`, and `ScaleTranslate3d` neither.
- `ScaleTranslate3d`'s constructors and `Transform3d::from_translation` are `const fn`, and
  2D's aren't.
- 2D's transformations and its rotation also multiply by reference, both sides, and 3D's only by
  value. They have been `Copy` since #60, so the references add nothing: 2D's go.
