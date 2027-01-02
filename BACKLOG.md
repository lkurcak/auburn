# Backlog

## Now

1. [A scene for each branch that no test takes](backlog/untaken-branches.md), the choice between two
   obstacles of `move_and_collide` first: with it taken out, every test of both crates passes.
1. The docs of both crates: a ball's or a capsule's normal at an edge or a corner goes to its center or its
   segment, where "Contact normals" says that more than one fits. And how exact an answer is, which they
   don't say: a cast with no closed formula within about 1e-5 of the shapes' sizes, EPA's way out within 1%
   of the depth (nineteenth review).

## Later

### Rigid bodies (`auburn3d::dynamics`)

- A limit that bears a load, started from the last step's as the rest of a joint is, with no fall that
  never comes to rest: a figure that stands with its knees straight creeps by 0.7 mm/s.
- A speed for a motor to reach, beside its angle: one told a moving angle lags it by its damping over
  its stiffness. As a field of `Motor`, it breaks the API.
- A limit to a ball joint that differs by the way it leans, as a hip's: `ball_within`'s is a cone.
- More than one place of `each_touch` for a `Poly3d` that is flat or stretched unevenly, and for a
  game's own shape, once a game lays one on another: they get one, as auburn knows no faces of theirs.
- More than one place of `each_touch` for a `Cylinder3d`, and a `Body::cylinder`, once a game has a barrel
  or a wheel as a body: lying or standing, it touches at one place, which doesn't hold it up.
- `each_touch` on a `Poly3d` as fast as parry's manifold: a lying capsule on a ramp takes 2.2 times as long,
  a box on a rock of 24 points 2.8 and two such rocks 4.1, about half of each for the way out and the rest
  for edges, most of them far from the touch. A box on a box takes 1.1 times, and a box on a ramp 0.75.
- `Lines::through`'s second try, at the whole tolerance, is what has most of `each_touch`'s wrong scenes
  with a `Poly3d` wrong, and what keeps a segment on a box's side right: without it, at 1000 times the
  cases, 12 of them are wrong where 44 are, and 25 of 300,000 of a `Box3d` and a `Segment` at
  `Vec3` where none is. A try by what the line goes along could have both. And four steps change nothing
  that the suite counts, as it has no check of what they are for: `by_a_face`, `places`' two tests of
  which side a corner is on, and `line_on`'s limit by the whole's depth. Its `b`'s corners move one scene
  either way. A check for each, or without them, and timed
  ([What the suite shows of `each_touch`'s steps](backlog/each-touch-steps.md)).
- `each_touch` against a `Poly3d` is wrong on 39 of the suite's 40.7 million scenes at 1000 times the
  cases, 44 at the seventeenth review, most on one thinner than a tenth of its length, by up to 2.7e-3.
  Not on a sliver: a point 7e-6 from a prism that has a seventh point within 6e-7 of a face is said to be
  3.3e-4 from it.
  And against one 10 or 100 times larger or smaller, a place is off by more than 128 roundings of how far
  the two reach on 350 of 23.1 million scenes: 210 of the 1.5 million of five pairs' tests, which are
  ignored, and 140 in twelve pairs' that pass at 20 times, 75 of them a `Rock` on a `Capsule` 100 times
  larger, 1 in 4000, where its test draws 6000
  ([What the suite shows of `each_touch`'s steps](backlog/each-touch-steps.md)).
- With the next release that breaks the API, in `dynamics`: `Contact::press` and `rub` are private, as
  neither game calls one, and a game with a friction of its own takes `solve` with no grip, as tarmac's
  wheels do. `Motor` is `#[non_exhaustive]` with a `const fn new`, unless it has its speed by then.
  `Contact::at` is `point`, as `Touch`'s, and `Body::block` is `box3d`, as `Shape3d`'s (seventeenth review).
- A turn as a vector, `turn_by`'s inverse, which the humanoid keeps a copy of (`person.rs`), and a body's
  place as a `Transform3d` about an origin, which tarmac writes out twice, as `tests/resting.rs` and the
  docs do (seventeenth review).
- A chain that whips: where a link turns by more than 0.1 rad in a step it gains energy, and past 0.2
  without end, twelve links at 60 steps a second 17 times what they had to swing by at 8 rounds and 3816
  at 16. More rounds gain more, `LOOKS` isn't the way, and `Hold`'s docs say a third of a radian
  ([Rigid bodies at other sizes](backlog/dynamics-sizes.md)).
- Six rods or more held out by motors of 1e6 N m/rad, started from the last step's, fly at any rounds up
  to 64, and twelve go to `NaN`, where six that aren't started lie still by 16. `TAKES` at 0.02 holds six
  by 32: a chain's length could set it
  ([Rigid bodies at other sizes](backlog/dynamics-sizes.md)).
- `dynamics`' docs say what step a size takes, 240 a second over the square root of the size next to a
  figure's: at 240, the leg of a figure a tenth the size gives way. And `SLOP`, `RISES` and `MENDS` by the
  body's size, or the game's to set: crates that aren't started rest 2 mm deep at each contact at any
  size, so six of 5 cm sink by a quarter of one ([Rigid bodies at other sizes](backlog/dynamics-sizes.md)).
- Once tarmac and the humanoid take `each_touch`, which is out since 0.7.57, and tarmac's wheels
  `Cylinder3d`, out since 0.7.61, where they still have 0.7.54 and 0.7.56: whether each dropped its own,
  and what it wrote around it, for the review after. A wheel's load below its hub is tarmac's to write,
  as a car's tires are (eighteenth review).

### Base layer and upkeep

- auburn2d's answers the same on every machine, as auburn3d's are, once a 2D game replays its runs:
  `Rotation2d`'s angles and `Poly2d::regular` take the platform's sines, and no test holds its queries to
  one number, as 3D's `tests/same.rs` does.
- The randomized suites' `moves` have one obstacle, so what 3D's move does at a crease or in a corner is
  checked by hand-worked tests, and by scenes of balls, boxes and capsules that ask `collides`. Two
  reviews wrote several obstacles in a scratch copy of 3D's, the last with every kind and a game's own
  shapes, by the exact truth, and 5.3 million moves among 2 to 6 of them ended in none and went through
  none: keep such a test in both suites, by one enum of the shapes, as a check for each pair is large.
  Each made one move, which is why none found the mover that sank in a crease, which `tests/slide.rs`
  holds by walks of its own now: the test makes a second of them in a row (eighteenth review).
- A way out of two obstacles at once, for a mover put within the skins of both, or pushed there by one
  that moves: no move of its own takes it there. By each in turn, the way out of the second goes back
  into the first, so a ball put 10 skins deep in both walls of a crease is 20 deep in the first a step
  later, and comes out by the square of the angle a step: at 0.3 rad within a second of 60 steps, at
  0.08 within a minute, and at 0.02 it is 16 deep after 10 s and 5 after a minute. In a gap narrower
  than itself with its skin, it ends in the first wall. Held against the obstacles before, a way out
  goes a skin over the sine of the angle for a skin's depth, through whatever is there, and in a gap
  nowhere, so it wants the walls themselves before their skins, and a limit.
- A ball or a capsule of no radius, flown straight into an edge or a corner, hits it or misses by a rounding,
  where a `Point` and a `Segment` always hit: by their formula at a radius of 0, once a game has one so. The
  suites' grids leave them out (`Config::least_round`).
- The randomized suites' pairs as jobs on one queue, where each test has a thread to itself and two of a
  cylinder's run on alone to the end: at 1000 times the cases, 3D's takes about 30 minutes, not 57, and
  2D's 11, not 26, and a pair's failures are printed as it ends. Tried in a scratch copy, which has to
  share one pool of polyhedra and hulls among the threads: with one for each, 3D's passed the 256 GB of the
  runner's container and was killed (nineteenth review).
- 3D's suite took 382,000 more lines of LLVM IR with `each_touch` (#278), 5.38 to 5.76 million, and
  0.3 GB more to build, 2.6: 181,000 are 16 more copies of the casts through the support functions, as
  `one` asks `cast` at rest, and is compiled each way round for every pair with a polyhedron, a game's
  own shape or a transformation that stretches. The rocks' five pairs, of a type of their own, are
  151,000 of it. By `dyn` support functions, as `beside` takes them, `one` would be one copy, if a cast
  at rest can be had so (seventeenth review). The cylinder took 675,000 more, to 6.47 million, and
  0.13 GB: its 65 pairs' copies of GJK, EPA and the casts, and `epa::touching` for every pair that has
  EPA, 754 where 571 had it, as EPA starts again by it (eighteenth review).
- In 2D, 2 of 22.7 million scenes of the `moves` tests at 1000 times the cases are wrong, and neither ends
  inside: a `Poly2d` against a `Ball` and a `Round` against one by a normal that leaves out up to 2.6
  skins (nineteenth review).
- `slide2d` and `slide3d` time a move by the pair's own types alone, so what a change costs a game's own
  enum of shapes doesn't show: at 0.7.63 the city's cost test has a capsule's step onto a box and along
  it at 120 ns, from 103, and along a prism at 429, from 455, where the move is the same hit for hit
  and the benchmarks had the step within 5% (#298, city#126). A scene of each by such an enum, and what
  became of those 17 ns.
- The randomized suites draw shapes turned nearly alike, an edge or a segment 1e-8 to 1e-1 rad from
  the other's face, as a crate on a floor lies, in each module for every pair. They turn shapes any
  way or by quarter turns, so they needed 28 million casts for one contact point 5e-3 off, where a
  scan of such boxes had 1 in 200 up to 0.2 off, and 3.4% of a capsule's casts against a `Poly3d`
  wrong. By the same scan, what is still off: the plane of the normal of a 3D capsule's `cast`
  against a `Box3d` or a `Poly3d` it lies along cuts up to 5.6e-3 into them from 1 or 10 away, 3 of
  6.7 million more than 1e-3, and 1.4e-2 from 100, and 2D's 6.5e-4, and moved out of a `Poly3d` by
  `penetrates`, such a capsule is up to 2.2e-4 in it, by GJK's distance.
- A ray's `cast` against a capsule stretched up to 10 times along its axes in 3D hits up to 1.1e-4
  early, 3 of 17,916, with the ray up to 2.9e-3 outside it, past the slack of 2e-3. Up to 3 times,
  none does, and up to 30, 92 of 644,332 casts of every pair are wrong, 90 of them of a ball or a
  capsule. 2D has none up to 30.
- A cylinder over a long edge, as a wheel on a curb: its `cast` goes by the support functions' tolerance,
  1e-5 of the larger shape's size. Against the same edge 2 m long, of 2400 casts each, one 20 m long is hit
  up to 0.4 mm early with the normal 0.013 rad off, 200 m 4 mm and 0.1, 2 km 2 cm and 1 rad. The two first
  touch on a face, which has a formula, or on an edge: a cast against only what is near of the edges by the
  first one's contact would go by the wheel's size, not the edge's. It takes 2 to 3 µs, too. By a floor's
  own edge as well: a wheel that leans 0.02 rad and comes straight down with its lowest point 0.5 mm past
  the edge of a floor 1 km wide is hit 2.7 cm early, by a normal 1.5 rad off, and on a floor 10 m wide
  0.1 mm early (eighteenth review).
- A ball's way out of a `Cylinder3d` by a formula, the nearer of the side and the ends. With the ball at
  the middle of one half as long as it is wide, to 0.2%, EPA's 128 steps go round the side before they find
  the end nearer, and the way out is 7e-4 to 8e-4 of it too long: 2 of 1.2 million scenes of the `joined`
  tests at 1000 times the cases. Perhaps the same: one deep in a ball goes out by a way 1.2% longer than
  the shortest, past the 1% that EPA is held to, in 1 of a million, and the plane of its `cast`'s normal
  from there cuts 3e-4 to 5e-4 of the depth into the two, in 2 of 200,000 (nineteenth review).
- At 1000 times the mover's size, a tie is left whose plane cuts into the two: in 6 of 18 million hits of a
  capsule at a segment or a capsule, by 4 to 47 skins, as two segments' sweep holds no normal to how far
  apart it has them. A ball, a capsule or a box at any other of the four stays within 0.7 of a skin, and at
  100 times the size all do.
- A cylinder's move has a hit whose point is off the two by more than the slack: by 8%, against a segment
  100 times larger, in 1 of 100,000, the one wrong scene of 3D's `moves` tests at 1000 times the cases
  (nineteenth review), and by 34%, against a polyhedron 10 times larger, in 1 of 40,000, which only another
  walk found, as 0.7.65 answers it alike. Not traced.
- `benches` has no `Cylinder3d`: a wheel's `cast`, `penetrates` and move on a floor, which #292 timed in
  its pull request alone, so that a change to `cylinders.rs` has a benchmark to run.
- A game's own shape on a flat face, by how far its support point reaches along the face's normal, as a
  cylinder's goes since #292, in 2D too: through the support functions, a game's own ball that comes down
  onto a floor is hit up to 9e-5 early on one 10 wide, 2e-3 on 200, 2e-2 on 2000 and 0.26 on 40,000, by the
  right normal, and as much in 2D, where a built-in `Ball` is exact at every width and a leaning
  `Cylinder3d` within 3e-8. A cone on its point is hit 3e-5 early on 2000. Once a game has a shape of its
  own on a floor that large: none has one (eighteenth review).
- A game's own ball about a box's or a polyhedron's middle, where two of its faces are nearly as
  near, goes out by the further at 1000 times the cases: 5 to 7 of the `deep` tests' 8 million in 3D,
  a `Round` against a `Box3d` or a `Poly3d` under a `Transform3d`, 1.6 to 2.8 times the slack
  past the shortest way, where they pass at 200 times. EPA stops on the further face's side
  after its 128 steps, as it did in 34 of 400,000 after 64, and each doubling costs four times
  the scan for its closest face, which a heap doesn't take back
  ([Performance](backlog/performance.md)). Newton's method on the turn, `align` and `quick`
  in its tries change none of the 5 (fifteenth review).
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
- With the next release that breaks the API: `Shape3d` has a cylinder, as it is exhaustive.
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
- A capsule's `toi` and `cast` against a segment, both held in `Shape2d`s, take 0.84 and 0.81 times
  as long where 2D's copies out of line, as `toi_others`, call a function of each pair's own, as
  3D's do, and the 14 other queries of a segment's pairs timed 0.96 to 1.05: not worth it for them
  all, but maybe for that pair alone (sixteenth review).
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
- A 3D capsule whose radius is a rounding of where it is, 1e-9 to 1e-7 at 1 to 4 from the origin, and no
  zero, still goes through a segment or another such capsule, on 23 to 48% of moves flown straight on. Told
  by two units of precision, as the ray cast tells a round set (`is_rounded`), none does, and a capsule's
  `toi` against a segment took 1.24 times as long, and its `cast` against a box 1.16.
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
- A heightfield, for a game's land. The city's Highlands walked on a `Poly3d` prism under each
  triangle of its heights, 3 m deep, so that nothing catches on the edge between two from below,
  and made each by its hull in 7.9 µs, 512 for a chunk of 32 m in 4 ms, off the main thread. A
  heightfield would take the heights as they are, and look at only the cells under a move. A
  `Poly3d` of three points is a triangle already (eighth review). The city dropped the Highlands on
  28 Dec 2026, and walks on boxes alone now (seventeenth review).
- A character controller, in 2D or 3D. The city's walker (`crates/walker/src/body.rs` in its
  repo) is one, on `move_and_slide`, where it grows first: it moves down onto the ground and
  up a step by `move_and_collide` (#100), which took out all it reckoned of the skin, and stands at
  the edge of a ledge. It rides movers and is pushed by them, by a `move_and_slide` in each one's
  frame. It takes 0.7.63 from crates.io (nineteenth review). Rising from a jump
  into a slope it could stand on, it ran up the hillside in the air, as `Slide::vel` turns the
  speed into the slope up it, so it keeps the lesser of its own `vel.y` and `Slide::vel`'s while
  it rises: a controller of auburn's would need the same (eighth review). The playground's
  platformer is one in 2D (#150, #151): it tells the floor and a wall by the hits' normals, finds
  a wall beside its lower half by a cast of that half each way, and takes a one-way platform as
  an obstacle only once its bottom, by `bounding_box`, is no lower than the platform's top. Each
  is a few lines, with the game's own thresholds, and needs nothing more of the base layer (tenth
  review).

## Done

- Both randomized suites draw scenes on a grid too, of halves and quarter turns, as a level has them: a face
  along a face, an edge over an edge, a path straight on, and shapes of no width. On 0.7.67, 120 of 2D's
  pairs and 91 of 3D's were wrong there. What those showed is fixed, in 0.7.68 and since, and at 1000 times
  the cases none is wrong.
- A move takes a 3D shape out to its skin from where it touches, in three rare scenes that a level built
  on a grid has: a box on a pane's edge went out by up to 50 skins, 3 times in 200,000, as EPA took one
  sliver over and over; a capsule that lies along a face, with an end at its rim, went up to 7.7e-4 rad off
  the face's normal, on 14 to 30%; and a game's own capsule on a box's edge stayed, 1 time in 37,000, where
  GJK stopped short of it. The second was a box's hit on a capsule 1000 times its size too, by 502 skins once
  in 12 million. A capsule's `cast` at a turned box takes 0.97 of its time
- Released 0.7.68 on crates.io, which breaks nothing: shapes of no width, as two panes or a wall and a rod,
  don't pass through each other (#314)
- Shapes of no width no longer pass through each other, in both crates: a flat box, a `Segment`, a polygon
  or a polyhedron of points on a line or a plane, a ball or a capsule of no radius, and a game's own. Two of
  them touch for one moment, which two axes, or the ray cast from either side, had a rounding apart, so that
  they missed: 60% of a flat 2D box's casts at a segment along it did, 59% of a 3D pane's at another, and a
  quarter of a point's flown straight at a flat polyhedron. A move took a point through a pane on 14%, by
  the normal from where a rounding left it, and the side of a capsule of no radius through a solid box's
  edge on 27%, and at a polyhedron's its normal was off on 41%. Where a block's edge touches a pane, the
  point is on both, which an eighth weren't. A 3D box's move among boxes takes 0.85 of its time, by the
  face's normal, and 2D's `toi` of two turned boxes 0.67, by a select
- Released 0.7.67 on crates.io, which breaks nothing: no hit long after two shapes have parted, no move
  through a shape from its corner, and a normal square to a long side (#310, #311, #312)
- A hit on the side of a `Segment` or a `Capsule` many times the mover's size has a normal square to it, in
  3D, by a cast and by a move: a capsule's on a segment 100 times its size leaned by up to 2.6e-5, so that
  its plane was over a skin in on 1 of 120, up to 5.3, and leans by a rounding now. So was a box's on such a
  capsule. The suites' `moves` allow for it no more, in 2D for no pair, in 3D for a game's own and a
  cylinder alone
- A move that starts with a `Segment` at a turned box's corner, or a point at a corner of a game's own shape
  or of one stretched unevenly, doesn't take it through to the far side, where up to 1 in 100 went, in both
  crates, and where the point of 1 `cast` in 75 was, at a stretched one's: a ray cast back along the way out
  said how far it goes. The suites' new `cornered` tests have two shapes touch by a corner of each
- A shape that goes on along what it touches, as a game's does from where a `cast` stopped it, has no hit
  long after the two have parted: 1 to 4% of the hits of balls, capsules and points were that, in both
  crates, and 8% of two 3D segments', by up to thousands of times their size, as the time was one rounding
  over another. Two 2D segments have the normal of the one that is touched, where 12% of such hits had the
  other's, no ray goes between two 2D walls that share a corner, where 1 in 30 aimed at it did, and a ray's
  casts at a wall take 5% less time
- Released 0.7.66 on crates.io, which breaks nothing: two links that hang from one point go out of each
  other (#308)
- Two 3D capsules, or a capsule and a `Segment`, that meet at an end, as a chain's links or an arm and its
  forearm do, go out of each other by a way that parts them, by `penetrates`, a `cast`, a move's start and
  `each_touch`: 3 to 8% of them were in each other still by over a tenth of their radii, as the way was
  along a rounding. So does a ball or a capsule with its core on a rock's corner or edge, 1 in 10,000. The
  suites' new `joined` tests put a corner, an edge or a side of one's core at the other's, in both crates:
  at 1000 times the cases, 2 of the built-in pairs' 28 million scenes are wrong, of a ball at the middle of
  a cylinder
- `benches/turns.py` times a change against `main` in turns, id by id, on a machine that won't go quiet: the
  same binary reads within 2% of itself at a load of 60
- The nineteenth review, of the casts' held normals and what the pull requests since #295 chose: two
  capsules that meet, a graze, the normals of two more sweeps, the branches that no test takes and two gaps
  in the docs are under Now, and the suites' pairs on one queue is under Later. At 1000 times the cases no
  pair has more wrong than at 0.7.61, and 3D's moves and casts 1 where they had 35
