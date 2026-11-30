# One name for a transformation

From the API review (#57).

## Names, in both crates

- `Collider`'s field `isometry` becomes `transformation`, with the parameter of `Collider::new`
  and of every `at`, the type parameter `I`, and the docs' "a transformation (isometry)".
  `ScaleTranslate2d`, `Transform2d` and bevy's `Transform` scale, so none is an isometry, and
  the trait is `Transformation2d`.
- `Transform2d`'s and `Transform3d`'s fields `pos` and `rot` become `translation` and
  `rotation`, as their own `from_translation` and `with_rotation`, `ScaleTranslate2d`'s field
  and bevy's `Transform` have them.
- `ScaleTranslate2d`, `Transform2d` and their 3D twins become `Copy`: each is a few floats, and
  only `Clone` today. `ScaleTranslate2d::with_scale` and `with_translation` take `self`, as
  `Transform2d`'s do.
- `Pos2d` and `Pos3d` go. Each is "equivalent to" a `Vec2` or a `Vec3`, which is a
  transformation itself, and only the tests use them. The two differ in what they derive and
  convert to.

## The trait, `Transformation2d` and `Transformation3d`

- `inverse` and `compose` leave it. No query calls them: only the default `support_direction`
  calls `inverse`, on every support call (`backlog/performance.md`), and it is right only for
  a uniform scale. A game's own transformation has to write both today. They stay as methods
  of the built-in types, with `Mul`. bevy's `Transform` loses its impls of them, with their
  notes on when they are exact: bevy has its own.
- `support_direction` loses its default, so an implementor writes the transpose, as every
  built-in type does already. Then drop the first note in `backlog/performance.md`.
- `tests/invariants.rs` checks `inverse` and `compose` through the trait: check each type's
  own instead.

No query's answer or code changes.
