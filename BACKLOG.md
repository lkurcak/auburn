# Backlog

## Now

1. 3D `cast` in the benchmarks, next to parry and the formula, as 2D's is: points, balls and
   boxes, at `Vec3` positions and turned. And `toi_and_exit`, which is in none, in 2D or 3D,
   though Design has the benchmarks check that the basic pairs keep up with the formula.
1. 3D boxes turned different ways: `collides`, `penetrates` and the casts by the separating
   axis test, as 2D has them. They go through GJK and EPA, at 323, 702 and 2,360 ns (`toi`)
   against parry's 114, 993 and 1,220. `toi` took 2,160 before #45, which changed only where
   the code lands.
1. Segment shape and a ray query API.
1. Capsule shape in 2D and 3D: a segment rounded by a radius, as a ball is a point.

## Later

### Base layer and upkeep

- More shapes in the enums: `Poly2d` in `Shape2d`; a 3D convex hull/polyhedron shape and a `Shape3d` enum.
- Cleanup: remove the commented-out code and the duplicated iteration constants.
- American spelling throughout: `centre` is still in identifiers, such as the `centre` fields of
  the casts' `Rect` and `Cuboid`, and in older comments.
- [Performance](backlog/performance.md): GJK, EPA and the casts that have no formula.
- [Docs: missing docs, and older ones in another voice](backlog/docs.md)
- Playground: step through GJK and EPA, drawing the simplex and the polytope at each
  iteration. Needs hooks in the algorithms.
- Playground in 3D.
- Playground: polygons other than regular ones, with vertices to drag. Only convex ones:
  `Poly2d::new` panics on others in debug builds.
- Save a playground scene as a PNG (egui_kittest snapshots), so an agent can look at a
  failing randomized case.
- glam 0.34, only once bevy depends on it. `forge deps` reports "Cargo.toml would have to change".
- no_std. Tried and reverted in 2024; the CI no-std job exists but is skipped. Low priority.
- `cargo test --no-default-features --features bevy` doesn't compile: `tests/randomized` in both
  crates imports `glam` directly. CI doesn't run that combination.
- `From<Transform2d> for bevy Isometry2d` drops the scale without saying so: document it, or
  convert only when the scale is 1.
- With `--all-features`, cargo warns that the optional `glam` dependency is unused in both crates,
  because bevy's `Vec3` wins (cargo's `unused_dependencies` lint).
- 3D `move_and_slide`, as 2D's (#50, #56): against two obstacles it slides along their crease,
  the cross product of their normals, where 2D stops, and it stops against three.
- On steps shorter than about 1/1000 s, `move_and_slide` finds what a character touches where
  `vel` would take it into the skin, well ahead along a floor: at 10,000 steps a second, a
  character of size 0.5 running at 5 under gravity 30 stops hitting a floor 0.2 before its end,
  and on and off up to it, and the hit can name the next tile, with a point below the character.
  A query of what it touches now gives seams' rounded corners as contacts instead (#56).
- At a seam of a tiled floor, a ball's hit on a shallow path can come from the next tile's
  rounded corner instead, by rounding, with its normal turned by up to 3e-4 rad, and its point
  as far below the floor: on 1 step in 10,000 at 10,000 steps a second. Boxes don't show it.
- `move_and_slide` in the benchmarks: a character running on a floor of tiles, with gravity.
  Measured by hand on a busy machine, a box or a ball standing on the floor and running takes
  about 70 ns a call on one tile and 330 ns on 16, about 7 ns a tile each time it goes through
  them: three times, once to move out of what it starts in, and once for each hit and the
  move after it. Every candidate hit works out its contact point, though only the first
  one's is kept.
- Cast hits through support functions alone, with no ball to round by, as for a ball under an
  uneven bevy scale or a custom curved shape, in 2D and 3D: the normal comes from the ray
  cast's last separating line or plane, so at a curved contact it can be off by about the
  square root of the cast's tolerance. The randomized suites sample no such shape.
- [3D ray cast stalls short of the set](backlog/ray-cast-near-miss.md): at 1000 times the
  cases, two boxes turned different ways get 1 in 300,000 of two checks wrong.
- 3D `toi_and_exit` of a ball against a box through the rounded box, as `toi` has it since
  #45, instead of the ray cast, at about 470 ns: what `toi` took through it before #45, as
  `toi_and_exit` has no benchmark.
- `penetrates` through EPA, for a ball under an uneven scale or a curved shape of the game's
  own, is off on the curve by about the square root of EPA's tolerance: up to 3e-3 rad in 2D.
  A ball could go as its centre and radius, as the casts do.
- `penetrates` of a point or a ball against a turned box takes up to 1.6 times the formula's
  time (2D ball–box under `Transform2d`): the centre goes into the box's frame twice, for the
  overlap test and for the way out, as LLVM doesn't share a value computed behind
  `Rect::local`'s branch on whether the box turns. `toi` takes up to 1.35 times (3D point–box
  under `Transform3d`), where it also checks whether the box turns and whether the velocity
  is at rest.

### Above the base layer, once it's right

- Projectiles: a range they don't overshoot, and continuous collision for fast ones, at no
  cost in speed.
- Tilemap collision.
- A character controller, in 2D or 3D.

## Done

- Released 0.5.0 on crates.io: casts that look only forward, with `toi_and_exit` (#49), 2D `move_and_slide` (#50, #56), and the API the first review settled: the queries as `Collider`'s methods, one `Shape` trait, one name for a transformation, and only what a game calls public (#57 to #62) (#64)
- The front pages: crate-level docs in both crates, and the same examples in the three READMEs, run as doctests: a shape `at` a transformation, each query, and 2D's `move_and_slide`. The `cast` module says that a cast takes a velocity and answers in the unit of time it is per, so a game compares `toi` with its step, as the bullet hell's `hits` and the `toi_and_exit` examples now do. 3D's `collides`, `penetrates` and `toi` have examples (#62)
- Only what a game calls is public: `algorithm` (GJK, EPA and the ray cast) and `interactions` are private in both crates, and 2D's `derive_type::Wrapper`, deprecated since 0.1.0, is gone. `shape_cast` went with them, and 3D's near-miss test of the ray cast is in the crate (#61)
- One name for a transformation: `Collider`'s `isometry` is `transformation`, and `Transform2d`'s and `Transform3d`'s `pos` and `rot` are `translation` and `rotation`. `Transformation2d` and `Transformation3d` ask only for what the queries call: `support_direction` has no default, and `inverse` and `compose` are the built-in types' own methods. The built-in transformations are `Copy`, and `Pos2d` and `Pos3d` are gone: a `Vec2` or a `Vec3` is the same (#60)
- One trait for a shape: `Shape`'s one required method is `support`, and the `Support` trait and the `property` module are gone from both crates. `area` and `volume` are the built-in shapes' own methods, a collider's support function is `Collider::support`, and 3D's shapes derive `Default`. `Poly2d::new` takes a `Vec`, an array or a slice, and its points are an `Arc<[Vec2]>`, one pointer from them where there were two (#59)
- The queries are `Collider`'s methods alone: `Collides`, `Penetrates`, `TimeOfImpact`, `TimeOfImpactAndExit` and `Cast` are gone from both crates, with `relation`, and the methods take another collider, bounding its shape and transformation as `move_and_slide` does. `CastHit` and the casts' conventions are in a public `cast` module, and the docs the traits had are on the methods (#58)
- The first review of the public API, and of what #37 to #56 chose. Before 0.5.0, the queries become `Collider`'s methods alone, a shape one trait and a transformation one name, and GJK and EPA private. The casts keep `vel` alone, `toi_and_exit` its tuple, `penetrates` its name and `move_and_slide` its fixed skin. Through the ray cast, `toi` still looks for the exit, and `toi_and_exit` is in no benchmark: both under Later (#57)
- 2D `move_and_slide` hits the floor that a character stands on on every step that pulls it down, however short: what `vel` would take it into the skin of counts as touching if it is within 1/8 of the skin beyond it, along the contact's normal, and the character moves no nearer. Steps shorter than about 1/700 s, where gravity pulled it in by less than the step back after a hit, missed it: 97% of them at 10,000 steps a second (#56)
- Playground: a jump off a wall needs the wall beside the character's lower half, from its bottom to its center, within 0.175 tiles, where it was 0.15. The box casts its lower half; the ball casts whole and counts only what it touches below its center. Pushing against a wall with only the upper half no longer wall-jumps (#55)
- Playground: the platformer's side panel picks 30, 60, 120 or 240 steps a second, and a jump is as high at each, from 3.73 tiles at 30 to 3.46 at 240. A jump off a wall takes the nearer of two, cast for with `toi` within 0.15 tiles, where it was the left one within 0.2 (#54)
- Playground: the platformer plays in fixed steps of 1/240 s, so a jump is as high, 3.5 tiles, at any frame rate and in slow motion, where it was 2.9 to 3.03 by the frame's length, and its floor contacts no longer flicker in slow motion. A jump next to a wall jumps off it without pushing against it, through `collides`, and the shaft's left wall no longer blocks the way to the right of the level (#53)
