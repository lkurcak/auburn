# Backlog

## Now

1. A script that diffs each benchmark loop's assembly with a ref's, as #72 to #77 did by hand with
   the commands under Benchmarks in `CLAUDE.md`: which loops a change moved, and how.
1. [The pairs by their shapes' types](backlog/pairs-by-type.md). rustc leaves out the other arm
   of an `if` on a constant once a function is monomorphized. So a query that picks its path by
   the shapes' types would never have the other pairs' code in the basic pairs' loops, where it
   moved them in #72, #76 and #77.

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
- Segments and capsules in the benchmarks, next to parry and the formula. Timed once by hand, in
  2D: a ray's `toi` against a segment takes 17.4 ns, against the formula's 15.8 and parry's
  27.2, and its `cast` 18.8, against 16.1 and 28.3. A box's `toi` takes 64 ns, against parry's
  257, and its `collides` 25, against 120 (#74). In 3D, turned, a segment's `toi` against a box
  takes 87 ns, against parry's 525, and against a segment 46, against 248 (#75). In 2D, at
  `Vec2`, an upright capsule's `toi` against a box takes 18.6 ns, against the formula's 17.2 and
  parry's 608, and a ball's against a segment 15.7, against 18.9 and 371 (#76). In 3D, at
  `Vec3`, an upright capsule's `toi` against a box takes 20.6 ns, against parry's 1216, and
  turned, a ball's against a segment 63.5, against 1236 (#77). parry's `penetrates` of two
  capsules is short where their ends meet, on 3 pairs of 1024 at `Vec2`, as of a capsule and a
  box turned different ways on 4: compare with the formula there. In 3D, parry's casts have a
  capsule touch a segment that it misses by 4e-5, and its `toi_and_exit` a ball that overlaps a
  segment never touch it (#77).
- A 2D capsule at `Vec2` is slower than the formula in `collides`, `penetrates` and `cast` (#76):
  `collides` takes 3.7 ns against a ball, 5.9 against a box and 11.1 against a capsule, to the
  formula's 1.3 to 1.6, `penetrates` 12.7, 18.9 and 19.0, to 9.5, 13.6 and 8.3, and `cast`
  24.5, 36.5 and 39.6, to 17.6, 12.9 and 15.1, where the way out and the contact point are
  calls. `toi` is within 1.4 ns of it, but for two capsules: 20.6, to 13.7.
- A 2D capsule against a shape turned another way, or a polygon, casts through support
  functions (#76): against a box, `toi` takes 314 ns and `cast` 582, against parry's 608 and
  591, and against a capsule 293 and 518, against 766 and 784. `collides` and `penetrates` take
  the separating axis test, 74 and 138 ns against a box. A test of their own, as two turned
  boxes have (#72), could give them a formula.
- A point or a ball meets a 3D capsule's box of no width at its rounded edges, out of line in
  `rounded_edges_touch`, on nearly every path (#77): at `Vec3`, ball–capsule `toi` takes
  28.3 ns, `cast` 38.2 and `toi_and_exit` 49.4, where an upright capsule's against a box takes
  20.6, 33.1 and 32.7. `capsule_touch`, along the capsule's axis, could answer directly.
- A 3D capsule against a box, a segment or a capsule turned another way (#77): `collides` and
  `penetrates` against a box take 406 and 410 ns, against parry's 271 and 1048, by GJK's
  distance where the segment is outside the box, and the casts go through support functions:
  against a box, `toi` takes 1376 ns and `cast` 1975, against parry's 1491 and 1506, and
  against a capsule 724 and 884, against 1480 and 1488. A test of their own, as two turned
  boxes have (#67), could give them a formula.
- Two 3D segments that are parallel, or that move in the plane of both, cast through support
  functions (#75): as rods end to end, or a plank that falls flat onto a floor, they hit within
  1e-5 of the time. A point along a segment's line has a formula of its own.
- A formula for a 3D ball's casts against a box in the benchmarks, through the rounded box's
  edges and corners, so that they check auburn's against one, as for the other basic pairs.
- At 1000 times the cases, `cast::transform2d_huge` fails on two `Poly2d`s some 10,000 across:
  the cast's point is 82 outside `a` and 2.7e-3 outside `b`, at the right time, though the line
  across the normal cuts only 1.9e-3 into them. It fails on `main` too (#72).

### Above the base layer, once it's right

- Projectiles: a range they don't overshoot, and continuous collision for fast ones, at no
  cost in speed.
- Tilemap collision.
- A character controller, in 2D or 3D.

## Done

- Released 0.6.0 on crates.io: one path for each public type (#73), 2D and 3D segments and capsules, and rays as a point's cast (#74 to #77), and the API the third review settled, with `Shape2d`'s `const fn` constructors and bevy's `Transform` in 2D as in 3D (#78, #79). Since 0.5.0, the basic pairs branch only where the formula does (#66, #70, #71), and two boxes turned different ways have a test of their own, in 2D and 3D (#67, #72) (#80)
- The API before 0.6.0: `Shape2d`'s constructors are `const fn` and take what the shapes' `new` take, so `box2d` takes a `Vec2` half size, and the platformer's statics call them. With `bevy`, 2D converts a `Transform2d` into bevy's `Transform` as 3D does, with a z scale of 1, and the `Isometry2d` conversion went. `Quat` went from auburn2d's root with `Rotation2d`'s quaternion methods, and `Rotation2d::from_cos_sin` came in. A bevy `Transform` turned off the z axis converts into its turn about z, of unit length. The cast docs say, in both crates, that a point that crosses a segment enters and exits it at once, and 2D's `Segment` and `collides` say what 3D's do. The 2D benchmarks' code is `main`'s (#79)
- The third review of the public API, and of what #69 to #77 chose. Under Now, before 0.6.0: `Shape2d::box2d` takes a `Vec2` as `Box2d::new` does, 2D converts into bevy's `Transform` as 3D does, auburn2d's `Quat` gives way to `Rotation2d::from_cos_sin`, and the cast docs say that a point that crosses a segment enters and exits it at once. Then the release, a script that diffs the benchmark loops, and the pairs by their shapes' types: once a function is monomorphized, rustc leaves out the arm of an `if` on a constant, so the other pairs' code, which moved the basic pairs' loops in #72, #76 and #77, would never reach them. The basic pairs time as #71 and #72 left them (#78)
- A 3D `Capsule` from `a` to `b` in its own frame, with a radius, in the prelude. A point, a ball, and a capsule against a box, a segment or a capsule turned the same way go by the formula of a ball against a box, as a ball against a segment now does, whose `toi` takes 63.5 ns from 567, turned. Turned another way, `collides` and `penetrates` are exact, by the segments' nearest points, or the separating axis test and GJK's distance against a box, and the casts go through support functions, which at rest take `collides`' answer. The randomized suite has capsules in every pair and passes at 100 times the cases. The basic pairs' loops are `main`'s (#77)
- A 2D `Capsule` from `a` to `b` in its own frame, with a radius, in the prelude and `Shape2d`, and in the platformer. A point, a ball, and a capsule against a box, a segment or a capsule turned the same way go by the formula of a ball against a box, as a ball against a segment now does, whose `toi` takes 15.7 ns from 235. Other pairs take the separating axis test with the radii, and the casts support functions, which at rest take `collides`' answer, as a ball's against a polygon now does. `move_and_slide` grows a box into a rounded box, with a capsule's casts. The randomized suite has capsules in every pair and passes at 20 times the cases. The basic pairs' loops are `main`'s, but for three `collides` reordered, which take as long (#76)
- A 3D `Segment` from `a` to `b` in its own frame, in the prelude. Against a box, it takes the separating axis test on six axes, in the box's frame, which shares the turned boxes' sweeps. A point or a segment touches one only where it is on it; moving, a point's path through one hits it within rounding, and a segment hits one at the moment it sweeps across it. A ball's casts against it, and two parallel segments', go through support functions. The randomized suite has segments in every pair, against an exact sweep of a segment across another, and passes at 20 times the cases. The basic pairs' loops are `main`'s (#75)
- A 2D `Segment` from `a` to `b` in its own frame, in the prelude and in `Shape2d`. A point or a segment moving against one goes by where their lines cross: the polygons' test took that moment across two flat slabs, which rounding put apart, and missed. Other pairs take it as a polygon of two vertices. A ray is a point's cast, as both crates' `cast` docs now say, and rustdoc finds `cast` by `ray`. The randomized suites have segments in every pair, against an exact sweep of a point across a segment. The basic pairs' loops are `main`'s (#74)
- One path for each public type: the shapes and `Primitive` in `shape`, the transformations in `transformation`, and 2D's rotation at the root beside `Vec2`, renamed from `Rotor2d` to `Rotation2d`. The modules of one type, or of trait impls alone, are private. `auburn2d::Vec3` and `Box2d`'s corners went, as nothing used them. 2D and 3D alike: 3D's prelude has `Quat`, `ScaleTranslate3d` has `with_scale` and `with_translation`, the transformations' constructors are `const fn` in both, and 2D's types no longer multiply by reference (#73)
- Two 2D boxes turned different ways have a test of their own, from `b`'s frame: `a`'s centre in two boxes that don't turn, one along each box's axes, so that each query is the point–box formula twice. `collides` takes 3.8 ns, `penetrates` 15.4, `toi` 18.5, `cast` 39.7 and `toi_and_exit` 16.3, from 28.3, 55.7, 85.3, 139 and 83.2 through the polygons' test, against parry's 35.7, 236, 323, 330 and 475. It is inlined, as out of line the boxes reached it through memory and stalled. The other pairs' loops are `main`'s, but for a move fewer in five `penetrates`, and the order of some instructions or constants in four others. Two loops that are `main`'s to the byte take 0.5 ns more, where they landed (#72)
- Branches the formula doesn't take: `penetrates` against a box tests the least depth once and picks the face by a select, the casts against a ball branch only on whether the path misses and pick the rest by selects, and `toi` against a ball is `toi_and_exit`'s entry. 3D point–box `penetrates` at `Vec3` takes 2.2 ns from 7.6, against the formula's 2.3, 3D box–box 7.5 from 16.0 (8.3), 2D ball–ball `toi` 7.9 from 13.3 (13.6), and 3D point–ball `toi_and_exit` 5.5 from 12.0 (5.4). The rare paths stay inlined: as a call, they still cost up to 4 ns (#71)
- The benchmarks draw the pairs in an order that never comes round again: the branch predictor learned 1024 pairs in turn, 8192 as well, and a table of 64 orders of them in part, as far as where the loop landed let it. A branch on the pairs costs what it would in a game: 3D box–box `penetrates` at `Vec3` takes 15.9 ns and the formula's 8.2, run after run, where they took 6.4 and 1.7, and a query that doesn't branch on them about 0.2 ns more. auburn is slower than the formula where it branches more, which Now has (#70)
