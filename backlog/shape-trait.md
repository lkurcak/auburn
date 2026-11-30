# One trait for a shape

From the API review (#57). A shape of the game's own implements two traits: `Shape`, whose one
required method is `area` (`volume` in 3D), which no query calls, and `Support`, which every
query needs. `examples/triangle-shape.rs` says of the first "required for all shapes" and of
the second "the only shape-specific code needed". Every bound in both crates reads
`S: Shape + Support`.

In both crates:

- `Shape` gets `support`, its one required method, and the `Support` trait and the `property`
  module go. A collider's support function in world space, which the tests call, becomes
  `Collider::support`.
- `area` and `volume` leave the trait, and stay as methods of the built-in shapes.
- `Primitive`'s and `Shape::primitive`'s docs say they are "for the casts": since #42,
  `collides` and `penetrates` read them too.
- 3D's `Point`, `Ball` and `Box3d` derive `Default`, as 2D's do.

In 2D:

- `Poly2d::new` takes an `Arc<Vec<Vec2>>`, so every caller writes `Arc::new(vec![..])`, and
  `support` goes through two pointers. It takes `impl Into<Arc<[Vec2]>>` instead, which a
  `Vec`, an array and a slice are, and `points` is an `Arc<[Vec2]>`.
- `examples/triangle-shape.rs` is from before the formulas: rewrite its comments and what it
  prints for one trait.

No query's code changes, only its bounds.
