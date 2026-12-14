# Backlog

## Now

1. A capsule's `cast` against a turned 3D box takes 229 ns under `Transform3d`, from 194 before #165
   forced `segments_way_out` inline: not forced, it takes 194, and two turned capsules' `collides`
   115, to 108 (eleventh review).

## Later

### Base layer and upkeep

- [Performance](backlog/performance.md): GJK, EPA and the casts that have no formula.
- A game's debug build builds auburn with debug assertions, so without its forced inlining, which
  goes by them (`CLAUDE.md`, Tests): with the game's crate at opt-level 1 and its dependencies at
  3, a ray's `toi` against a box takes 29.5 ns in 2D and 26.5 in 3D, 18.7 and 16.3 with the
  inlining forced in a copy of auburn, and 17.8 and 11.8 without the assertions, as the docs
  suggest since #127. A switch of its own, off in the randomized suites' debug builds, would keep
  a game's checks, but forced at opt-level 0, each use carries every arm its pair never takes.
  No game of the owner's needs it: in the city's debug build, the assertions cost its walker
  0.18 µs a step at most (eighth review).
- Playground: step through GJK and EPA, drawing the simplex and the polytope at each
  iteration. Needs hooks in the algorithms.
- Playground in 3D. Drawing a `Poly3d` takes its faces, which its hull finds and doesn't keep
  (seventh review).
- `Poly3d::new` of 100,000 points on a sphere takes 40 s, and of 10,000 0.46, where #117 had 0.55
  and 0.036: `Features::of` looks for each face's normal among every face it kept before (#121),
  which a set of their bits would find at once, as `bends` finds each face's nearest plane by a
  grid.
- Playground: polygons other than regular ones, with vertices to drag. Only convex ones:
  `Poly2d::new` panics on others in debug builds, until it takes any points, as below.
- With the next release that breaks the API: `Poly2d` takes any points, as the hull of them, as
  `Poly3d` does, and gives its vertices by `vertices()`, in order around it, where a game reads
  and writes them as the public field `points`, in the order it listed them (seventh review).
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
  as far below the floor: on 1 step in 10,000 at 10,000 steps a second. Boxes don't show it. At
  60 steps a second, a 3D ball that crosses a seam as it reaches the floor hits the next tile's
  rounded edge first, and then the tile under it, as on 1 of `slide3d`'s 1024 scenes on 16 tiles:
  with the edge's normal turned by 2.1e-4, it keeps 1.1e-4 more speed along the floor (#130). On
  `slide3d`'s slope of prisms, all of whose tops are in one plane, a ball's hit at the seam of a
  cell's two triangles came from the rounded edge of either, with its normal turned by 3e-4 rad,
  on 1 scene of 1024 on 8 prisms, and through the support functions, before #134, by 2e-3 on 2.
- Cast hits through support functions alone, with no ball to round by, as for a ball under an
  uneven bevy scale or a custom curved shape, in 2D and 3D: the normal comes from the ray
  cast's last separating line or plane, so at a curved contact it can be off by about the
  square root of the cast's tolerance. The randomized suites sample no such shape.
- Casts through the support functions come early from far away, by up to 16 roundings of how far
  they came over the cosine of the angle the path meets the shape at: the GJK ray cast stops once
  it is within `Simplex::rounding` of the set, a rounding of its points' and the ray's point's
  distance from where the cast starts. In 2D a segment's cast against a capsule came 113 roundings
  early, 1.35 from 1e5 away and 7.1e-3 from 1e3, and in 3D two polyhedra's 45, where the formulas
  and the separating axis tests come within 7 (eleventh review). Starting the ray where the path
  enters a ball around `b`, as #165's sweep does, would leave a rounding of the shapes' sizes.
  The randomized suites' `far` tests hold those pairs to `Slack::SUPPORT`, 24 roundings and 2e-5 of
  how far the shapes reach together, by the truth's depth, where at 1000 times the cases they come
  within 18 roundings, 27 from 100 away and 81 from 10, and the others to `Slack::EXACT`, 8: a fix
  moves them there.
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
- 3D ball–box `toi_and_exit` takes 1.11 times the formula's time at `Vec3`, 36.8 ns against
  33.1, and 1.18 under `Transform3d`, 45.5 against 38.6, and `cast` 1.05 under `Transform3d`,
  39.0 against 37.2, where `toi` takes 0.89 and 0.96 times and `cast` 0.85 at `Vec3`, with the
  capsules around the edges inline, as the formula has them (#139). An upright capsule's
  `toi_and_exit` against a box takes the same path, 1.24 times the formula's, 40.1 against 32.3.
- An upright 3D capsule's `toi` and `cast` against a box take 1.09 and 1.11 times the formula's
  time at `Vec3`, 25.0 ns against 22.9 and 33.8 against 30.6 (#139), and against a segment 1.11
  and 1.15, 25.0 against 22.6 and 29.6 against 25.8 (#141). Finding its form takes about 0.5 ns of
  that: with no test of whether it is one point or lies along an axis, `toi` against a box took
  24.8, to 25.3. Not the test of whether the path starts in the rounded box, which the formula
  doesn't have: without it, `toi` took 30.7. Nor a capsule's own formula against a segment along
  its axis, as a third of a level's segments lie: by it, the casts took 1.10 to 1.16 times as
  long, as the branch on which splits the pairs by chance (ninth review).
- A 2D capsule at `Vec2` is still slower than the formula (#152): `collides` takes 2.3 to 4.2
  times the formula's time, 4.3 ns against a box, to 1.4, `penetrates` 1.2 to 1.8, `cast` 1.33 to 1.74,
  `toi` against a box and a segment 1.32 and 1.38, and `toi_and_exit` 1.10 to 1.26. Inlined,
  `collides` took as long: its time is the capsule's form, the tests of whether it is one point
  and lies along an axis, and a box whose turn LLVM doesn't know after them. `llvm-mca` puts its
  loop at 11.4 cycles a pass, to the formula's 5.7, where they take 22 and 7, which a machine with
  branch counters could explain. A capsule's `toi` against a segment took 0.97 times its time,
  where against a box 0.74.
- A capsule in a `Shape2d` or a game's enum takes the matches on the forms, as before #152, with
  its contact point a call: with a capsule's path in their casts, whose loops hold every pair's
  code, the basic pairs among them took 0.72 to 1.11 times their time. A copy of the cast out of
  line for the other pairs of those shapes, as `collides_others`, could take it. At `Vec2`, a
  capsule's pairs held in `Shape2d`s take 1.24 to 2.44 times their own types' time in the casts,
  `cast` against a box 50.0 ns, to 23.6 and the formula's 13.6, 1.36 to 2.08 in `penetrates`, and
  1.79 to 4.10 in `collides`, 17.6 ns against a box, to 4.3; turned another way, 0.99 to 1.09
  (tenth review, in a benchmark of its own that held `segments2d`'s capsule pairs in `Shape2d`s).
  The playground's platformer holds its capsule in a `Shape2d`, whose `wall_near` casts it
  against each tile nearby, each way, on every step.
- `ball_rect_touch` branches first on whether the ball is in the rounded box, for the normal,
  which about two pairs in five are: `toi` of a capsule's pairs takes it by a select since #152,
  0.81 to 0.86 times as long, where `cast`, 2D ball–box `toi` and `cast`, and `move_and_slide` of a
  ball or a capsule against a box, as it takes the grown pair's `touch`, still branch. Time
  `queries2d` before a change to the basic pairs' path.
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
- A ball against a turned 3D segment takes 2.6 to 4.9 times the formula's time, `collides` 38.3 ns
  to 7.8 (#85) and `toi` 59.4 to 22.6, where along an axis at `Vec3` it takes 4.7 and 15.8, to 3.7
  and 18.0 (#141): a segment along none of its frame's axes is a box turned by a quaternion of its
  own (#77).
- A ball's casts against a turned 3D capsule take 1.29 to 1.38 times the formula's time under
  `Transform3d`, `toi` 38.7 ns to 30.0, where at `Vec3`, upright, they take 1.01 to 1.13, and two
  upright capsules' `toi_and_exit` 1.34 at `Vec3`, 41.9 to 31.2, where their `toi` and `cast` take
  1.11 to 1.16 (#141). Their loop holds the box's rounded edges, which two upright capsules never
  reach: with `rounded_edges_touch` and `rounded_edges_exit` out of line, their `toi_and_exit` took
  39.5 ns, to 42.0, and `toi` 28.0, to 29.4, but a ball's casts against a box up to 1.07 times as
  long (ninth review).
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
  functions (#76): against a box, `toi` takes 319 ns and `cast` 604, against parry's 652 and
  654, against a capsule 302 and 532, against 973 and 944, and against a segment 299 and 461,
  against 527 and 534 (#154). `collides` and `penetrates` take the separating axis test, 70 and 134 ns
  against a box (#85). A sweep of the capsule's segment, as 3D's casts against a box (#161) and a
  segment or a capsule (#165) take, would give the casts one: in 2D, two segments are nearest at
  an end of one, so it is the ends' balls against the shape and the shape's corners against the
  capsule's side, with no term for the sides. No game of the owner's turns a capsule in 2D: the
  playground's platformer stands its capsule upright, on tiles that don't turn (eleventh review).
- A capsule's cast onto a polyhedron's face takes the point as the middle of the part of its
  segment within a rounding of the polyhedron's size of the face's plane (#134, #159): an upright
  capsule landing on a prism 100 wide, sloped at 30°, has its point 2.9e-4 up the slope from the
  bottom of its end. Against a turned box, the sweep takes a rounding of the capsule's size and
  of where the shapes are, and has it there (#161).
- A rounded pair's contact point, where the corners of its cores that face each other along the
  normal miss, is the middle of where they are nearest: at rest, the way out is off by up to the
  square root of a rounding, as the depth changes with its square, and the cores miss by that times
  the radius. A segment's end in a capsule's end, 6e-4 rad and 2.5e-3, put it 1.3e-3 from each, at
  1000 times the cases (#148). Weighed by the radii, `b`'s over both, it would be the corner of the
  shape that isn't rounded, which is where they touch.
- Two 3D segments that are parallel, or that move in the plane of both, cast through support
  functions (#75): as rods end to end, or a plank that falls flat onto a floor, they hit within
  1e-5 of the time. A point along a segment's line has a formula of its own.
- A 3D box's `move_and_slide` on one tile takes 86 ns, to 81 before #136, as it still does (ninth
  review), as LLVM laid out the move's loop otherwise, though a box's path hardly ever comes beside a tile's edge: on 16 tiles it
  takes 0.98 times its time. The other ways of keeping the obstacles beside edges that #136 tried
  took the capsule's loop back to 520 ns on 16 tiles, to 320.
- A box's `move_and_slide` against a polyhedron goes through the support functions, as a box grown
  by the skin is rounded, where its queries take the separating axis test (#121), and a point's,
  a ball's and a capsule's the polyhedron's test of their cores (#134).
- `diff-loops.py` reads the assembly of a build of its own, with `--emit=asm`, which can differ
  from the binary the benchmark runs: in #123, the binary called a `&mut` closure's shim for each
  of a polyhedron's faces, out of line, and box–rock `penetrates` took 340 ns, to 322, where the
  script's build had it inlined and found only a register moved. Read the loops from the
  benchmark's own binary, by `objdump -d`, or find which flag makes them differ.
- `diff-loops.py` keeps a commit's assembly by the commit alone, and throws it out when rustc
  changes: to tell whether a new nightly moved any loop, the ninth and tenth reviews copied the
  old build aside and patched `assembly_at` to read it. Kept by the commit and rustc's own, it
  could diff a commit with itself under two nightlies in one command.

### Above the base layer, once it's right

- Projectiles: a range they don't overshoot, and continuous collision for fast ones, at no
  cost in speed.
- Tilemap collision.
- A heightfield, for a game's land. The city's Highlands walks on a `Poly3d` prism under each
  triangle of its heights, 3 m deep, so that nothing catches on the edge between two from below,
  and makes each by its hull in 7.9 µs, 512 for a chunk of 32 m in 4 ms, off the main thread. A
  heightfield would take the heights as they are, and look at only the cells under a move. A
  `Poly3d` of three points is a triangle already (eighth review).
- A character controller, in 2D or 3D. The city's walker (`crates/walker/src/body.rs` in its
  repo) is one, on `move_and_slide`, where it grows first: it stands on the ground by a cast
  down, steps up stairs by three moves and a cast, and stands at the edge of a ledge (fifth
  review). It rides movers and is pushed by them, by a `move_and_slide` in each one's frame. It
  keeps twice the skin clear by its own reckoning, where `move_and_collide` (#100) would keep it,
  though it pins 0.7.9 (#125) since its Highlands (sixth and eighth reviews), where its steps on
  the Highlands' slopes take 4.7 times their time on 0.7.15 (ninth review). Rising from a jump
  into a slope it could stand on, it ran up the hillside in the air, as `Slide::vel` turns the
  speed into the slope up it, so it keeps the lesser of its own `vel.y` and `Slide::vel`'s while
  it rises: a controller of auburn's would need the same (eighth review). The playground's
  platformer is one in 2D (#150, #151): it tells the floor and a wall by the hits' normals, finds
  a wall beside its lower half by a cast of that half each way, and takes a one-way platform as
  an obstacle only once its bottom, by `bounding_box`, is no lower than the platform's top. Each
  is a few lines, with the game's own thresholds, and needs nothing more of the base layer (tenth
  review).

## Done

- A ball's and a capsule's casts against a polyhedron hit it from far away as from nearby, where from 1e4 away a ball's came 0.21 late and from 1e5 a capsule's 0.26 early, and beside two faces nearly in one plane at any distance, where a capsule left a prism while still 0.049 into it; two 2D segments' casts take their four crossings along one line, where from 1e5 away they entered where they leave, or left where they enter, by up to 6.8, in up to 6 pairs of 20,000; and the randomized suites cast every pair through the other's middle from 10 to 1e5 away, by the truth's depth
- The eleventh review: the API, unchanged since 0.7.19 but for the hidden `Shape::CAPSULE`, and what #157 to #165 chose; it found a ball's and a capsule's casts against a polyhedron from far away up to 0.21 late and 0.27 early, which go under Now
- Released 0.7.23 on crates.io, which breaks nothing: a 3D capsule's casts against a segment or a capsule turned another way sweep its segment against the other's, 0.11 to 0.20 times their time on 0.7.22 under `Transform3d`
- A 3D capsule's casts against a segment or a capsule turned another way sweep its segment against the other's, where they went through support functions: under `Transform3d`, against a segment, `toi` takes 142 ns, from 790, `cast` 159, from 944, and `toi_and_exit` 158, from 792, and against a capsule 135, 172 and 181, from 1044, 1534 and 1051, 0.02 to 0.09 times parry's, and 3D's randomized suite passes at 1000 times the cases
- Released 0.7.22 on crates.io, which breaks nothing: a 3D capsule's casts against a box turned another way sweep its segment, and its `collides` and `penetrates` take their distance by a formula, under `Transform3d` 0.08 to 0.27 times their time on 0.7.21 (#161, #163); a ball's and a capsule's casts against a polyhedron hit it from far away (#162); and a box that starts a move in a turned capsule or segment comes out of it (#163)
- A 3D capsule's `collides` and `penetrates` against a box turned another way take their distance by a formula, the least of an end's, a corner's and an edge's, where they took GJK's: under `Transform3d`, 115 and 113 ns, from 259 and 258, and `cast` 195, from 471; and a box that starts a move in a capsule or a segment turned another way comes out of it, where it stayed in it
- A ball's and a capsule's casts against a polyhedron hit it from far away: cast straight at a face of a cube 2 wide from 1000 away, a ball's gave `None`, as its sweep took the center as in the face's plane within a rounding of the shapes' size, 2.2e-5, where the path's entry into the face's slab is good only to a rounding of how far it came, and was 6.1e-5 off; the tolerance takes that rounding too
- A 3D capsule's casts against a box turned another way sweep its segment across the box's faces, edges and corners, where they went through support functions: under `Transform3d`, `toi` takes 128 ns, from 1470, `cast` 468, from 2442, and `toi_and_exit` 216, from 1475; a face of the box that has the capsule beyond it answers `collides` and `penetrates` at once, 0.61 and 0.60 times their time; and a capsule's `move_and_slide` on a ramp of 16 turned boxes, new in `slide3d`, takes 2.4 µs, from 25.1
- Released 0.7.21 on crates.io, which breaks nothing: a capsule's cast against a polyhedron puts its normal and its point on both shapes, where 11 cases of 3D's randomized suite at 1000 times the cases had them off by about 1e-3 of their size (#159)
- A capsule's cast against a polyhedron puts its normal and its point on both shapes, within about 1e-6 of their size, where 11 cases of 3D's randomized suite at 1000 times the cases had them off by about 1e-3 of it: where its side touches an edge it lies nearly along, rounding put the touch of its end or the edge's corner first, with a normal up to 1e-3 rad off; and a sliver's face's slab, widened by a rounding, reached past the sharp edge beside it, and took the point there
