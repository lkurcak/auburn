[← Backlog](../BACKLOG.md)

# Docs

- Document the undocumented public items and add `#![warn(missing_docs)]`: 43 in 2D, with
  `bevy` or without, since `Shape2d`'s constructors have docs (#79), and 32 in 3D: 47 and 32 at
  the third review (#78), from 38 and 25 at #73, as the segments' and capsules' fields and
  variants came undocumented, 47 and 31 at the second review, and 95 and 79 before the first.
  Among them `Shape::at`, `Point`, `Shape2d` itself,
  `Primitive`'s variants, the shapes' fields, and `Transform2d`'s and `Transform3d`'s
  constructors. Counted by `cargo rustc -p auburn2d --lib -- -W missing_docs`, and the same at
  the sixth review: everything added since has docs.
- Older doc comments are in another voice from the queries': `Collider`'s own ("A collision
  primitive consisting of…", "the more ergonomic `.at()`"), `Collider::new`, each shape's `at`,
  and `Rotation2d`'s ("avoiding issues like gimbal lock (though less relevant in 2D)"). Rewrite
  them as the queries' are: what it is and what it gives, in plain words.
- 20 examples import `Vec2` or `Vec3` beside the prelude, which has it, as the front pages' don't:
  `Collider`'s methods in both crates, `Rotation2d`, `ScaleTranslate2d` and 2D's shapes.
