# Backlog

## Now

1. Deep: Cut `CLAUDE.md` to its rules: it is 61 KB, from the 39.2 KB #179 left on 15 Dec.
   Contacts at a curve, 14 KB, fourteen times the median note, says how `toi.rs`'s steps work
   and what each case was, as the module does, and Tests grew with each pull request's build
   times. forge-config's Later has a size check.
1. A benchmark by scene for `own2d` and `own3d`, a miss, a hit from outside and an overlap
   apart, with the support points counted ([Performance](backlog/performance.md)): what
   changes the way out shows only in the overlaps, two sessions wrote that example from
   scratch, and the fifteenth review timed EPA's and Newton's steps on loops that mix the three.
1. [The way out's normal, which the suites can't see](backlog/way-out-normal.md): a check of
   its angle from the shortest way, then by it 3D's `OUT_STEPS` 6, `OUT_HALVINGS` 4, the tries
   with `quick` and a probe of 1e-2, none of which the suites' answers tell apart.

## Later

### Base layer and upkeep

- Light: Release 0.7.43, as a cast's contact from far away has changed, once GitHub Actions, locked
  since 24 Dec, runs again: merging the bump releases it by a workflow.
- [A rounded shape's contact from far away](backlog/far-rounded-contacts.md), which the `far`
  tests don't hold: the support functions' cast rounds each support point of the set where the
  cast starts, so a ball of radius 4.8 on a side 0.24 long, from 1e4 away, has its normal 2.8e-3
  rad off and its point 1.5e-2. 4 of 980,000 such contacts are past the slack at 20 times the
  cases, none past three times it.
- [A box's edge that lies along another's face](backlog/edge-along-face.md), within 2e-5 rad:
  the slab across the face and the one across the edges' cross product are entered at once, and
  the point is 5.6e-3 outside the moving box on 8% of nudges from 1 away and half from 10. 1 of
  the 28 million casts of 3D's `far` tests at 1000 times the cases.
- [No check casts a ball or a capsule under an uneven scale](backlog/uneven-scales.md), the
  second kind of core the steps at a curve are for: the suites give bevy's `Transform` one
  number. By a scratch test, a ball stretched up to 3 times against a box is within the slack,
  its worst point at 0.9 of it, and up to 10 times, 1.0% of its points are past it.
- A game's own ball about a box's or a polyhedron's middle, where two of its faces are nearly as
  near, goes out by the further at 1000 times the cases: 5 of the `deep` tests' 8 million in 3D,
  a `Round` against a `Box3d` or a `Poly3d` under a `Transform3d`, 1.6 to 2.8 times the slack
  past the shortest way, where they pass at 200 times. EPA stops on the further face's side
  after its 128 steps, as it did in 34 of 400,000 after 64, and each doubling costs four times
  the scan for its closest face, which a heap doesn't take back
  ([Performance](backlog/performance.md)). Newton's method on the turn, `align` and `quick`
  in its tries change none of the 5 (fifteenth review).
- [A polyhedron's `cast` onto a capsule, wrong at 200 times the cases](backlog/poly-capsule-normal.md):
  1 of 59,934 in 3D's `cast::vec3_and_transform3d`, its normal 1.04 times the slack off, on
  0.7.40 too, where 20 times and 1000 pass, as they don't draw the same cases.
- Light: three docs that no longer say what the code does: the root README's list has the
  benchmarks time the basic queries, where they time segments, capsules, enums of shapes,
  polyhedra and `move_and_slide` too; 2D's `ball_ball_collides_2` (`tests/basic.rs`) allows for
  GJK and EPA, which balls haven't taken since they had a formula (thirteenth review); and
  auburn3d's `Shape` sends a game's own shape through GJK, EPA and a ray cast "as with a
  `Poly3d`", which has had tests of its own since #121 and #134.
- Light: the randomized suites' f64 vectors from glam 0.32, a dependency already, not `bevy_math`,
  which brings 17 more crates to `cargo test` with the default features, derive_more and two
  versions of syn among them. Both suites pass on glam's, with the default features and with
  `bevy` alone, though the build takes as long, 12.5 s here.
- Light: `tools/api-diff.py` strips rustdoc's `span` keys, but not the spans it writes into an
  attribute's text, so a line moved above `Shape2d`'s `cfg_attr` lists `Shape2d` as changed.
- [Performance](backlog/performance.md): GJK, EPA and the casts that have no formula.
- A game's debug build builds auburn with debug assertions, so without its forced inlining, which
  goes by them (`CLAUDE.md`, Tests): with the game's crate at opt-level 1 and its dependencies at
  3, a ray's `toi` against a box takes 29.5 ns in 2D and 26.5 in 3D, 18.7 and 16.3 with the
  inlining forced in a copy of auburn, and 17.8 and 11.8 without the assertions, as the docs
  suggest since #127. A switch of its own, off in the randomized suites' debug builds, would keep
  a game's checks, but forced at opt-level 0, each use carries every arm its pair never takes.
  In the city's debug build, the assertions cost its walker 0.18 µs a step at most (eighth
  review). rpg, since 20 Dec, builds auburn2d without them, as the docs suggest, and so without
  its checks of what it is given, as a `Poly2d`'s convexity: a switch would give it both.
- Playground: step through GJK and EPA, drawing the simplex and the polytope at each
  iteration. Needs hooks in the algorithms.
- Playground in 3D. Drawing a `Poly3d` takes its faces, which its hull finds and doesn't keep
  (seventh review).
- `Poly3d::new` of 100,000 points on a sphere takes 14.5 s, and of 10,000 0.22, where #117 had
  0.55 and 0.036: `Features::of` takes each face's least and greatest reach by `span`, over every
  vertex, 8 at a time. Climbing the hull's edges from a vertex of the face, as a support function
  of a mesh does, would take a few vertices each, but has to stay exact as computed where rounding
  leaves vertices nearly tied, as on a face nearly in one plane with another: past the climb's
  end, every vertex within a rounding of it.
- `Poly3d::new` finds the faces' bends pair by pair up to 512 faces, `8 * FEW`, and by a grid past
  that, where pair by pair stays faster up to about 1200: at 260 to 400 points on a sphere, a switch
  at 1024 faces took 0.76 to 0.89 times the hull's time, and at 1000 points the grid takes 0.78
  times pair by pair's (twelfth review, at a load of 2 to 6). `FEW` fits: from 16 to 128, every hull
  of 6 to 400 points takes as long, within 5%, and at 256, those past 100 points 1.05 to 1.13 times
  as long.
- Playground: polygons other than regular ones, with vertices to drag. Only convex ones:
  `Poly2d::new` panics on others in debug builds, until it takes any points, as below. A
  segment's and a capsule's ends to drag on the canvas too, where the side panel sets them.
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
- A point or a ball against a turned box takes up to 1.4 times the formula's time (#70). `toi` of a
  point takes 1.24 times in 2D, 5.9 ns against 4.8, and 1.41 in 3D, 14.6 against 10.3, where it also
  checks whether the box turns and whether the velocity is at rest, and `toi_and_exit` 1.26 times in
  3D, 17.2 against 13.6 (#78). `penetrates` of a ball takes 1.23 times in 3D, 17.4 against 14.2: the
  center goes into the box's frame twice, for the overlap test and for the way out, as LLVM doesn't
  share a value computed behind `local`'s branch on whether the box turns. `collides` of two balls
  takes 1.19 times under `Transform2d`, 1.76 ns against 1.48, and 1.27 under `Transform3d`, 2.10
  against 1.65 (#78, twelfth review). Taking the sign of the velocity rather than its reciprocal in
  the slab test (#66) made 2D point–box `toi` under `Transform2d` 0.35 ns slower, with the pairs in
  turn, and four other casts against turned boxes as much faster.
- 2D ball–box `cast` under `Transform2d` takes 1.11 times the formula's time, 25.2 ns against 22.7,
  where at `Vec2` it takes 1.03, and 2D ball–ball `penetrates` under `Transform2d` 1.13 times, 9.4
  against 8.3 (#71, twelfth review).
- 3D ball–box `toi_and_exit` takes 1.20 times the formula's time, at `Vec3`, 41.8 ns against 35.0,
  and under `Transform3d`, 51.2 against 42.8, where `toi` takes 0.95 and 0.96 times and `cast` 0.82
  and 0.97, with the capsules around the edges inline, as the formula has them (#139). An upright
  capsule's `toi_and_exit` against a box takes the same path, 1.30 times the formula's, 44.5 against
  34.2 (twelfth review).
- An upright 3D capsule's `toi` against a box takes 1.15 times the formula's time at `Vec3`, 27.5 ns
  against 24.0, where its `cast` takes 1.01, and against a segment its `toi` and `cast` take 1.22
  and 1.11, 29.1 against 23.9 and 34.4 against 30.8 (#139, #141, twelfth review). Finding its form
  took about 0.5 ns of that: with no test of whether it is one point or lies along an axis, `toi`
  against a box took 24.8, to 25.3. Not the test of whether the path starts in the rounded box,
  which the formula doesn't have: without it, `toi` took 30.7. Nor a capsule's own formula against a
  segment along its axis, as a third of a level's segments lie: by it, the casts took 1.10 to 1.16
  times as long, as the branch on which splits the pairs by chance (ninth review).
- An upright 3D capsule's `collides` and `penetrates` at `Vec3` take 1.5 to 3.7 times the formula's
  time, `collides` 6.8 ns against a box, to 2.7, and `penetrates` 20.9 against a segment, to 5.7,
  and a ball's against an upright capsule 1.61 and 1.25: each pair goes to `capsules::collides` and
  `penetrates`, out of line, which find the forms again, where the casts take a capsule's pairs
  inline since #139 (twelfth review).
- A 2D capsule at `Vec2` is still slower than the formula (#152): `collides` takes 3.3 to 4.5 times
  the formula's time, 5.7 ns against a box, to 1.75, `penetrates` 1.18 to 1.88, `cast` 1.32 to 1.62,
  `toi` against a box and a segment 1.35 and 1.40, and `toi_and_exit` 1.09 to 1.36 (twelfth review).
  Inlined, `collides` took as long: its time is the capsule's form, the tests of whether it is one
  point and lies along an axis, and a box whose turn LLVM doesn't know after them. `llvm-mca` puts
  its loop at 11.4 cycles a pass, to the formula's 5.7, where they take 22 and 7, which a machine
  with branch counters could explain. A capsule's `toi` against a segment took 0.97 times its time,
  where against a box 0.74.
- `ball_rect_touch` branches first on whether the ball is in the rounded box, for the normal,
  which about two pairs in five are: `toi` of a capsule's pairs takes it by a select since #152,
  0.81 to 0.86 times as long, where `cast`, 2D ball–box `toi` and `cast`, and `move_and_slide` of a
  ball or a capsule against a box, as it takes the grown pair's `touch`, still branch. Time
  `queries2d` before a change to the basic pairs' path.
- Through `Shape2d`, `Shape3d` or a game's enum, the basic pairs' `collides` is a call, which LLVM
  leaves out of line: it takes 3.3 to 3.6 ns at `Vec2`, to their own types' 1.2 to 1.7, and 3.2 to
  4.1 at `Vec3`, to 1.4 to 2.5, where LLVM picks the pair by jump tables (#115, twelfth review). So
  is 2D's `penetrates`, which hands back its `Option<Vec2>` through memory, read across the stores:
  a point's takes 5.7 ns against a ball, to 3.9. Inlined for those shapes alone, by an `if const` in
  `Collider::collides`, they took 0.2 to 0.4 ns less, and it moved ten of the basic pairs' loops
  (#94). A segment's or a capsule's pairs held in `Shape2d`s take the call and then a match on
  each shape again, to their own types' path (#200): a point's `collides` and `penetrates` against
  a segment take 5.0 and 6.9 ns, to its own types' 1.7 and 1.7.
- Through `Shape2d`, 2D box–box `cast` under `Transform2d` takes 49.9 ns, to its own types' 42.7,
  and point–box and box–box `toi` at `Vec2` 3.8 and 4.0, to 2.5 and 2.7 (#200); through `Shape3d`,
  3D's casts of a point at `Vec3` take 1.28 to 1.47 times their own types' time, a call each (#94,
  twelfth review).
- 3D's copies out of line for a `Shape3d`'s other pairs, as `toi_others`, take them by their forms,
  where 2D's hand each to its own types' path, by `by_own_types!`, as a segment's or a capsule's
  pairs held in `Shape2d`s took up to 4.1 times their own types' time in the casts, and up to 10
  in `penetrates`, and take up to 1.7 and 4.0 (#200). `enums3d` holds only the basic pairs: hold
  `segments3d`'s in `Shape3d`s there first, to time it.
- A ball's `collides` against a 2D segment along an axis takes 2.9 ns at `Vec2`, to the formula's
  1.8, where its other queries take 0.89 to 1.02 times the formula's time: LLVM leaves it a call,
  with a copy of the formula for each of the segment's boxes, and the segment's form is two ends
  about an origin, as for a ray. Inlined, with the box known not to turn and no test of whether it
  lies along an axis, it took 1.9, to 2.2. Under a `Transform2d`, turned, `collides` takes 11.0 to
  2.9, `penetrates` 17.9 to 9.6, and the casts 1.25 to 1.35 times the formula's time, `toi_and_exit`
  35.5 to 26.4 (#88, twelfth review).
- A ray against a 2D segment is still slower than the formula in `toi`, 4.9 ns to 3.1 at `Vec2` and
  7.5 to 3.9 under `Transform2d`, and turned in the others, `collides` 3.6 to 2.3 and `cast` 18.8 to
  15.0 (twelfth review): a segment's form is two ends about an origin, where the formula's is a half
  vector about a center, and under a turn, both ends turn, after a test of whether the turn is none.
  The test of whether a cast is at rest costs 0.5 ns of `toi` (#86). Inlined, the cold path along
  the segment's line, which takes its arguments in registers, took `toi` at `Vec2` to 3.64 ns, from
  3.87, `toi_and_exit` to 3.64, from 4.07, and `cast` to 9.35, from 9.93 (fourth review).
- A ball against a turned 3D segment takes 2.4 to 5.4 times the formula's time, `collides` 52.1 ns
  to 9.7 and `toi` 67.2 to 26.9, where along an axis at `Vec3` it takes 6.2 and 17.5, to 4.3 and
  19.7 (#85, #141, twelfth review): a segment along none of its frame's axes is a box turned by a
  quaternion of its own (#77).
- A ball's casts against a turned 3D capsule take 1.23 to 1.35 times the formula's time under
  `Transform3d`, `toi` 43.8 ns to 35.5, where at `Vec3`, upright, they take 0.96 to 1.11, and two
  upright capsules' `toi_and_exit` 1.27 at `Vec3`, 43.6 to 34.3, where their `toi` and `cast` take
  1.10 and 1.11 (#141, twelfth review). Their loop holds the box's rounded edges, which two upright
  capsules never reach: with `rounded_edges_touch` and `rounded_edges_exit` out of line, their
  `toi_and_exit` took 39.5 ns, to 42.0, and `toi` 28.0, to 29.4, but a ball's casts against a box up
  to 1.07 times as long (ninth review).
- A box against a segment along an axis is still slower than the formula at positions, in
  `collides`, 3.0 ns to 1.3 in 2D and 3.8 to 2.1 in 3D, and `toi`, 6.9 to 2.8 and 7.5 to 3.9, and
  3D's `penetrates`, 6.3 to 4.4, and in 3D's `cast` and `toi_and_exit`, 1.15 and 1.16 times the
  formula's time, where 2D's take 0.86 and 0.73 (twelfth review): the formula takes a box's center
  and half size, where the queries find them from the segment's ends, and test whether it lies along
  an axis and whether the box turns (#87).
- A box against a segment along no axis, or turned, takes the polygons' separating axis test, out of
  line: under `Transform2d`, `collides` takes 35.0 ns and `toi` 94.9, and under `Transform3d` 40.3
  and 89.4, against 3.0 and 6.9, and 3.8 and 7.5, along an axis at positions (twelfth review). In 2D
  they take up to 1.3 ns longer than before #87, for its test. A test of their own, as two turned
  boxes have (#72, #67), could give them a formula.
- A 2D capsule against a shape turned another way, or a polygon, casts through support functions
  (#76): against a box, `toi` takes 149 ns, `cast` 425 and `toi_and_exit` 269, against parry's 800,
  802 and 1287, against a capsule 136, 373 and 251, against 1189, 1200 and 1910, and against a
  segment 160, 319 and 250, against 670, 672 and 1097 (#177). `collides` and `penetrates` take the
  separating axis test, 75 and 166 ns against a box (twelfth review). A sweep of the capsule's
  segment, as 3D's casts against a box (#161) and a segment or a capsule (#165) take, would give the
  casts one: in 2D, two segments are nearest at an end of one, so it is the ends' balls against the
  shape and the shape's corners against the capsule's side, with no term for the sides. No game of
  the owner's turns a capsule in 2D: the playground's platformer stands its capsule upright, on
  tiles that don't turn (eleventh review).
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
- A 3D box's `move_and_slide` on one tile took 86 ns, to 81 before #136 (ninth review), as LLVM laid
  out the move's loop otherwise, though a box's path hardly ever comes beside a tile's edge: on 16
  tiles it took 0.98 times its time. On the server's Zen 2 it takes 95 ns, and 317 on 16 tiles
  (twelfth review). The other ways of keeping the obstacles beside edges that #136 tried took the
  capsule's loop back to 520 ns on 16 tiles, to 320, where it takes 399 on the server.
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

- A cast's contact from far away: the separating axis tests, 3D's of boxes, segments and
  polyhedra and 2D's of polygons, turned boxes and two segments, take its normal and point again
  from one size short of the entry, once the path there is more than 4 sizes long, and the `far`
  tests hold the contact of shapes with corners: from 1000 away or more, 2.1% of 3D's and 0.18%
  of 2D's were past the slack, up to 5.9 outside the moving shape, and none are at 20 times the
  cases; a rounded shape's and one tie at 1000 times are under Later
- The fifteenth review, of the API since 0.7.36 and of what the pull requests since #203 chose:
  nothing a game can name changed, and 0.8.0 isn't due; both suites ran at 1000 times the cases,
  2D's whole and 3D's but for the 5 `deep` cases under Later; the suites hold neither a cast's
  contact from far away, where two polytopes' point is wrong, nor a way out's normal, which
  Newton's method on the turn is for, and none draws an uneven scale: four items under Now and
  one under Later
- almanac's token, which two core dumps in #216 held, is changed, and the runner's container writes
  no more of them; the files stay in the history.
- Released 0.7.42 on crates.io, which breaks nothing: where a shape of a game's own, or a ball or
  a capsule under an uneven scale, is deep in another, `cast`'s way out is the shortest, where
  near the other's middle it went up to 0.3% of the depth past it; no time changes, and every
  other query and pair answers the same (#222)
- The way out of shapes deep in each other goes down how far the set reaches, by its support
  points, before Newton's method on the turn, which has no slope near the middle of a set that is
  nearly a ball: of 8000 nudges of a game's own ball 51,610 deep in its capsule, none is more
  than 0.21 past the shortest way out, where 57% were more than the slack of 20 past it. The
  suites' `deep` tests draw such pairs, none wrong of 1.6 million at 200 times the cases in 3D,
  where about 270 of 160,000 were at 20, and 3D's EPA takes 128 steps for a curved pair's way
  out.
- Released 0.7.41 on crates.io, which breaks nothing: a game's own shapes' `cast` takes 0.18 to 0.47 times as long, what it took before the steps at a curve, as a few support points find most of their contacts; where two of a game's own balls touch, the normal is 1e-6 rad from the exact one in 3D, where it was 1e-4, and no time changes; a capsule's casts through the support functions under a `Transform2d` take 0.86 to 0.90 times as long, and every other query and pair answers the same (#219)
- A game's own shapes' `cast` takes what it took before the steps at a curve: in `own3d` a game's own ball's takes 0.87 to 1.04 times its time on 0.7.29, where it took 2.9 to 5.8, and its box's 0.84 to 0.88, where it took 1.9 to 2.1, and in `own2d` 0.84 to 0.89 and 0.88 to 0.91, which is 0.18 to 0.47 times their time on 0.7.40 and 0.92 to 1.78 times parry's; a few support points give the normal and the point where the set is a face, an edge or a point of a curve, by `Simplex::quick`, before the steps at a curve, and the way out of shapes that overlap is the same question from the origin; against two balls' exact contact, a hit's normal is 9e-7 rad off at the median in 3D and 1.2e-7 in 2D, where it was 1e-4, and both randomized suites pass whole at 1000 times the cases
- Released 0.7.40 on crates.io, which breaks nothing: a game's own ball's `cast` takes 0.25 to 0.48 times as long in 3D and 0.40 to 0.56 in 2D, as `out_along` stops at a turn of 1e-4 rad; only where a game's own curved shapes overlap does an answer move, by 2e-3 rad at most, as far from the exact way out as before, and every other query and pair answers the same (#217)
- `out_along` stops once the normal where `a` leaves turns from the way out by 1e-4 rad, where it stopped at a few roundings of a unit vector, which that normal's own rounding seldom let it reach: a game's own ball's `cast` takes 0.25 to 0.48 times as long in 3D and 0.40 to 0.56 in 2D, and two of them take 11 tries of a way out, where they took 43; against two balls' exact way out, their normals are as far off as they were, and both randomized suites pass whole at 1000 times the cases
- `own2d` and `own3d` time a game's own shapes, a ball and a box by their support functions alone, against a box and against each other, beside parry's queries of two support maps with the same shapes: the steps at a curve, which no benchmark had timed, take the ball's `cast` 9.2 to 15.4 times its time on 0.7.29 in 3D and 4.2 to 12.1 in 2D, and the box's 1.9 to 2.1, where every other query takes 0.92 to 1.02 times what it took; parry's `penetrates` of two such balls in 3D gives no way out on 92 pairs of 1024
