# Backlog

## Now

1. Release 0.7.9 on crates.io, which breaks nothing: a ball's and a capsule's `collides` and
   `penetrates` against a polyhedron, exact (#123).
1. The randomized suite's truth for a polyhedron, cheaper. Since #117, 3D's suite takes most of
   CI's test job, 130 to 233 s of 4.5 to 7.5 minutes, where it took 23 s on Linux before, and a
   polyhedron's pairs take 87% of its slowest test, `toi_and_exit` under `Transform3d`: most of
   it a ball's and a capsule's sweeps, each of 328 depths, a point's nearest over every triangle,
   a six-sided face's 20 among them, and a segment's distance from every edge, the faces'
   diagonals among them (seventh review).

## Later

### Base layer and upkeep

- [Performance](backlog/performance.md): GJK, EPA and the casts that have no formula.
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
- Playground in 3D. Drawing a `Poly3d` takes its faces, which its hull finds and doesn't keep
  (seventh review).
- Playground: polygons other than regular ones, with vertices to drag. Only convex ones:
  `Poly2d::new` panics on others in debug builds, until it takes any points, as below.
- With the next release that breaks the API: `Poly2d` takes any points, as the hull of them, as
  `Poly3d` does, and gives its vertices by `vertices()`, in order around it, where a game reads
  and writes them as the public field `points`, in the order it listed them (seventh review).
- The docs say that the queries, being generic, compile at the opt-level of the game's crate that
  calls them, not at the one it sets for its dependencies: the city's bake of 30 million rays
  took 6.6 s at 0, and 0.8 at 1 or 3 (its `FRICTION.md`).
- `Shape2d`'s and `Shape3d`'s docs show a game's enum of them and polygons, `Shape(Shape2d)` and
  `Poly(Poly2d)`, which implements `support` and `primitive` by two arms each, in about 20 lines
  (seventh review).
- Save a playground scene as a PNG (egui_kittest snapshots), so an agent can look at a
  failing randomized case.
- glam 0.33, as bevy 0.20 takes, and 0.34 only once bevy depends on it: auburn's own glam is
  0.32, so a game on glam alone converts its vectors into auburn's. It breaks the API, as a
  `Vec2` and a `Vec3` are glam's: with the next release that does, and none for it alone.
  `forge deps` reports "Cargo.toml would have to change" (fifth review). glam 0.34.3 is out, and
  bevy 0.20.1 still takes 0.33 (sixth review).
- no_std. Tried and reverted in 2024; the CI no-std job exists but is skipped. Low priority.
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
  A ball could go as its center and radius, as the casts do.
- A point or a ball against a turned box takes up to 1.3 times the formula's time (#70).
  `toi` of a point takes 1.2 times in 2D, 4.9 ns against 4.1, and 1.3 in 3D, 11.3 against 8.8,
  where it also checks whether the box turns and whether the velocity is at rest, and
  `toi_and_exit` 1.25 times in 3D, 14.2 against 11.4 (#78). `penetrates` of a ball takes 1.24
  times in 3D, 14.9 against 12.0: the center goes into the box's frame twice, for the overlap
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
- Through `Shape2d`, `Shape3d` or a game's enum, the basic pairs' `collides` is a call, which LLVM
  leaves out of line: it takes 2.1 to 2.5 ns at `Vec2`, to their own types' 1.0 to 1.2, and 2.3
  to 2.8 at `Vec3`, to 1.2 to 1.4, where LLVM picks the pair by jump tables (#115). So is 2D's
  `penetrates`, which hands back its `Option<Vec2>` through memory, read across the stores: a
  point's takes 6.1 ns against a ball, to 3.1. Inlined for those shapes alone, by an `if const` in
  `Collider::collides`, they took 0.2 to 0.4 ns less, and it moved ten of the basic pairs' loops
  (#94).
- Through `Shape2d`, 2D box–box `cast` under `Transform2d` takes 45.1 ns, to its own types' 34.7,
  and point–box and box–box `toi` at `Vec2` 3.2, to 1.8 and 2.2; through `Shape3d`, 3D's casts of
  a point take 1.2 to 1.5 times their own types' time, a call each (#94). 2D's casts have the
  other pairs of `Shape2d`s inline, where 3D's hand them out of line: with them inline, a
  `Shape3d`'s point–ball `toi` at `Vec3` took 7.5 ns, to 6.4 (#115).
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
  center, and under a turn, both ends turn, after a test of whether the turn is none. The test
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
- `diff-loops.py` reads the assembly of a build of its own, with `--emit=asm`, which can differ
  from the binary the benchmark runs: in #123, the binary called a `&mut` closure's shim for each
  of a polyhedron's faces, out of line, and box–rock `penetrates` took 340 ns, to 322, where the
  script's build had it inlined and found only a register moved. Read the loops from the
  benchmark's own binary, by `objdump -d`, or find which flag makes them differ.

### Above the base layer, once it's right

- Projectiles: a range they don't overshoot, and continuous collision for fast ones, at no
  cost in speed.
- Tilemap collision.
- A character controller, in 2D or 3D. The city's walker (`crates/walker/src/body.rs` in its
  repo) is one, on `move_and_slide`, where it grows first: it stands on the ground by a cast
  down, steps up stairs by three moves and a cast, and stands at the edge of a ledge (fifth
  review). It rides movers and is pushed by them, by a `move_and_slide` in each one's frame. It
  still pins #93's auburn, and keeps twice the skin clear by its own reckoning, where
  `move_and_collide` (#100) would keep it (sixth review).

## Done

- The seventh review, of the API and the choices since #109: 2D and 3D match but for `Poly2d`'s public `points`, which goes behind `vertices()` with the next release that breaks the API, #121's and #123's agreement between `collides` and the other queries is worth what it costs at `Vec3`, and 3D's randomized suite, which takes most of CI's test job since #117, goes cheaper next (#124)
- A ball's and a capsule's `collides` and `penetrates` against a polyhedron, exact: the separating axis test of the ball's center or the capsule's segment, and GJK's distance where that is outside it. `penetrates` takes 0.09 to 0.19 times its time, 0.08 to 0.48 times parry's, and agrees with the randomized suite's truth to 1.2e-6 of the shapes' size, where EPA was off by up to 2.4e-3 (#123)
- Released 0.7.8 on crates.io, which breaks nothing: a polyhedron's separating axis test, against a point, a box, a segment and another of up to 256 pairs of edge directions (#121) (#122)
- A polyhedron's separating axis test: `Poly3d` against a point, a box, a segment and another polyhedron, up to 256 pairs of edge directions, as two ramps or a box and a rock. A point's queries take 32 to 91 ns, from 51 to 682, and a box's casts against a ramp 0.12 to 0.22 times their time, 0.23 to 0.62 times parry's. The randomized suite has polyhedra with faces of more than three corners (#121)
- `polyhedra3d`, a benchmark of `Poly3d`'s pairs next to parry's `ConvexPolyhedron`, the numbers before its separating axis test: a ramp and a rock against a point, a ball, a box, an upright capsule and another of their kind. auburn's casts match the randomized suite's truth on every pair, where parry's are off by up to 1.2e-3 (#120)
- Released 0.7.7 on crates.io, which breaks nothing: `Poly3d`, a convex polyhedron, the hull of the points it is made of (#117) (#118)
- `Poly3d`, a convex polyhedron, the hull of the points it is made of, in any order, as 2D's `Poly2d`: every query takes it through support functions, as a game's own shape, with its volume and bounding box, and the randomized suite checks its pairs at 20 times the cases (#117)
- Released 0.7.6 on crates.io, which breaks nothing: `Shape3d`, any of auburn3d's built-in shapes, as 2D's `Shape2d` (#115) (#116)
- `Shape3d`, any of auburn3d's built-in shapes, as 2D's `Shape2d`, for a game with 3D shapes of more than one kind: `enums3d` holds its pairs in it, and `penetrates` and the casts hand the other pairs of such shapes out of line, as `collides` does, so the basic pairs in it take 0.96 to 1.5 times their own types' time, but for `collides`, a call, up to 2.0 (#115)
- Released 0.7.5 on crates.io, which breaks nothing: 2D's `move_and_slide` stops a slide that turns the move back, as 3D's does, so a ball comes to rest at the bottom of a valley (#113) (#114)
