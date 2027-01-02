# Design

The rules each change leaves the next: what to keep, and what not to try again, with why in a
clause. A rule is here if a change somewhere else could break it. What is about one function goes in
its docs instead, with the case each step is there for and what was tried in its place, so read those
before changing a function, or forcing it inline or out of line. The numbers stay in the pull request
a rule names. A pull request that chooses something adds a line or two here, under the heading it
belongs to, or changes one.

## Where the time goes

How performance and edge cases fit together (28 Nov 2026):

- The basic pairs, points, balls and boxes that don't turn, in 2D and 3D, have a closed form for
  every query, and are the hot path: as fast as the formula a game would write by hand. GJK and
  EPA are for the shapes and transformations without one.
- An edge case is settled by the definition, chosen so that the formula gives it without a branch
  where it can: touching counts as overlapping, and IEEE infinities handle a move along an axis. A
  special case may slow the general path, never the basic pairs. The benchmarks check that.
- A query computes only what it answers: `toi` doesn't look for the exit. Inputs outside the
  contract, as a non-convex polygon or a negative radius, are `debug_assert`ed.

What LLVM does with the queries, beside what `CLAUDE.md`'s Benchmarks says:

- A function out of line takes `vel` as three `f32`s: a `Vec3`, a struct of 12 bytes, goes in
  integer registers and is read back with one load across two stores (#87, #94).
- A formula's path takes nothing by reference, as what a call takes so stays in memory, read back
  by loads wider than the stores (#77, #163). A copy out of line that needs the forms takes the
  colliders and finds them again (#87, #152).
- 2D's `Form` of a polygon that turns collects its vertices, so find it once (#84, #204). As it owns
  them, a form held across a call that can unwind stays in memory on every pass, for its landing pad:
  drop it first. `drop_glue` in a loop's assembly shows it (#227).
- A function that isn't generic is inlined into a game's crate, where the queries are
  monomorphized, only if it is `#[inline]` (#123).
- LLVM inlines a function of one caller, which can move the code beside it, and leaves one of two
  callers a call: keep the first out of line where it did (#177), and force the second where it is
  the hot path (#165, #168, #170). One that grows by an arm can stop being inlined too, as
  `polyhedra::with` did, and a point's `toi` on a ramp took 1.45 times as long.
- A rare case of a pair in a closed form is best a change to what the formula computes with, by a
  select, as `slack` is for two boxes of no width in 2D: a call for them, whatever it was handed, took
  two turned boxes' `toi` 1.4 times as long, and `slack` takes `toi_and_exit` 0.7 ns.
- Whether a vector is zero, or lies along an axis, is one comparison or a bitmask: `==` on a vector,
  or `|` of comparisons, is a branch for each component (#87, #88, #139).
- Four lanes go as glam's `Vec4`s, by its selects, as arrays of four were a branch each (#161).
  Arrays of eight stay vectors (#134). A vector's component is picked by a select too, as an index
  goes through memory unless it is a constant (#141).
- Take a closure by reference: as an `impl FnMut` handed on, LLVM called it out of line in the
  benchmark's binary, where diff-loops' build had it inlined (#123).
- What one step of GJK writes and the next reads in another width waits for the store, as a `Vec3` does,
  written number by number and read two at a time, or a simplex copied for each part that is looked at.
  So the ray cast's simplex holds `Vec3A`s, takes the ray's point as three `f32`s, and copies the nearest
  part's points alone, and the steps of the search that says yes or no are forced inline. Where a loop
  takes longer for having less to do, as without a dead test that read the points back (#318), look for
  such a wait.
- EPA makes its lists once, with room for every step, and a new face takes a removed one's place, so that
  the scan for the closest goes over the polytope's own faces alone. The polytope is a type with no support
  function in it, as what has one is compiled for each pair: that took 8% off both suites' builds.

The pairs by their types (#82, #83, #84, #206):

- Each query takes the basic pairs by a path of their own, by an `if` on a hidden constant,
  `Shape::BASIC`, whose other arm is left out once the query is monomorphized: so only their own code
  moves their loops. Any other pair goes by `primitive`, and hands the basic pairs to the same
  `basic_*` functions. The constants are booleans, as a `match` on an enum constant keeps every arm
  on stable 1.100.
- Every `if` on a hidden constant is on an inline `const`, as `if const { S::BASIC.0 }`, or on a
  `bool` constant of a type parameter as it is, either one alone or before an `&&` (fifteenth
  review): only then does rustc leave the other arm out itself. Otherwise it compiles both, and LLVM
  leaves one out only where it optimizes, which CI's build of the suites doesn't (`sealed.rs`).
- Each query takes two boxes turned different ways, and a box that doesn't turn and a segment along
  an axis, before it matches on the pair's forms, each after such an `if` in the query itself: in the
  function that finds them, its call stayed in the other pairs' loops, and in the matches, the test
  made 2D ball–capsule `cast` three times the size (#87).
- `Shape` isn't dyn compatible, as no trait with a constant is: a game with shapes of several kinds
  makes an enum of them.

The pairs held in an enum (#94, #115, #200, #204), whose way each crate's `by_type.rs` says:

- The pairs other than two points, balls or boxes go to a copy out of line, as `toi_others`, so that
  the basic pairs' loops don't hold every pair's code: `collides_others` inlined moved ten of them.
  Only 2D's casts take an upright box and segment inline before that.
- 3D's copy calls a function of each pair's own, and 2D's has the pairs inlined: in 2D, such calls
  gained a capsule's casts against a segment alone (sixteenth review).
- Each built-in shape's type gives up one of `BOX` and `SEGMENT`, and a new one has to: one that kept
  both could be any shape by `by_type::can_be_any`, and `by_own_type!` would hand it to itself for
  ever. So a new hidden constant needn't join that test (fourteenth review).

## The same on every machine

- auburn3d's answers are the same bits on every machine and in every build, for tarmac's replays.
  `tests/same.rs` holds each query to a number, which a change to the answers changes: say so in its
  pull request. `clippy.toml` lists what differs between machines, but for glam's `*` of a
  `Quat`, which it can't see: take `transformation`'s `product` and `turned`. Try ARM with bevy's glam
  too, another version, which fuses the products there: `features.yml`'s job for it is the check. glam
  without SIMD, and x86 built for the machine's own instructions, answer the same, and need none
  (eighteenth review).

## The casts

What they answer (#49):

- Every cast looks forward, from now on: `toi`, `cast` for how the shapes touch, and `toi_and_exit`
  for whether the moving shape gets through. A game that wants the past casts from where the shape
  was, so there are no casts over all of time.
- The three take the same entry, so that their times agree to the bit, and at rest, `collides`'
  answer.
- A query has a name a reader can say: `toi` is the field's own term, `toiae` was not.

Casts from far away (#162, #168, #174, #227):

- A cast's times are good only to a rounding of how far it came, so one that picks among slabs or
  crossings by when the path enters them picks by rounding near a tie. So each sweep starts its
  search where the path enters a bound of its own near the shapes, or measures from there, and its
  tolerances are roundings of the shapes' sizes, not of how far it starts: a term for that took a
  capsule 0.18 above a face as on it, from 1e5 away (#162).
- So the separating axis tests take a far cast's contact again from nearby, by 3D's `from_nearby` and
  2D's `hit_from_far`, and not by a wider tolerance. The time stays the far test's.
- Every other cast of a rounded shape does so too, through the support functions by
  `touch_from_nearby`, but the formula of a ball against a box, where asking would be a branch on the
  hot path: at a corner, its normal is off by a rounding of the path over the radius, which the `far`
  tests allow it by `by_formula`, and no other pair.
- Go on from nearby by moving `a` in the world, before any frame takes it: moved in a polyhedron's, a
  capsule's ends had each been rounded far away, which turned its segment.
- Ask whether shapes are far apart only once they touch: asked first, it slowed every cast that
  misses, and a game with no broad phase makes many such. No benchmark's pair takes 2D's
  `hit_from_far`, yet how it is called moves the casts' times.

GJK finds the point of its simplex nearest to the ray's, and whether a new one is nearer, in `f64`, in
both crates: a move's skin, 1/256 of the mover's size, is a few roundings of a set 150 times larger. In 3D
which is nearer is told by the squares in `f64` too, as a step towards a point far along an edge gains less
than an `f32` shows, and the next one the rest. In 2D none of 10 million scenes needed that. The way itself
goes on as an `f32` one: three `f64`s go through memory, and a move over prisms took 1.07 times as long.
Its ray cast asks for no stall: each step moves the ray's point, or takes in a point that the simplex didn't
have, and what ends it otherwise is the count of its steps.

Contacts at a curve through the support functions (#185 to #222), whose steps, and the case each is
there for, are in the docs of `toi.rs`, 3D's in full:

- Only a core that can be curved, a game's own shape or a ball or a capsule under an uneven scale,
  takes them, behind `Cores::CAN_CURVE`: a new step goes there too.
- Every query measures such a shape from its own origin, turned and scaled as `rotation_and_scale`
  says. In the world, far from its origin, a rounding of the shape's place turned the ways out, and
  steps were there only to take that back. A transformation that gives `None` is left so: no step is
  for it. `collides` and `penetrates` take the colliders' support functions from there, not the
  forms' cores, which a match on every call slowed.
- The shortest way out is the one along which the set reaches least, by its support points, exact to
  a rounding of the set's size, not of the reach, and not where `a` leaves, good only to the ray
  cast's tolerance. How far it goes and where the two then touch are at that reach too, by no ray: from
  a corner the way runs along a side of the set, which a ray back along it meets anywhere, by a
  rounding, and a move that started with a segment at a box's corner took it through the box.
- Compare distances, not their squares, which a radius turns into the radius times them.
- A step that swaps one shape's own point into the simplex says nothing where that shape's core is one
  point, as a ball's: hold the simplex to the contact before keeping it (#291).
- Before changing a step or taking one out, run both suites at 1000 times the cases, and look at what
  they don't hold, below. 2D keeps a few that only 3D's suite still needs, so that the two crates take
  one method, which a change to either reads once.
- For a cast's way out of such shapes, 3D's EPA takes 128 steps, and for `penetrates`, held to 1% of
  the depth, 64. More steps, or a heap for its closest face, aren't the way to the cases still wrong
  at 1000 times ([Performance](backlog/performance.md)).

Ties, and where the facing features miss (#146, #148, #159, #161, #163, #165):

- Where rounding puts a touch, or a way out, within a tolerance of another, a sweep takes whichever
  normal has the shapes the further apart, by `furthest_apart`: only the right one reaches their
  distance, so a wider tolerance can't make the answer worse. A rounding of the square of a distance
  is the distance times the shapes' size.
- Two touches tie by where the shapes are, not by when they come: along a path that grazes, they are
  a rounding over its slant apart in time, past any tolerance. So a box's sweep of a capsule's
  segment asks the first touch itself: short of the radius by more than an eighth of the tolerance
  along its normal, it takes the way between their nearest points there, which weighs ties by
  distance. A ball's or a capsule's `cast` against a polyhedron asks its edge's or corner's touch the
  same, and a time doesn't, which needs no normal. Two segments' ask by time, and need no more: once
  their normals are square, as below, no tie shows with one 100 times the other's size (nineteenth
  review).
- When two shapes touch, along a path that grazes, is one rounding over another, so it can be any time,
  and what else is over the same number can be anything: how far along a segment they touch, or which way
  the little that a velocity has across one points. So a quadratic's sooner root is no later than the
  other, by when the two are at most twice as far apart as now. Where along a segment they touch comes from
  where they are then, or from which side of the path each end is on. And a way across a segment is
  `segments::across`'s, which takes none from a rounding.
- A normal from an edge, or from a capsule's side, is square to it, in every sweep. The way from its
  nearest point has a part along it by rounding alone, which turns the normal by that over the radius,
  and the plane cuts in by the turn times the larger shape's length: no tie, so no check for ties
  finds it at a price worth paying, and one widened by that noise leaves planes in. So the part is
  taken out, whole where the nearest point is between the ends, and by `polyhedra::across`, up to a
  rounding, where it may be an end. With it gone, no rounding trips the check above at an eighth of
  the tolerance, and what ties slip through cut in by less.
- Where two cores touch but for a rounding, the way from one's nearest point to the other's is that
  rounding, and points anywhere: take the normal from the separating axis test, or a move goes in, and
  two segments' square on to both. Without that test, it is EPA's from a start as thick as the set, by
  `epa::touching`: a line through the shapes' middles can run along the face they touch at. Cores further
  apart than their radii don't touch, whatever that way is.
- Where EPA's next point is a corner of the face it is for, that face is a sliver, three points nearly on
  a line, whose normal is only rounding: stop there, and start again by `touching`. Put aside, with the
  rest gone on with, it left the polytope with no face to take in two of the scenes that have one.
- A capsule's segment whose ends are both within the radius of a box has the way between nearest points,
  not the first end's, which the other can be as near as but for a rounding. `hit` alone asks for it: in
  the sweep that a time shares, it took `toi` 12% longer.
- A core touches a segment or a polyhedron so within `TOLERANCE` of their size. A rounding turns the way
  between them by its share of how near they are, and the other normal's is longer by how near they are at
  most: by 16 roundings, which do for a box and a segment, two ends were left in each other by 0.3% of
  their radii. Which of the two normals has the cores further apart doesn't tell: a face's can have a rock
  further from a ball 100 times its size than GJK's has, by a rounding, and touches it beside the rock.
- The three sweeps, a polyhedron's, a box's and two segments', share their method, not their code,
  as what they could share is small (eleventh review): so what one of them gets wrong, look for in the
  other two, with one shape 100 and 1000 times the other (nineteenth review).
- Rounding can take an axis only nearly that of the touch, and the facing features then miss each
  other by a rounding over an edge's slope. So the point is where they overlap, or a corner only
  where the other holds it, and otherwise from GJK's nearest points, out of line and cold: `b`'s in
  3D, where `b` is the polyhedron, and their middle in 2D, as `b` can be a capsule's core. 3D's boxes
  and segments find the point first, and ask whether `a` holds it, but for its distance along the
  normal, as far from the origin that is a rounding of more than the tolerance. 2D's turned boxes
  take the end of the longer side, by a branch, as the other box reaches it by that side's slab.

## Boxes, segments and capsules

- Two boxes turned different ways take the separating axis test: 3D's in `b`'s frame, with no
  padding, which would have a cast hit early (#67), and 2D's as the formula of a point and a box that
  doesn't turn, twice, all of it inlined, as out of line `collides` took four times as long (#72).
- A ray is a point's cast, as `cast`'s docs say: a `Ray` type would be a second way to call it (#74).
- A segment is its two ends in its own frame, so a level's walls go at `Vec2::ZERO`. It has no width,
  so a point or a 3D segment touches one only where it is on it, as computed, with no tolerance (#75).
- In 2D, a point or a segment moving against a segment goes by where their lines cross, and by which
  side of the path each end is on, worked out from the end alone: so no ray goes between two walls that
  share a corner. The polygons' test took that moment across two flat slabs, and a ray missed a wall
  (#74). Its rare path along the segment's line answers no `None` that would tell the query the pair has
  no formula: then LLVM kept the support functions' cast in the loop (#86).
- Two shapes of no width touch for one moment as they pass through each other, and what finds it twice, by
  two parallel axes or from the set's two sides, has it a rounding apart, either way round. So where both
  are flat, the slabs are wider by that rounding: on every cast of 2D's turned boxes, and for the others
  where they miss, out of line, or in 2D they are cast as the segments that they are. The ray cast takes the
  set's two sides in order. And a normal comes from no length that can be a rounding: a ball's in front of a
  box's face is the face's, and a 3D capsule of no radius takes no sweep, whose normal is as long as the
  radius, but the support functions, or, against a polyhedron, the separating axes, as a segment.
- A box that doesn't turn and a segment along an axis are two boxes turned the same way, by the basic
  pairs' formulas, and any other box and segment go to a copy out of line (#87).
- A capsule is a box of no width along its segment, rounded by its radius, so its pairs with a
  point, a ball, a box, a segment or a capsule turned the same way are a point against a rounded
  box, a `RoundedPair`, by the formula of a ball against a box, inlined into the casts (#76, #77,
  #139, #152). Any other pair of a capsule's goes out of line.
- The test of whether the path starts in the rounded box, which the formula doesn't have, stays: a
  third of the pairs start there, and went on to the edges without it (#139).
- Where two segments nearly cross, the way out is the part of the short vector between them square
  on to both, or to the one whose inside the nearest point is in: otherwise `a.penetrates(b)` and
  `b.penetrates(a)` disagreed (#77).
- Two segments nearly along each other, or a capsule's side and a polyhedron's edge, take the way
  between them and where they are nearest from the part of one across the other, by 3D's `part_across`,
  whose docs say why, and never from their cross product. `f64` does as well, where a sweep needs the
  cross product itself. Edges within 8 roundings of parallel are the ends' and the corners'.
- A cylinder takes the support functions' path, as a game's own curved shape does, so its hidden constants
  say it can be one, but against a box or a polyhedron it asks the faces first, by `cylinders`' `FacePair`,
  whose docs say how. Nothing there goes by the face's size, which the support functions' tolerance does,
  and whether the cylinder comes onto the face is asked on the face's plane, not a skin above it, where
  sides that lean are elsewhere. `toi`, `cast`, `toi_and_exit` and a move take it from the one place, so
  that their times agree to the bit.
- Its way out by a face needs no GJK and no EPA, and is never held against EPA's, which the rounding of a
  large floor's support points has win. Where it can't say that the face's is the shortest, EPA's takes
  over, longer than the shortest by 1e-5 of the floor's size at most, not by the 1% of the depth it is held
  to: nothing shows at the hand-over (eighteenth review).
- Against a box, a segment or a capsule turned another way, a 3D capsule's casts sweep its segment,
  each touch worked out only where it holds, so that the first is when they touch, by a select, with
  no tolerance (#161, #165).

## Polyhedra

`Poly3d` (#117, #171):

- It is the hull of its points, in any order, as a mesh's are: its vertices are private, behind
  `vertices()`, and it is always convex.
- The hull is found on the points snapped to a grid of integers, by exact orientations in `i128`,
  so that its faces always close: by floats, it panicked. A point within 16 ulps of the hull of the
  others, the ray cast's tolerance, isn't a vertex: at 8, a turned grid kept its edges' points.
- `Shape3d` has no polyhedron, as `Shape2d` has no polygon: its vertices are an `Arc`. 3D has no
  `regular`, as there are only five regular polyhedra.

Its queries (#121, #123, #134, #159, #168):

- The separating axis test takes a pair only up to `MAX_EDGE_PAIRS`, one limit for every query, so
  that a cast at rest agrees with `collides`, though `collides` loses where the casts gain most
  (seventh review).
- A ball or a capsule takes the test of its core, and GJK's distance where the core is outside:
  through EPA, `penetrates` was off by 2.4e-3 of the shapes' size. Tried and no faster: a support
  function 8 vertices at a time, GJK before the edges, or stopping it past the radius.
- Their casts sweep the core across the faces' slabs widened by the radius, and then the edges and
  corners, 8 at a time, with no branch. But whether the core is over the face it crosses goes by the
  other slabs widened by 4 ulps of the shapes' size, and only on the side that faces the way that face
  does. By the tolerance, 1e-5 of it, a sliver's slab let it past the sliver's edge, and by nothing, a
  wall whose side is two faces in one plane but for a rounding, as one rounded far from its middle, let a
  walker through. Now, where only the tolerance has the core touch, GJK's distance says whether it does.

## Bounding boxes and moves

- `Collider::bounding_box` gives the least and greatest corners of the box along the world's axes,
  a tuple whose order its name gives: rustdoc finds it by `aabb`, which a reader can't say. It is
  for a game's own grid, as auburn has no broad phase. It is the box as computed, with no padding,
  which the randomized suites check to 16 ulps (#96).

`move_and_slide` (#56, #93, #113):

- What a character touches is found by casting along `vel`, not by what is nearest: along a floor
  of tiles, the nearest part of the next tile can be its rounded corner.
- 3D's is 2D's, by the same skin and the same `Slide` and `SlideHit`. Where sliding along the last
  hit goes into one before, or back against the way the move set out (Quake's guard), it slides
  along their crease, and stops if that does too. 2D has no crease to slide along, and stops there:
  sliding on up the second slope, a ball in a valley went side to side for ever.
- It slides along every hit, whatever its slant, with no mode that stops. A game steps up or stands
  on an edge by its own casts, from the hits' normals, as `tests/slide.rs` steps up a box. A
  parameter comes with a game that needs what that can't do.
- The way out of what a move starts in, and the step back from a hit, each go along one obstacle's
  normal, held against no other: between two that are nearly opposed, each goes into the other's skin
  by nearly as much. So what a mover touches, within `TOUCHING` of the skin, it goes no nearer, by
  either move, however long the step: up to the skin and a step back, on every step, took one pressed
  into a crease into the first wall, and into gaps narrower than itself. It is never deeper in a skin
  than a step back, gets into no gap under 2 skins wider than itself and through any 2.25 wider, as
  `tests/slide.rs` holds in both crates by walks of a minute. A change to the way out, the step back
  or what touches is tried so, over moves in a row: one move alone, as the suites make, ends in
  nothing (eighteenth review, #298).

A game's own moves, and the skin (#100):

- A walker's moves down onto the ground and up onto a step go by `move_and_collide`,
  `move_and_slide` stopped at its first hit, so that the skin stays auburn's and free to change: a
  `Collider::skin` would leave each game to work out how far short of a slanted hit to stop.
- It stops back along `vel`: stepped back along the normal, a move down onto an edge crept outwards.
  Touching already, it goes no nearer and doesn't move out, and has the first hit that
  `move_and_slide` has, which the suites hold the two to.

How they stay fast (#131, #136):

- Each obstacle's cast, and the start's test, is inlined into the move's loop, which finds the
  moving shape's form first, so that LLVM knows the pair. Only the casts through support functions,
  a polyhedron's and the sweeps are out of line. The grown pair is built from the forms as they are,
  with the skin on its radius: growing the forms copied each tile's box through memory. The obstacles
  that a ball's path comes beside an edge of are kept as one `BesideEdges`: each other way tried took a
  capsule's loop 1.6 times as long.

## Rigid bodies

- A joint is solved for where the step ends, not where it starts, and nothing moves the bodies back
  after. How their paths bend follows from how they turn, which the rounds change, so `Hold` looks at
  it again every 4 rounds (`LOOKS`): by one look before them, a chain gained energy as it swung, the
  longer the more, and at 1, 2 and 8, some chain gains more.
- What `Hold` sees ahead between rounds is by speeds the bodies won't end up with, a thin limb's most,
  so a joint's turning is taken to bend by no more than `BENDS`: without it, a ragdoll's limbs flew
  apart in some falls, at every size. It does as well at a quarter of its 0.05 and at four times.
- A contact with what stands still takes the same steps as before it could be with a body, by an
  `Option`, so that tarmac's runs stay the same to the bit.
- What bears a load starts from what the last step pushed (`Hold::start`, `Contact::start`), whole: by
  0.8 to 0.95 of it, a figure's feet crept. Shorter steps with fewer rounds didn't help. Not what a
  limit pushed: started from that, some falls of a ragdoll never came to rest. So a limb that leans on
  a limit still creeps, as `BACKLOG.md` has it.
- A step that starts so takes back a tenth at most of what a joint is apart or a motor is off (`TAKES`):
  by all of it, a chain of rods held out to the side gained speed out of nothing. A motor of 1e6 N m/rad
  in such a chain still needs 16 rounds: by 8, its rods flew. Less of it holds a longer chain and slows
  a motor, and a leg that bears a body creeps as much at 0.02 as at 0.5.
- The constants were set by a figure of 1.7 m at 240 steps a second. `BENDS`, `TAKES` and `LOOKS` are no
  lengths: a leg, a chain and a stack do the same from a hundredth to a hundred times the size, at steps
  longer by its square root. So try a change at two sizes so, and at 60 steps a second too, where what a
  link turns by in a step shows. `SLOP`, `RISES` and `MENDS` are meters (seventeenth review).
- `solve` and `start` are `solve_between` and `start_between` with nothing to push back, for a ground
  that is no `Body`. `unsink` moves a body that nothing holds, and `easing_out` pushes one that joints
  do: neither pair is two ways to do one thing.
- Each round goes from the ground up, contacts first: the other way, started so, a figure shook and fell.
- What holds a body up is a contact at each place of `each_touch`: by the deepest alone, every pile in
  `tests/resting.rs` falls.

## Where two shapes touch

`each_touch`, 3D's alone, as `dynamics` is:

- The places are the corners of what the two have in common, seen along the way out, whichever faces
  those are on, not one face clipped to another, as engines do: so none is lost at a fold. All of
  them, with no cut to four: a game drops what it doesn't need.
- They go to a closure, as they are as many as the shapes have corners, and most games make each one a
  contact at once: a `Vec` would cost each pair an allocation.
- They have no order or name to know one by from step to step: a game starts a contact from the
  nearest place of the last step's. `Touch` is `#[non_exhaustive]`, so that a name can come.
- The built-in shapes go through functions that aren't generic, so that no pair has a copy, and what
  only a game's own or stretched shape takes is behind `can_be_other`.
- Just apart, the axis that parts two shapes the most can be turned a little from the way between them, with
  no place along it, or one lower by far on a steep side. The places say which of the two to take, not how
  far apart each has them, which a rounding hides. And none is past the highest of `b` or the lowest of `a`,
  as the planes of two steep sides, each out by the tolerance, cross above the edge they meet at.
- A way out through a side that is joined to a neighbor's, as from a level tile or a road's slab, is the
  game's to leave out, and the body's corners over it the game's to add back where it leans: auburn sees
  two shapes, not the road.
- `Contact::from_touch` takes the origin of the query's shapes, as bodies are placed by `f64`s and
  shapes by `f32`s, a millimeter off 10 km out.

## The randomized suites and the build

The suites' truth (#117, #126, #183):

- Their polyhedra come from a pool for each kind of scene, and the truth finds a polyhedron's faces
  once, in its own frame: made and found for each scene, they took most of 3D's suite.
- They sample a game's own ball and capsule, `Round` and `Pill`, by their support functions alone,
  as `a` against every shape, the casts under fewer transformations than the other pairs, as the
  support functions' cast is the same for every pair.
- A ball or a capsule under an uneven scale is judged in the frame where one of the two is round,
  where whether they overlap, and so when, is exact. How deep is a search over the ways out, each
  one's reach exact, so that it can only take them for deeper. A new check asks for a side of a limit
  by `depth_or_bound`, not for the depth: `far` took 20 times as long by the search. An uneven config
  draws a quarter of the cases.
- `moves` moves the obstacle to where the two meet near the origin, as the skin of what moves is
  within a rounding of a place 1e4 away: aimed at from inside, a large one had them meet far out, and
  moves that the docs don't promise end inside. Its moves are a small part of the mover's size, as
  those that go wrong start within a few skins of a surface.
- What a game puts at one place by its own arithmetic, as two links at a joint, no random scene has
  there: `deep` puts two shapes' middles together, and `joined` an end, an edge or a side of each's core,
  where every other check passed capsules that were wrong in 13 to 16% of its scenes. `cornered` has the
  two touch by a corner of each, where a move took 27 of the suites' pairs through each other at 300 times
  the cases, and `touching` found one of them.
- A level is built on a grid, and nothing drawn anywhere lies as it does there: a face along a face, an edge
  over an edge, a path straight on, a pane through a pane. `grid` draws its scenes of halves and quarter
  turns (`sample::Grid`), with shapes of no width, and turned as a whole so that each rounding differs: on
  0.7.67, 120 of 2D's pairs and 91 of 3D's were wrong there, and none of the rest of the suites' tests. A
  new check draws its lengths by `Rng::length` and its ways by `Rng::heading`, so that it can be on one.
  As drawn, under a tenth of its scenes touch: `each_touch` puts a corner of one at a corner of the other,
  and half the time they just touch.
- On a grid, a bound can need more than elsewhere, as where a curve touches a flat face right over its edge.
  Replay a scene and trace it before loosening one: a pill that looked like such a case was GJK's fault.
- A cylinder's truth is the distance between the cores, by a formula against all but another cylinder.
  Two of them take the search over the ways out, 20 to 100 times as long as any other pair, so they draw
  a tenth of the cases, by `Config::fewer`.

What the suites don't hold (fifteenth review):

- One way out is held by its length alone, which grows with the square of the normal's angle from
  the shortest way, so that 0.06 rad off is within the slack on a curve of radius 1. The angle is
  held by how many of a test's ways out are more than 1e-2 rad off, 0.015% and two more at most, as
  where the reach is nearly level a rounding turns any one of them further. A step that turns normals
  a little less can pass: for such a change, print each `Report`'s count before and after, at 200
  times the cases of the `cast::own` tests.
- `each_touch` of shapes of like size is held to 4e-5 of both, and of one 10 or 100 times the other to
  8e-5 of the smaller and 128 roundings of how far they reach: at 16, 0.16% are wrong, the near end of one
  tail that thins to nothing, so the slack hides no other fault (eighteenth review). A place given is
  held to the surface of both, not to the sides that face each other, and a way out by how deep it is,
  not by a face's normal: turned off, the steps for those change no count (seventeenth review).
- Before a step goes or stays on what the suites answer, count the cases that take it, and ask
  which check would show what it does.
- A test that refuses a formula's answer is held only by a scene where nothing else would: a cylinder's
  way out by a face is refused under a thin shape 1 time in 13, in CI too, and the refusal alone decides
  about 1 scene at 20 times the cases. So a branch that runs isn't a branch that's held: make the scene
  by hand, with nudges, as `regressions.rs`' stick is (#296, nineteenth review).
- A branch that no test takes can be wrong, as two of 59 were, both the last resort where nothing else had
  found a place, given as the end or the middle of a shape's side: draw scenes near what takes it, and
  measure what it answers, before writing a test that holds it. One that its callers rule out goes. What
  stays with no test is there for a type's sake, as a `None` that no scene gives.
- EPA's second start where its polytope broke, and the hold of a simplex to the contact, are held by a
  cylinder's tests alone, `touching::cylinder_vec3` and `cast::cylinder::own_vec3`: other pairs take
  each, and no count of theirs changes without it (eighteenth review).
- A move's first hit is held by the plane of its normal, which can cut half a skin into the two, and
  its later hits by where the move ends alone.
- The contact of a path that grazes a curve: its normal is good to the root of a rounding, so where
  `touching` goes on along `b` from where a `cast` stopped, it holds the time alone, and the contact only
  if neither shape has a curve.
- A contact's point on a stretched curve is held along it only to the library's `TILT` times the
  curve's radius, and to the tolerance off it. To take the curve's own point instead of those found
  along tilted ways, a flat side has to be told from a curve: by how far the point moves with the
  tilt, more of 3D's casts were wrong at stretches up to 10, not fewer.

Neither glam nor bevy (#111):

- A crate built with neither fails by one `compile_error!`, by `with_vectors!` in `lib.rs`, which
  `features.yml` checks. glam is `dep:glam`, so `feature = "default"` stands for it: a `glam`
  feature would be a second way to say the default features.
- The crates declare no `rust-version`: forge's MSRV job would test the workspace with
  `--all-features`, which bevy holds at 1.94 (sixth review).

## The API

What it is (#57, #68, #78, #79):

- A query is a method of `Collider`, with no trait of its own: traits were a second way to call
  it. A trait can come back if a query against something other than a collider needs one.
- Only what a game calls is public: GJK, EPA and the ray cast are free to change. A game's own
  shape implements `Shape`, which asks for its support function and nothing else.
- One name for one thing, the same in 2D and 3D, as a collider's `transformation`. The two have the
  same API, but for what only one can: `Rotation2d` and angles in 2D, `area` and `volume`, `square`
  and `cube`.
- The casts answer when, so they take `vel` alone and look as far ahead as it takes:
  `move_and_slide` answers where, so it takes the step's `time` too. A cast with a horizon would be
  a second way to write `toi(..) <= dt`.
- An answer whose parts need names is a struct, as `CastHit` and `Slide`. `toi_and_exit` gives a
  tuple, whose order its name gives. `penetrates` keeps its name, the field's.
- No name in the prelude is one of bevy's, as a game takes both whole: two of a name are an error wherever
  it is used. So a cylinder is `Cylinder3d`, as bevy has a `Cylinder` for its meshes
  (`tests/ergonomics.rs`).
- Each public type has one path: a shape and `Primitive` in `shape`, a transformation in
  `transformation`, `CastHit` in `cast`, `Slide` in `slide`, `Touch` in `touch`, and `Rotation2d` at
  the root, as `Quat` is in 3D. A module of one type, or of trait impls alone, is private. The
  prelude has what a game names.
- `Collider::new` stays beside a shape's `at`: it is a `const fn`, for a collider in a `static`.
- A struct is `#[non_exhaustive]` only where a part waits to come, as `Touch`'s name, and `Motor`'s
  speed from 0.8.0: `CastHit` and `SlideHit` have none, and stay for a game to make (seventeenth review).
- 2D's rotation is `Rotation2d`: not `Complex`, as it is always of unit length, nor bevy's `Rot2`,
  which auburn2d can't take as it takes bevy's `Vec2`.
- `Shape2d` and `Shape3d` are `Copy` and exhaustive, with `const fn` constructors that take what
  the shapes' own `new` take: a new shape goes out with a release that breaks the API.
- With `bevy`, each crate converts its transformation into bevy's `Transform` and back as exactly as
  the two allow, and none drops a part without saying so.
- The hidden constants that pick a query's path are sealed, as they say which path auburn takes, not
  what a game means, and have to be free to change: a game keeps the defaults, which are always
  right (#89, #91). `sealed.rs`' doctests check that a game can't set or read one, each by one line
  in an example that compiles without it, as on stable, rustdoc doesn't check a `compile_fail`'s
  error code.
- A game with shapes of several kinds, polygons too, makes an enum that hands out each one's
  `primitive`, as `Shape2d`'s docs show (#128).

What waits, and for what (#99 to #167):

- What a walker does beside `move_and_slide`, standing at the edge of a ledge, stepping up and
  keeping to the ground, is a character controller's, above the base layer, which owes it only
  `move_and_collide`. The platformer's floor, walls and one-way platforms are its own.
- A velocity for each obstacle, and a field of `Slide` for what a move started or ended in, wait for
  a game that needs what moving in a mover's frame, or `penetrates`, can't do, and a skin other than
  1/256 of the shape's size for a game that needs one.
- auburn keeps glam 0.32 until the next release that breaks the API, and takes bevy's then, as a
  game shares auburn's vectors with bevy only at the same version. With it, `Poly2d` takes any
  points, as the hull of them, and gives its vertices by `vertices()`. 0.8.0 goes out with the
  first change a game needs that breaks the API, not before.
- The hull's faces, which `Poly3d` finds and doesn't keep, come with the first game or playground
  that draws a polyhedron made from points: one made from a mesh draws the mesh.
