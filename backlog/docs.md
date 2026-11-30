# Docs

- Document the undocumented public items and add `#![warn(missing_docs)]`. There were 95 (2D)
  and 79 (3D) before the API review (#57), which takes the query traits and several modules
  away: count them again first.
- Older doc comments are in another voice from the queries': `Collider`'s own ("A collision
  primitive consisting of…", "the more ergonomic `.at()`"), `Collider::new`, each shape's `at`,
  and `Rotor2d`'s ("avoiding issues like gimbal lock (though less relevant in 2D)"). Rewrite
  them as the queries' are: what it is and what it gives, in plain words.
