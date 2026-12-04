# The API before 0.7.0

What the fourth review (#89) found should break with 0.7.0, which already breaks the API: `Shape`,
`Transformation2d` and `Transformation3d` are no longer dyn compatible (#82 to #84). Nothing else
has changed in the public API since 0.6.0 but four hidden constants, which this item seals.

## Seal the hidden constants

`Shape::BASIC`, `Shape::BOX`, `Shape::SEGMENT` and `TURNS`, in both crates, are `#[doc(hidden)]`,
but a game's own shape or transformation can set them, and can see them in rustdoc's source.
They say which path a query takes, not what a game means: each fast path since #82 added one, and
the next may add another or merge them, as into one set of what a shape can be. Sealed, that is
free to change in any release, and a game's shapes keep the defaults, which are always right.

- Give each a type that a game can't name: `pub struct Flag(pub(crate) bool)` in a private
  module, `const BASIC: sealed::Flag = sealed::Flag(false)`, read as `S1::BASIC.0`. Checked on
  stable 1.100.1, in a scratch crate: an implementor outside can't write the type, as the module
  is private (E0603), nor leave it to inference (`const BASIC: _`, E0121), and `if const` still
  reads it. A trait can't keep an item from being overridden otherwise.
- Check that every benchmark loop stays `main`'s (`python3 benches/diff-loops.py`), and that
  clippy with `-D warnings` takes the type of no name.
- What a wrong value does today, found by a scratch program in a release build, where the
  `debug_assert`s in `Form::of` are off, on 20,000 random pairs in 2D and 5,000 in 3D: `BOX` or
  `SEGMENT` false on a box or a segment, or `TURNS` false on a `Transform2d` or `Transform3d`,
  give the same answers by a slower path. `BASIC` true on a capsule, which nothing asserts, sends
  its `penetrates` against a ball through EPA, 2.5e-3 off on 1035 of the 20,000 pairs. Sealed,
  only auburn's own shapes set them, and the `debug_assert`s check those.

## `Rotation2d::from_angle`, not `radians`

`Rotation2d` is made from an angle by `radians`, and gives it back by `angle`, beside
`from_cos_sin` and `to_cos_sin`. `Transform2d` takes it by `from_angle` and `with_angle`. One
name for one thing: `Rotation2d::from_angle`, as glam's `Vec2::from_angle` and `Affine2`'s are.
`radians` is bevy's `Rot2`'s name, but auburn2d takes no type of bevy's for its rotation (#68).
The repo calls it in 24 places, the tests' and the playground's among them.
