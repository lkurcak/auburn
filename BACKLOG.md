# Backlog

## Now

1. A box against a segment along an axis by two boxes' formula: it takes the polygons' separating
   axis test, out of line, and at `Vec2`, `collides` takes 24.9 ns to the formula's 1.1, and
   `toi` 59.7 to 2.1, and at `Vec3` 18.2 to 1.4 and 56.2 to 3.4 (#85).
1. A ball against a 2D segment along x or along y, as a level's floors and walls, as fast as the
   formula: `collides` takes 8.7 ns to 1.3, where against an upright capsule it takes 3.0 to 1.4:
   its loop has 15 jumps to the capsule's 3, among them equality tests on floats, as
   `Rect::along` makes on which axis a segment lies along, which these pairs split evenly. A
   capsule's `collides` against a segment takes 11.5 to 1.5 (#85).
1. [Fourth review: the API, and what the pull requests since #78 chose](backlog/fourth-review.md),
   before 0.7.0.

## Later

### Base layer and upkeep

- More shapes in the enums: `Poly2d` in `Shape2d`; a 3D convex hull/polyhedron shape and a `Shape3d` enum.
- Cleanup: remove the commented-out code and the duplicated iteration constants.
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
- A 2D capsule at `Vec2` is slower than the formula, most in `collides` and `cast`, where the
  way out and the contact point were calls in #76: `collides` takes 3.8 ns against a box, 6.4
  against a capsule and 11.5 against a segment, to the formula's 1.4 to 1.5, and `cast` 35.8,
  36.2 and 49.3, to 13.6, 15.6 and 18.2. `toi` takes 18.4, 19.7 and 25.5, to 10.2, 13.8 and
  15.0, and `penetrates` 1.2 to 2 times the formula's time. A ball's `collides` against a
  capsule takes 3.0, to 1.4 (#85).
- A ray against a 2D segment is still slower than the formula in `toi`, 3.8 ns to 2.5 at `Vec2`
  and 5.8 to 3.2 under `Transform2d`, and turned in `collides` and `penetrates`, 2.5 to 1.4: a
  segment's form is two ends about an origin, where the formula's is a half vector about a
  centre, and under a turn, both ends turn, after a test of whether the turn is none. The test
  of whether a cast is at rest costs 0.5 ns of `toi` (#86).
- A ball against a turned 3D segment takes 4 to 5 times the formula's time, `collides` 38.3 ns to
  7.8 and `toi` 62.4 to 23.0, where along an axis at `Vec3` it takes 4.7 and 20.3, to 3.7 and
  17.9: a segment along none of its frame's axes is a box turned by a quaternion of its own
  (#77) (#85).
- A 2D capsule against a shape turned another way, or a polygon, casts through support
  functions (#76): against a box, `toi` takes 317 ns and `cast` 607, against parry's 652 and
  654, against a capsule 318 and 551, against 973 and 944, and against a segment 305 and 459,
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

- A ray against a segment, in 2D: a point is on a segment by a cross product of zero and between its ends, as in 3D, for `collides`, `penetrates` and the casts at rest, and a moving point's crossing picks its answer by a select, with the path along the segment's line out of line and cold. At `Vec2`, `collides` and `penetrates` take 1.1 ns, from 15.9 and 16.9, as the formula, `toi` 3.8, from 17.1, to its 2.5, and `toi_and_exit` and `cast` 4.0 and 9.7, from 17.5 and 18.8, under its 5.0 and 12.8. On a slope, `penetrates` gives no move, where it gave 3e-8. The basic pairs' loops are `main`'s (#86)
- Segments and capsules in the benchmarks: `segments2d` and `segments3d` time a ray against a segment, in 2D, a ball and a box against a segment, a ball against a capsule, and a capsule against a box, a segment and a capsule, at positions and turned, next to parry and a formula wherever there is a short one. They are binaries of their own, so that the basic pairs' has none of their code, as rustc splits a crate into units of code generation by size, and `diff-loops.py` diffs all four. Where parry alone is off, on 29 of their answers, the first of each kind checked in `f64`, `compare` says so rather than stopping. That moved 22 of the basic pairs' loops once, by registers: 3D box–box `cast` under `Transform3d` takes 227 ns, from 219, and `toi_and_exit` 137, from 141 (#85)
- Transformations that never turn, by type, in 2D: `Vec2` and `ScaleTranslate2d` say so by `Transformation2d::TURNS`, and points, balls, segments, capsules and polygons that they are never boxes, by `Shape::BOX`. Each query takes two boxes turned different ways first, as 3D's do, so their arms left the shared matches, and `toi_and_exit`'s span and the contact point are inlined: two turned boxes take 34.7 ns in `cast`, from 38.7, and 16.1 in `toi`, from 18.6. That moved 15 of the other basic pairs' loops once, by registers and layout, and they time as `main`'s. `Transformation2d` is no longer dyn compatible, for 0.7.0 (#84)
- Transformations that never turn, by type, in 3D: `Vec3` and `ScaleTranslate3d` say so by a hidden constant, `Transformation3d::TURNS`, and points, balls, segments and capsules that they are never boxes, by `Shape::BOX`. Each query takes two boxes turned different ways first, after an `if` on both, so rustc leaves the separating axis test out of every other pair's code, and it is inlined: two turned boxes take 32.7 ns in `collides`, from 35.6, and 219 in `cast`, from 231. Only their loops changed, and ball–box `penetrates` by a register. `Transformation3d` is no longer dyn compatible, for 0.7.0 (#83)
- The basic pairs by their shapes' types: each query takes points, balls and boxes against each other by a path of their own, which it picks by an `if` on a hidden constant, `Shape::BASIC`, that rustc resolves before LLVM sees the code, so the other pairs' code never reaches theirs. Renaming `pair_with_capsule` and making 3D's `capsules::toi` `#[inline]`, which moved their loops in #76 and #77, left all 284 as they were. The split moved 16 loops once, 2D casts but for one, which time as `main`'s, 2D box–box `cast` at `Vec2` in half the instructions. A capsule's arms are back in 2D's shared matches, and its `collides` takes 3.4 to 6.8 ns, from 4.1 to 10.8. `Shape` is no longer dyn compatible, for 0.7.0 (#82)
- `benches/diff-loops.py` diffs each benchmark's loop with a commit's, `main`'s by default, and says which loops a change moved and how: their instructions, jumps and calls, the instructions that came or went, and the functions they call that changed, auburn's out-of-line ones included. It finds each loop from its pair's `queries`, as LLVM merges loops that are the same, and writes them by benchmark id for `diff -r` and `llvm-mca`. It finds what #72 and #76 found by hand, and that #77 changed what two turned 3D boxes' casts call out of line, though not their loops (#81)
- Released 0.6.0 on crates.io: one path for each public type (#73), 2D and 3D segments and capsules, and rays as a point's cast (#74 to #77), and the API the third review settled, with `Shape2d`'s `const fn` constructors and bevy's `Transform` in 2D as in 3D (#78, #79). Since 0.5.0, the basic pairs branch only where the formula does (#66, #70, #71), and two boxes turned different ways have a test of their own, in 2D and 3D (#67, #72) (#80)
- The API before 0.6.0: `Shape2d`'s constructors are `const fn` and take what the shapes' `new` take, so `box2d` takes a `Vec2` half size, and the platformer's statics call them. With `bevy`, 2D converts a `Transform2d` into bevy's `Transform` as 3D does, with a z scale of 1, and the `Isometry2d` conversion went. `Quat` went from auburn2d's root with `Rotation2d`'s quaternion methods, and `Rotation2d::from_cos_sin` came in. A bevy `Transform` turned off the z axis converts into its turn about z, of unit length. The cast docs say, in both crates, that a point that crosses a segment enters and exits it at once, and 2D's `Segment` and `collides` say what 3D's do. The 2D benchmarks' code is `main`'s (#79)
- The third review of the public API, and of what #69 to #77 chose. Under Now, before 0.6.0: `Shape2d::box2d` takes a `Vec2` as `Box2d::new` does, 2D converts into bevy's `Transform` as 3D does, auburn2d's `Quat` gives way to `Rotation2d::from_cos_sin`, and the cast docs say that a point that crosses a segment enters and exits it at once. Then the release, a script that diffs the benchmark loops, and the pairs by their shapes' types: once a function is monomorphized, rustc leaves out the arm of an `if` on a constant, so the other pairs' code, which moved the basic pairs' loops in #72, #76 and #77, would never reach them. The basic pairs time as #71 and #72 left them (#78)
- A 3D `Capsule` from `a` to `b` in its own frame, with a radius, in the prelude. A point, a ball, and a capsule against a box, a segment or a capsule turned the same way go by the formula of a ball against a box, as a ball against a segment now does, whose `toi` takes 63.5 ns from 567, turned. Turned another way, `collides` and `penetrates` are exact, by the segments' nearest points, or the separating axis test and GJK's distance against a box, and the casts go through support functions, which at rest take `collides`' answer. The randomized suite has capsules in every pair and passes at 100 times the cases. The basic pairs' loops are `main`'s (#77)
- A 2D `Capsule` from `a` to `b` in its own frame, with a radius, in the prelude and `Shape2d`, and in the platformer. A point, a ball, and a capsule against a box, a segment or a capsule turned the same way go by the formula of a ball against a box, as a ball against a segment now does, whose `toi` takes 15.7 ns from 235. Other pairs take the separating axis test with the radii, and the casts support functions, which at rest take `collides`' answer, as a ball's against a polygon now does. `move_and_slide` grows a box into a rounded box, with a capsule's casts. The randomized suite has capsules in every pair and passes at 20 times the cases. The basic pairs' loops are `main`'s, but for three `collides` reordered, which take as long (#76)
