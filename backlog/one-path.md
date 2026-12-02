# One path for each public type, and 2D and 3D alike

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
in `shape`, the transformations in `transformation`, and `Rotor2d` at the root beside `Vec2`.
The prelude stays as it is. The tests', the playground's and the docs' paths change with it.

## What nothing uses

- `auburn2d::Vec3`: nothing in auburn2d takes or gives one. `Quat` stays, for `Rotor2d`'s
  `from_quaternion` and `to_quaternion`.
- `Box2d`'s `top_right`, `top_left`, `bottom_left` and `bottom_right`: only `From<Box2d> for
  Poly2d` calls them, `Box3d` has none, and a game has `half_size`.

## 2D and 3D alike

- 3D's prelude has no `Quat`, which `Transform3d::from_rotation` and `with_rotation` take, so
  the front page's example imports it beside the prelude. 2D's prelude has `Rotor2d`.
- `ScaleTranslate2d` has `with_scale` and `with_translation`, and `ScaleTranslate3d` neither.
- `ScaleTranslate3d`'s constructors and `Transform3d::from_translation` are `const fn`, and
  2D's aren't.
- 2D's transformations and `Rotor2d` also multiply by reference, both sides, and 3D's only by
  value. They have been `Copy` since #60, so the references add nothing: 2D's go.
