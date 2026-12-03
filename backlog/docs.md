# Docs

- Document the undocumented public items and add `#![warn(missing_docs)]`: 38 in 2D and 25 in
  3D, with `bevy` or without (3 Dec 2026, #73), from 47 and 31 at the second review and 95 and
  79 before the first. Among them `Shape::at`, `Point`, `Shape2d` and its constructors,
  `Primitive`'s variants, and `Transform2d`'s and `Transform3d`'s constructors.
- Older doc comments are in another voice from the queries': `Collider`'s own ("A collision
  primitive consisting of…", "the more ergonomic `.at()`"), `Collider::new`, each shape's `at`,
  and `Rotation2d`'s ("avoiding issues like gimbal lock (though less relevant in 2D)"). Rewrite
  them as the queries' are: what it is and what it gives, in plain words.
- 20 examples import `Vec2` or `Vec3` beside the prelude, which has it, as the front pages' don't:
  `Collider`'s methods in both crates, `Rotation2d`, `ScaleTranslate2d` and 2D's shapes.
