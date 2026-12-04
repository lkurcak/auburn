# Backlog

## Now

1. A collider's bounding box, in 2D and 3D, exact for each shape and from the support function
   for a game's own, so that a game's own grid of cells takes any shape: the owner's city works
   out its capsule's by hand (its `FRICTION.md`).

## Later

### Base layer and upkeep

- More shapes: a 3D convex hull/polyhedron shape, and a `Shape3d` enum.
- Cleanup: remove the commented-out code and the duplicated iteration constants. In 2D's casts,
  `pair_with_capsule`'s docs and the module's still say that its name moves the basic pairs'
  loops, which #82 ended.
- `diff-loops.py` lists a function as changed where only its blocks' numbers did: it takes a
  label's function number out, `.LBB12_66` as `.LBB_66`, but not its block's. Across #87, 3D
  box–box `collides` under `Transform3d`, out of line, differs from `main`'s only by `.LBB_66`
  for `.LBB_65`. Numbering the blocks in the order they come would take that out.
- American spelling throughout: `centre` is still in identifiers, such as the `centre` fields of
  the casts' `Rect` and `Cuboid`, and in older comments.
- [Performance](backlog/performance.md): GJK, EPA and the casts that have no formula.
- [Docs: missing docs, and older ones in another voice](backlog/docs.md)
- Playground: the platformer's character clings to a wall, sliding down it no faster than
  `WALL_SLIDE`, only while the wall is beside its lower half, as a jump off it needs since #55.
  Now any wall that stops it slows its fall, though only its upper half is beside it, as below
  the end of a wall that hangs down (owner, 2 Dec 2026).
- Playground: one-way platforms in the platformer, which the character jumps up through and
  lands on. A game passes such a platform to `move_and_slide` only once the character's bottom
  is above its top: if it takes more than that filter, the base layer is missing something
  (owner, 2 Dec 2026).
- Playground: step through GJK and EPA, drawing the simplex and the polytope at each
  iteration. Needs hooks in the algorithms.
- Playground in 3D.
- Playground: polygons other than regular ones, with vertices to drag. Only convex ones:
  `Poly2d::new` panics on others in debug builds.
- Save a playground scene as a PNG (egui_kittest snapshots), so an agent can look at a
  failing randomized case.
- glam 0.34, only once bevy depends on it. `forge deps` reports "Cargo.toml would have to change".
- no_std. Tried and reverted in 2024; the CI no-std job exists but is skipped. Low priority.
- `pin-project-lite` 0.2.18 in `Cargo.lock` is yanked, which `cargo publish` warns of: the
  playground's eframe and bevy take it. `cargo update -p pin-project-lite` takes 0.2.19.
- `cargo test --no-default-features --features bevy` doesn't compile: `tests/randomized` in both
  crates imports `glam` directly. CI doesn't run that combination.
- With `--all-features`, cargo warns that the optional `glam` dependency is unused in both crates,
  because bevy's `Vec3` wins (cargo's `unused_dependencies` lint).
- On steps shorter than about 1/1000 s, `move_and_slide` finds what a character touches where
  `vel` would take it into the skin, well ahead along a floor: at 10,000 steps a second, a
  character of size 0.5 running at 5 under gravity 30 stops hitting a floor 0.2 before its end,
  and on and off up to it, and the hit can name the next tile, with a point below the character.
  A query of what it touches now gives seams' rounded corners as contacts instead (#56).
- At a seam of a tiled floor, a ball's hit on a shallow path can come from the next tile's
  rounded corner instead, by rounding, with its normal turned by up to 3e-4 rad, and its point
  as far below the floor: on 1 step in 10,000 at 10,000 steps a second. Boxes don't show it.
- 2D's `move_and_slide` has no guard against a slide that turns the move back, as 3D's has
  (#93): a ball that falls between two slopes more than a right angle apart slides on up the
  second, where 3D's stops it in the gutter between them, keeping only what goes along it. Whether
  2D should stop there too: a ball would come to rest in a valley at once, where now it goes up
  the far side and back, step by step.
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
- [3D ray cast stalls short of the set](backlog/ray-cast-near-miss.md): two boxes with only a
  support function, turned different ways, part 0.06 late, as two `Box3d`s did at 1000 times
  the cases before they had the separating axis test (#67).
- `penetrates` through EPA, for a ball under an uneven scale or a curved shape of the game's
  own, is off on the curve by about the square root of EPA's tolerance: up to 3e-3 rad in 2D.
  A ball could go as its centre and radius, as the casts do.
- A point or a ball against a turned box takes up to 1.3 times the formula's time (#70).
  `toi` of a point takes 1.2 times in 2D, 4.9 ns against 4.1, and 1.3 in 3D, 11.3 against 8.8,
  where it also checks whether the box turns and whether the velocity is at rest, and
  `toi_and_exit` 1.25 times in 3D, 14.2 against 11.4 (#78). `penetrates` of a ball takes 1.24
  times in 3D, 14.9 against 12.0: the centre goes into the box's frame twice, for the overlap
  test and for the way out, as LLVM doesn't share a value computed behind `local`'s branch on
  whether the box turns. `collides` of two balls takes 1.23 times under `Transform2d`, 1.22 ns
  against 0.99, and under `Transform3d`, 1.52 against 1.24 (#78). Taking the sign of the
  velocity rather than its reciprocal in the slab test (#66) made 2D point–box `toi` under
  `Transform2d` 0.35 ns slower, with the pairs in turn, and four other casts against turned
  boxes as much faster.
- `cast` of a point or a ball against a ball branches first on whether the point is in the
  ball, for the normal it gives then, where `toi` picks its time by a select (#71): 2D
  ball–ball `cast` takes 15.0 ns at `Vec2` and 15.8 under `Transform2d`, against the formula's
  14.7 and 14.8, where `toi` takes 7.9 and 9.3.
- 2D ball–box `cast` takes 1.1 times the formula's time, 18.9 ns against 17.2 at `Vec2` and
  23.3 against 21.2 under `Transform2d`, and 2D ball–ball `penetrates` under `Transform2d` 1.13
  times, 7.8 against 6.9 (#71).
- Through `Shape2d` or a game's enum, the basic pairs' `collides` is a call, which LLVM leaves out
  of line: it takes 2.1 to 2.5 ns at `Vec2`, to their own types' 1.0 to 1.2. So is 2D's
  `penetrates`, which hands back its `Option<Vec2>` through memory, read across the stores: a
  point's takes 6.1 ns against a ball, to 3.1. Inlined for those shapes alone, by an `if const` in
  `Collider::collides`, they took 0.2 to 0.4 ns less, and it moved ten of the basic pairs' loops
  (#94).
- Through `Shape2d`, 2D box–box `cast` under `Transform2d` takes 45.1 ns, to its own types' 34.7,
  and point–box and box–box `toi` at `Vec2` 3.2, to 1.8 and 2.2; through a game's enum, 3D's
  casts of a point take 1.2 to 1.4 times their own types' time, a call each (#94).
- A 2D capsule at `Vec2` is slower than the formula, most in `collides` and `cast`, where the
  way out and the contact point were calls in #76: `collides`, a call in the benchmarks' loops,
  takes 4.3 ns against a box, 6.3 against a capsule and 5.3 against a segment, to the formula's
  1.4 to 1.5, and `cast` 35.9, 35.8 and 45.9, to 13.5, 15.6 and 17.8. `toi` takes 18.1, 18.5 and
  21.0, to 10.2, 13.6 and 14.9, and `penetrates` 1.2 to 1.8 times the formula's time. A ball's
  `collides` against a capsule takes 3.1, to 1.4 (#85, #88).
- A ball's `collides` against a 2D segment along an axis takes 2.2 ns at `Vec2`, to the formula's
  1.3, where its other queries take less than the formula's: LLVM leaves it a call, with a copy
  of the formula for each of the segment's boxes, and the segment's form is two ends about an
  origin, as for a ray. Inlined, with the box known not to turn and no test of whether it lies
  along an axis, it took 1.9. Under a `Transform2d`, turned, `collides` takes 8.5 to 2.4,
  `penetrates` 14.6 to 8.9, and the casts up to 1.2 times the formula's time, `cast` 28.9 to
  24.6 (#88).
- A ray against a 2D segment is still slower than the formula in `toi`, 3.8 ns to 2.5 at `Vec2`
  and 5.8 to 3.2 under `Transform2d`, and turned in `collides` and `penetrates`, 2.5 to 1.4: a
  segment's form is two ends about an origin, where the formula's is a half vector about a
  centre, and under a turn, both ends turn, after a test of whether the turn is none. The test
  of whether a cast is at rest costs 0.5 ns of `toi` (#86). Inlined, the cold path along the
  segment's line, which takes its arguments in registers, took `toi` at `Vec2` to 3.64 ns, from
  3.87, `toi_and_exit` to 3.64, from 4.07, and `cast` to 9.35, from 9.93 (fourth review).
- A ball against a turned 3D segment takes 4 to 5 times the formula's time, `collides` 38.3 ns to
  7.8 and `toi` 62.4 to 23.0, where along an axis at `Vec3` it takes 4.7 and 20.3, to 3.7 and
  17.9: a segment along none of its frame's axes is a box turned by a quaternion of its own
  (#77) (#85).
- A box against a segment along an axis is still slower than the formula at positions, in
  `collides`, 2.0 ns to 1.1 in 2D and 2.9 to 1.4 in 3D, and `toi`, 5.4 to 2.1 and 6.1 to 3.4, and
  3D's `penetrates`, 4.8 to 3.3, where `cast` and `toi_and_exit` take no longer than the formula:
  the formula takes a box's center and half size, where the queries find them from the segment's
  ends, and test whether it lies along an axis and whether the box turns (#87).
- A box against a segment along no axis, or turned, takes the polygons' separating axis test, out
  of line: under `Transform2d`, `collides` takes 30.7 ns and `toi` 84.7, and under `Transform3d`
  34.9 and 78.0, against 2.0 and 5.4, and 2.9 and 6.1, along an axis at positions. In 2D they
  take up to 1.3 ns longer than before #87, for its test. A test of their own, as two turned
  boxes have (#72, #67), could give them a formula.
- A 2D capsule against a shape turned another way, or a polygon, casts through support
  functions (#76): against a box, `toi` takes 317 ns and `cast` 607, against parry's 652 and
  654, against a capsule 306 and 554, against 973 and 944, and against a segment 305 and 459,
  against 527 and 534. `collides` and `penetrates` take the separating axis test, 70 and 134 ns
  against a box (#85). A test of their own, as two turned boxes have (#72), could give them a
  formula.
- A point or a ball meets a 3D capsule's box of no width at its rounded edges, out of line in
  `rounded_edges_touch`, on nearly every path (#77): at `Vec3`, ball–capsule `toi` takes
  37.5 ns, `cast` 49.3 and `toi_and_exit` 64.0, to the formula's 24.9, 30.3 and 31.0, and two
  upright capsules' 36.5, 52.5 and 66.5, to 25.4, 32.6 and 31.1, where an upright capsule's
  against a box takes 26.9, 37.5 and 44.5 (#85). `capsule_touch`, along the capsule's axis,
  could answer directly.
- A 3D capsule against a box, a segment or a capsule turned another way (#77): `collides` and
  `penetrates` against a box take 409 and 405 ns, against parry's 333 and 2481, by GJK's
  distance where the segment is outside the box, and the casts go through support functions:
  against a box, `toi` takes 1471 ns and `cast` 2441, against parry's 3058 and 3089, against a
  capsule 997 and 1473, against 5492 and 5450, and against a segment 758 and 880, against 1479
  and 1449 (#85). A test of their own, as two turned boxes have (#67), could give them a
  formula.
- Two 3D segments that are parallel, or that move in the plane of both, cast through support
  functions (#75): as rods end to end, or a plank that falls flat onto a floor, they hit within
  1e-5 of the time. A point along a segment's line has a formula of its own.
- A formula for a 3D ball's casts against a box in the benchmarks, through the rounded box's
  edges and corners, so that they check auburn's against one, as for the other basic pairs. An
  upright capsule's casts against a box or a segment at `Vec3` are the same rounded box's, and
  have none either (#85).
- At 1000 times the cases, `cast::transform2d_huge` fails on two `Poly2d`s some 10,000 across:
  the cast's point is 82 outside `a` and 2.7e-3 outside `b`, at the right time, though the line
  across the normal cuts only 1.9e-3 into them. It fails on `main` too (#72).

### Above the base layer, once it's right

- Projectiles: a range they don't overshoot, and continuous collision for fast ones, at no
  cost in speed.
- Tilemap collision.
- A character controller, in 2D or 3D.

## Done

- The basic pairs held in `Shape2d` or a game's own enum take their own types' formulas: each query hands two points, balls or boxes that `primitive` gives to itself, with colliders of their own types, behind an `if` on constants that leaves it out of every other pair's code. 2D box–box `collides` at `Vec2` takes 2.3 ns, from 13.8, to their own types' 1.0, and `toi` 3.2, from 21.7, and 3D box–box `toi` at `Vec3` 4.4, from 21.1, to 3.7; most queries take 0.9 to 1.4 times their own types' time. `enums2d` and `enums3d` time them, and the basic pairs' loops are `main`'s (#94)
- 3D `move_and_slide`, as 2D's, with the same skin and `Slide`, but on along the crease where two obstacles meet, and stopping where a slide would turn the move back, as in a corner of three. An upright capsule walks up a curb half its radius high by its rounded bottom in one move a step, and a game steps up what is taller from the hits' normals, as a test shows. A capsule walking 20,000 steps through a city of its own never ends up inside anything, and takes about 10 ms in a release build. The `cast` docs say that a shape that touches another hits it at 0, moving away or along (#93)
- Released 0.7.0 on crates.io: the basic pairs by their shapes' types, and transformations that never turn by type, so that no other pair's code reaches the basic pairs' loops, and `Shape`, `Transformation2d` and `Transformation3d` are no longer dyn compatible (#82 to #84). The hidden constants that pick a query's path are sealed, and `Rotation2d::radians` is `from_angle` (#91). Since 0.6.0, a ray against a 2D segment, and a box or a 2D ball against a segment along an axis, go by the formula (#86 to #88), and the benchmarks time segments and capsules, and `diff-loops.py` says which loops a change moved (#81, #85) (#92)
- The API before 0.7.0: the hidden constants that pick a query's path, `Shape::BASIC`, `BOX` and
  `SEGMENT`, and `TURNS`, are of a type a game can't name, so its own shapes and transformations
  keep the defaults, which are always right, and auburn is free to change them. `Rotation2d` is
  made from an angle by `from_angle`, not `radians`. The benchmarks' loops are `main`'s (#91)
- The fourth review, before 0.7.0: of the API, the hidden constants, which a game's own shapes can
  set, are sealed next, and `Rotation2d::radians` becomes `from_angle`. The pairs by type (#82 to
  #84) kept the basic pairs' loops as they were through #86 to #88, but through `Shape2d` those
  pairs take up to 14 times their own types' time. The timings the notes and the backlog give
  still hold, within 5%, and a rare path kept as a call, as #86's, still costs 0.2 to 0.4 ns
  (#89)
- A ball against a 2D segment along x or along y: whether it lies along either is one comparison,
  where `Rect::along` branched on each axis, which a level's segments split evenly, and a capsule's
  box takes it too. `collides` takes the box that doesn't turn by a copy of the formula of its
  own. At `Vec2`, a ball's `collides` against a segment takes 2.2 ns, from 8.7, to the formula's
  1.3, and its other queries less than the formula's: `toi` 15.0, from 20.4, to 19.2. A capsule's
  `collides` against a segment takes 5.3, from 11.5, and against a box 4.3, from 7.0. The basic
  pairs' loops are `main`'s (#88)
- A box against a segment along an axis by two boxes' formula, in 2D and 3D, taken first by a
  hidden constant, `Shape::SEGMENT`, so that no other pair's code has the test: at positions,
  `collides` takes 2.0 ns in 2D and 2.9 in 3D, from 25.0 and 18.1, `toi` 5.4 and 6.1, from 59.2
  and 56.3, and `cast` and `toi_and_exit` no longer than the formula. Any other box and segment
  goes out of line, as before, and the basic pairs' loops are `main`'s (#87)
- A ray against a segment, in 2D: a point is on a segment by a cross product of zero and between its ends, as in 3D, for `collides`, `penetrates` and the casts at rest, and a moving point's crossing picks its answer by a select, with the path along the segment's line out of line and cold. At `Vec2`, `collides` and `penetrates` take 1.1 ns, from 15.9 and 16.9, as the formula, `toi` 3.8, from 17.1, to its 2.5, and `toi_and_exit` and `cast` 4.0 and 9.7, from 17.5 and 18.8, under its 5.0 and 12.8. On a slope, `penetrates` gives no move, where it gave 3e-8. The basic pairs' loops are `main`'s (#86)
- Segments and capsules in the benchmarks: `segments2d` and `segments3d` time a ray against a segment, in 2D, a ball and a box against a segment, a ball against a capsule, and a capsule against a box, a segment and a capsule, at positions and turned, next to parry and a formula wherever there is a short one. They are binaries of their own, so that the basic pairs' has none of their code, as rustc splits a crate into units of code generation by size, and `diff-loops.py` diffs all four. Where parry alone is off, on 29 of their answers, the first of each kind checked in `f64`, `compare` says so rather than stopping. That moved 22 of the basic pairs' loops once, by registers: 3D box–box `cast` under `Transform3d` takes 227 ns, from 219, and `toi_and_exit` 137, from 141 (#85)
- Transformations that never turn, by type, in 2D: `Vec2` and `ScaleTranslate2d` say so by `Transformation2d::TURNS`, and points, balls, segments, capsules and polygons that they are never boxes, by `Shape::BOX`. Each query takes two boxes turned different ways first, as 3D's do, so their arms left the shared matches, and `toi_and_exit`'s span and the contact point are inlined: two turned boxes take 34.7 ns in `cast`, from 38.7, and 16.1 in `toi`, from 18.6. That moved 15 of the other basic pairs' loops once, by registers and layout, and they time as `main`'s. `Transformation2d` is no longer dyn compatible, for 0.7.0 (#84)
