# Notes for agents

## Backlog

What's next is tracked in `BACKLOG.md` at the repo root. It's shown as it stands on the
default branch, so it has to be true there.

- Sections: a `# Backlog` title, then `## Now` (one ordered list, in order), `## Later`,
  `## Done`. Later may be grouped under `###` headings; Now may not. Every item under Now
  is numbered `1.`, so that adding or removing one doesn't renumber the rest.
- An item is one list item of a line or two, and something that can be finished. If it needs
  more, it links to a details file as a plain Markdown link
  (`1. [Jump and fast fall](backlog/jump.md)`), deleted when the item is done. A details
  file starts with a link back, `[← Backlog](../BACKLOG.md)`, above its title. A standing
  practice (read the feedback first, audit the data) isn't an item: it goes in the repo's
  `CLAUDE.md`.
- An item that can't start before a date starts with it: "From 17 Dec: …". An item only the
  owner can do (a decision, a key, a setting on their account) starts with "Owner:".
- An item for the strongest model, as it's long, hard or read by others (a design, a book),
  starts with "Deep:"; a routine one (a pin bump, a rename), with "Light:". The rest take the
  default. A date goes first: "From 3 Jan: Deep: …". Which model and effort each means is
  agents' to say, in one place: no backlog names a model.
- Keep it current: move what you finished to Done in the same change, and put new ideas
  under Later instead of leaving them in the chat. Don't invent items.
- Done is newest first, a line each. It keeps about the last ten; git has the rest. A line
  needs no number for the pull request it goes in with (`git blame` finds that one), so don't
  guess it; name others that exist already, like another repo's (`(forge#59)`).
- Name an item by its words or its details file, not by its number: numbers shift when an
  item above it is done. Told a number, say the item's title back before you start.
- On "go", read `BACKLOG.md` and continue with the first item under Now that you can do:
  not the owner's, and not one still waiting for its date. Tell the owner which of theirs
  are waiting.
- Finish what you start, a thread in the cloud too: merge your own pull request once its checks
  pass, even if that releases or deploys, then deploy it, see that it works and go on to what's
  next. Don't stop at "ready for review" or wait for my yes, unless this file says so of the
  change. Ask only about what's out of the ordinary: money, deleting data, rewriting a public
  history, or what only I can judge or do. That's an "Owner:" item, and you go on with the rest.

## Tests

- Tests that fail because of a known bug are `#[ignore = "backlog/<slug>.md, ..."]`, naming
  every backlog item that has to land first. When an item lands, grep the tests for its
  details file, run them with `--ignored`, and un-ignore what passes. In the randomized
  suites (`tests/randomized`), move the pairs that pass into the main test instead.
- The randomized suites draw the same cases on every run. Check them at 20 times the cases
  before un-ignoring anything:
  `AUBURN_RANDOMIZED_SCALE=20 cargo test --profile randomized --all-features -- --ignored`.
  The profile is release's with debug assertions on, which turns off the forced inlining
  below and checks auburn's `debug_assert`s. It gives release's answers as fast, and builds
  either suite in under 40 s, where release took 11 minutes and 17 GB for 2D's.
- A case the randomized suites found can pass by rounding alone, as #219's did on x86-64, not on
  macOS. Before it becomes a regression test, run it with one shape's position nudged, 2000 times
  each by 0.01, 1 and 30 for a `huge` case, on the branch and on `main`, and set the test's
  threshold above the worst nudge, as 3D's
  `a_round_deep_in_a_pill_near_its_core_goes_out_the_shortest_way` does.
- auburn forces inlining by `#[cfg_attr(not(debug_assertions), inline(always))]`, never
  `#[inline(always)]` alone: forced in the suites' unoptimized build too, 2D's took 27 GB to
  compile, more than CI's runners have (#76). Built as CI builds them, 2D's takes 3.1 GB now, and
  3D's 2.1, 1.0 and 0.7 of them for the moves' checks (#261).
- In that build, each copy of a generic function is compiled whole, one for each pair under each
  transformation, whether the pair runs it or not, and one for each closure it is handed, as each
  closure is a type of its own. So what few pairs run goes behind a constant of the pair's types, as
  the steps at a curve do, which took 2D's suite from 2.8 GB to 5.0 without one (#207), and callers
  share one closure, as `Sweep::supports` (#211). After a change to the casts through the support
  functions, or to the suites' own checks, `python3 tools/ir-lines.py auburn2d` lists the suite's
  functions by their lines of LLVM IR and their copies: put what grew in the pull request.
- The suites' checks are compiled once, by a `check::Pair` with its types forgotten (#208): a new
  kind of query gets a trait of its own beside `Overlaps` and `Casts`, as every method of a trait is
  compiled for each pair, called or not. A change to the checks has to draw the same cases: print
  each `Outcome`'s counts in `Report::push`, before it and after, at 20 times the cases, and compare.

## Benchmarks

- `cargo bench -p auburn-benches` times the queries next to parry and the hand-written formula, and
  `move_and_slide` alone, in the groups [`benches/README.md`](benches/README.md) lists. For a change
  to a query's speed, or a move's, run the benchmarks it touches before and after it
  (`-- --save-baseline before`, then `-- --baseline before`) and put the numbers in the pull
  request.
- A change to GJK, EPA, the ray cast or the steps at a curve runs `own2d` and `own3d`, whose pairs
  alone take all of them: untimed, the steps at a curve took a game's own ball's `cast` in 3D from
  1.1 to 1.7 times parry's time to 11 to 27 (#185 to #194). Diff the support points they print
  with `main`'s first, by scene and the same at any load
  ([`benches/README.md`](benches/README.md#support-points)), and then time the scenes that moved.
- Run them on a quiet machine, `cat /proc/loadavg` first: another busy process inflates every time.
  Compare times taken on one machine, ratios to the formula too, as both move from one machine to
  another (eleventh review). The server is a Zen 2, `llvm-mca -mcpu=znver2`.
- Where the machine won't go quiet, take turns: for each pair, `main`'s binary and the branch's
  one after the other, two or three rounds at `--warm-up-time 0.5 --measurement-time 2`, and
  compare each one's best, by its ratio to the formula in the same run. At loads of 2 to 83 that
  gave what a quiet run did, to about 1 ns (#141). The load average lags a burst, so time again
  anything that moved by more than 5%.
- To time `main` beside a branch, give a worktree of `main` a target dir of its own: cargo hashes a
  workspace's crates by their path within it, and took the build of one checkout as fresh for the
  other's, so that both runs timed `main`. To time a move, replay its inputs: in a test that does
  more, LLVM inlined the rest into the move (#136).
- A time moves with where the code lands, as unrelated code changes: one of a few nanoseconds by up
  to one, the formula's too, and a longer loop's by up to 28%, its code the same. So before reading a
  change that small, diff the loop's assembly with the baseline's: if a short loop's is the same, so
  is its time once every function is aligned, by `-C llvm-args=-align-all-functions=6` (#165). That
  doesn't settle a longer one: time a build beside it whose code for the loop is the same, and
  compare the functions in the binaries that were timed, by `objdump -d` from each symbol to the
  next, with the addresses left out.
- How rustc splits the crate among codegen units changes a longer loop's code too, by up to 11% in 2D
  for a change it never runs. With both sides built under `CARGO_PROFILE_BENCH_CODEGEN_UNITS=1`, what
  is left is the change's own cost.
- The pairs start within 3 of each other along each axis, so what a change costs pairs that are far
  apart, and miss, doesn't show: time those too, with the 3.0 in `pairs2d.rs` and `pairs3d.rs` at 12
  and 40 in a scratch copy, for `main` and the branch alike (#227), and again with `vel` aimed from
  `a` to `b`, for the hits from there. To learn whether any pair takes a rare path, put an
  `eprintln!` in it for a moment and run the benchmark with `--test`, whose check against parry goes
  over all 1024 (#146).
- The pairs come in an order that never comes round, so that a branch on them costs what it would in
  a game (`Order` in `benches/common.rs`). So a query slower than the formula branches where the
  formula doesn't: count the conditional jumps in their loops. Times taken before #70, as in some of
  the code's comments, had the pairs in turn, which the branch predictor learned.
- The benchmarks' closures, wrappers and formulas are `#[inline(always)]`, and a formula goes in as
  `formula!(f)`, so that only auburn and parry decide what of theirs is inlined: keep new ones so.
  Within a formula, a helper takes no closure or `fn`, which LLVM called out of line, but a loop of
  its own for each (#138). `rg 'callq.*formula'` in the loops' assembly finds any that are called.
- After a change to the basic pairs' code, `python3 benches/diff-loops.py` lists the benchmark loops
  it moved, against `main` or another commit, and how: put what it says in the pull request, and time
  the loops it moved before keeping code to hold them where they were. #177 kept a wrapper for that,
  without which two of them took 0.39 times as long (#181). The other pairs' code never reaches those
  loops, but what the benchmarks share does, `common.rs`, `pairs2d.rs` and `pairs3d.rs` (#85), and so
  does the crates' version, in every symbol's hash: diff a change against its parent, not across a
  release's bump.
- To see why a query is slower than the formula, read the loop that times it, which the script writes
  to `target/loops/head/<id>.s` with the functions it calls: `llvm-mca` on its body estimates its
  cycles, and a call left in it hides which pair it is, so every other pair's code stays. The
  script's build can differ from the benchmark's (#123): where a loop times otherwise than its diff
  says, read `objdump -d` of the binary that `cargo bench --no-run` names.
- A query that the loop calls hands its answer back through memory, and a load wider than the
  callee's stores, as `black_box` makes for an `Option`, stalls for about 5 ns.
- A rare path kept as a call, `#[cold]` or not, slows the loop though it is never taken (#71), and
  so does one that takes what it needs by value (fourth review). A path that needs the forms in
  memory, as the polygons' test takes them by reference, is the exception: inlined, LLVM builds and
  stores them on every pass of a loop that never takes it, so it is a call that takes the colliders
  (#87).
- Branch where most pairs go one way, and answer there, as a game's formula does: a path from
  outside that misses a ball. Where they split about evenly, as which face of a box a point is
  nearest, whether a path that meets a ball is ahead, or whether two balls overlap, pick by
  `std::hint::select_unpredictable` between 1 and 0, and weigh by it (#71): LLVM makes a select
  between two vectors a branch, splits `all()` and `&&` into a branch for each part, tested in the
  order their inputs are ready, puts alike comparisons into one vector comparison and branches on
  each lane of it, and `f32::min` adds a fixup for NaN. Count the loop's jumps after each change.

## Design

The rules each change leaves the next: what to keep, and what not to try again, with why in a
clause. A rule is here if a change somewhere else could break it. What is about one function goes in
its docs instead, with the case each step is there for and what was tried in its place, so read those
before changing a function, or forcing it inline or out of line. The numbers stay in the pull request
a rule names. A pull request that chooses something adds a line or two here, under the heading it
belongs to, or changes one.

### Where the time goes

How performance and edge cases fit together (28 Nov 2026):

- The basic pairs, points, balls and boxes that don't turn, in 2D and 3D, have a closed form for
  every query, and are the hot path: as fast as the formula a game would write by hand. GJK and
  EPA are for the shapes and transformations without one.
- An edge case is settled by the definition, chosen so that the formula gives it without a branch
  where it can: touching counts as overlapping, and IEEE infinities handle a move along an axis. A
  special case may slow the general path, never the basic pairs. The benchmarks check that.
- A query computes only what it answers: `toi` doesn't look for the exit. Inputs outside the
  contract, as a non-convex polygon or a negative radius, are `debug_assert`ed.

What LLVM does with the queries, beside what Benchmarks says:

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
  the hot path (#165, #168, #170).
- Whether a vector is zero, or lies along an axis, is one comparison or a bitmask: `==` on a vector,
  or `|` of comparisons, is a branch for each component (#87, #88, #139).
- Four lanes go as glam's `Vec4`s, by its selects, as arrays of four were a branch each (#161).
  Arrays of eight stay vectors (#134). A vector's component is picked by a select too, as an index
  goes through memory unless it is a constant (#141).
- Take a closure by reference: as an `impl FnMut` handed on, LLVM called it out of line in the
  benchmark's binary, where diff-loops' build had it inlined (#123).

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

The pairs held in an enum (#94, #115, #200, #204), as each crate's `by_type.rs` says:

- Each query hands two points, balls or boxes that an enum hands out by `primitive` to itself first,
  as colliders of their own types, and the other pairs of those shapes to a copy out of line, as
  `toi_others`, so that the basic pairs' loops don't hold every pair's code: `collides_others`
  inlined moved ten of them. Only 2D's casts take an upright box and segment inline before that.
- That copy hands each built-in shape to its own types' path, as by their forms, a segment's pairs
  held in `Shape2d`s took up to 10 times as long. 3D's calls a function of each pair's own, with the
  colliders by value: with the pairs inlined into the copy, as 2D's are, their forms went through
  memory, and a box's `penetrates` against a segment took 2.4 times as long. In 2D, such calls gained
  a capsule's casts against a segment alone (sixteenth review).
- Each built-in shape's type gives up one of `BOX` and `SEGMENT`, and a new one has to: one that kept
  both could be any shape by `by_type::can_be_any`, and `by_own_type!` would hand it to itself for
  ever. So a new hidden constant needn't join that test (fourteenth review).

### The casts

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
- A second look takes as long as the first cast, so ask for it by the rounding it takes back:
  `FAR_ROUNDED` is 64 times the shapes' size, where the `far` tests find nothing wrong up to 256. At
  2 and 4 times, a hit from 40 away took up to 1.9 times as long, for the same contact.
- Go on from nearby by moving `a` in the world, before any frame takes it: moved in a polyhedron's, a
  capsule's ends had each been rounded far away, which turned its segment.
- Ask whether shapes are far apart only once they touch: asked first, two turned boxes 40 apart took
  1.7 times as long to miss, and a game with no broad phase casts against many such. No benchmark's
  pair takes 2D's `hit_from_far`, yet how it is called moved the casts by up to 1.2 times.

Contacts at a curve through the support functions (#185 to #222), whose steps, and the case each is
there for, are in the docs of `toi.rs`, 3D's in full:

- Only a core that can be curved, a game's own shape or a ball or a capsule under an uneven scale,
  takes them, behind `Cores::CAN_CURVE`: a new step goes there too.
- Every query measures such a shape from its own origin, turned and scaled as `rotation_and_scale`
  says. In the world, 1e4 from its origin, a rounding of the shape's place turned 7% of the ways out
  by more than 1e-2 rad, and Newton's method on that turn, a second tilt and a slack for the rounding
  were there to take it back. Only a transformation that gives `None` is left so: no step is for it.
  `collides` and `penetrates` take the colliders' support functions from there, not the forms' cores,
  which a match on every call made up to 3 times as slow.
- The shortest way out is the one along which the set reaches least, by its support points, exact to
  a rounding of the set's size, not of the reach, and not where `a` leaves, good only to the ray
  cast's tolerance.
- Compare distances, not their squares, which a radius turns into the radius times them.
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
- Where two cores touch but for a rounding, the way from one's nearest point to the other's is that
  rounding, and points anywhere: take the normal from the separating axis test, or a move goes in.
  Without that test, it is EPA's from a start as thick as the set, by `epa::touching`: a line through
  the shapes' middles can run along the face they touch at. Cores further apart than their radii don't
  touch, whatever that way is.
- The three sweeps, a polyhedron's, a box's and two segments', share their method, not their code,
  as what they could share is small (eleventh review).
- Rounding can take an axis only nearly that of the touch, and the facing features then miss each
  other by a rounding over an edge's slope. So the point is where they overlap, or a corner only
  where the other holds it, and otherwise from GJK's nearest points, out of line and cold: `b`'s in
  3D, where `b` is the polyhedron, and their middle in 2D, as `b` can be a capsule's core. 3D's boxes
  and segments find the point first, and ask whether `a` holds it, but for its distance along the
  normal, as far from the origin that is a rounding of more than the tolerance. 2D's turned boxes
  take the end of the longer side, by a branch, as the other box reaches it by that side's slab.

### Boxes, segments and capsules

- Two boxes turned different ways take the separating axis test: 3D's in `b`'s frame, with no
  padding, which would have a cast hit early (#67), and 2D's as the formula of a point and a box that
  doesn't turn, twice, all of it inlined, as out of line `collides` took four times as long (#72).
- A ray is a point's cast, as `cast`'s docs say: a `Ray` type would be a second way to call it (#74).
- A segment is its two ends in its own frame, so a level's walls go at `Vec2::ZERO`. It has no width,
  so a point or a 3D segment touches one only where it is on it, as computed, with no tolerance (#75).
- In 2D, a point or a segment moving against a segment goes by where their lines cross: the
  polygons' test took that moment across two flat slabs, and a ray missed a wall (#74). Its rare path
  along the segment's line answers no `None` that would tell the query the pair has no formula: then
  LLVM kept the support functions' cast in the loop (#86).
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
- Where two segments lie nearly along each other, that part and where they are nearest both come from
  the part of one across the other, by 3D's `part_across`, and never from their cross product, a
  rounding there, by which `collides` had capsules 1.5 apart touching. `f64` does as well, where the
  sweep needs the cross product itself.
- Against a box, a segment or a capsule turned another way, a 3D capsule's casts sweep its segment,
  each touch worked out only where it holds, so that the first is when they touch, by a select, with
  no tolerance (#161, #165).

### Polyhedra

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
  corners, 8 at a time, with no branch: with one each, a ball against a ramp took 0.5 µs more. But
  whether the core is over the face it crosses goes by the other slabs widened by 4 ulps of the
  shapes' size, and only on the side that faces the way that face does. By the tolerance, 1e-5 of
  it, a sliver's slab let it past the sliver's edge, and by nothing, a wall whose side is two faces
  in one plane but for a rounding, as one rounded far from its middle, let a walker through.
- A side against an edge nearly along it: `m`, their cross product, and where they are nearest both
  come from the one's part across the other, taken once, so that its rounding is a move of an end by
  as much. Taken each from the vectors themselves, they were roundings in two directions, over the
  angle and its square. Edges within 8 roundings of parallel are the ends' and the corners'.

### Bounding boxes and moves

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

A game's own moves, and the skin (#100):

- A walker's moves down onto the ground and up onto a step go by `move_and_collide`,
  `move_and_slide` stopped at its first hit, so that the skin stays auburn's and free to change: a
  `Collider::skin` would leave each game to work out how far short of a slanted hit to stop.
- It stops back along `vel`, not back past where it set out: stepped back along the normal, a move
  down onto an edge crept outwards. Touching already, it goes no nearer and doesn't move out.

How they stay fast (#131, #136):

- Each obstacle's cast, and the start's test, is inlined into the move's loop, which finds the
  moving shape's form first, so that LLVM knows the pair. Only the casts through support functions,
  a polyhedron's and the sweeps are out of line. The grown pair is built from the forms as they are,
  with the skin on its radius: growing the forms copied each tile's box through memory.
- A hit finds its point only once it is the move's first, and a hit beside a box's edge is looked for
  after the rest, only where it comes sooner: a cast looks ahead as far as it takes, so a path down
  onto a floor comes beside the edges of the tiles ahead.

### Rigid bodies

- A joint is solved for where the step ends, not where it starts, and nothing moves the bodies back
  after. How their paths bend follows from how they turn, which the rounds change, so `Hold` looks at
  it again every 4 rounds: by one look before them, a chain of three links gained 0.9 of what it had
  to swing by in 20 s, and one of six, 6 times as much.
- What `Hold` sees ahead between rounds is by speeds the bodies won't end up with, a thin limb's most,
  so a joint's turning is taken to bend by no more than `BENDS`: without it, limbs flew apart, 6 of 400
  falls of a ragdoll.
- A joint past its limit comes back at its own pace, held both ways: held back alone, it kept the
  speed it came back at, and flew on.
- A contact with what stands still takes the same steps as before it could be with a body, by an
  `Option`, so that tarmac's runs stay the same to the bit.
- A joint's drag and motor are solved for the speed the step ends with, so neither can be too stiff.
- What bears a load starts from what the last step pushed (`Hold::start`, `Contact::start`), whole: by
  0.8 to 0.95 of it, a figure's feet crept. Shorter steps with fewer rounds didn't help. Not what a
  limit pushed: started from that, 1 fall of a ragdoll in 16 never came to rest. So a limb that leans on
  a limit still creeps, by 0.7 mm/s for a figure's feet with its knees straight.
- A step that starts so takes back a tenth at most of what a joint is apart or a motor is off (`TAKES`):
  by all of it, a chain of rods held out to the side gained speed out of nothing. A motor of 1e6 N m/rad
  in such a chain still needs 16 rounds: by 8, its rods flew.
- Each round goes from the ground up, contacts first: the other way, started so, a figure shook and fell.
- `DMat3::inverse` rounds otherwise in glam 0.32 than in bevy's 0.33, so `dynamics` has its own, as
  its runs are the same to the bit with both.
- What holds a body up is a contact at each place of `each_touch`: by the deepest alone, every pile in
  `tests/resting.rs` falls.

### Where two shapes touch

`each_touch`, 3D's alone, as `dynamics` is:

- The places are the corners of what the two have in common, seen along the way out, whichever faces
  those are on, not one face clipped to another, as engines do: so none is lost at a fold. All of
  them, with no cut to four: a game drops what it doesn't need.
- They go to a closure, as they are as many as the shapes have corners, and most games make each one a
  contact at once: a `Vec` would cost each pair an allocation.
- They have no order or name to know one by from step to step: a game starts a contact from the
  nearest place of the last step's. `Touch` is `#[non_exhaustive]`, so that a name can come.
- Each ball of a capsule has its own way out, but the whole capsule's where its center is in the other
  shape, or its own is over 60° off that: otherwise an end that came out below a thin plate was pushed
  on down.
- Boxes and polyhedra are turned into the frame seen along the way out first, where a place's height
  and where it is across are its coordinates: a crossing of two edges is then one branch.
- The built-in shapes go through functions that aren't generic, so that no pair has a copy, and what
  only a game's own or stretched shape takes is behind `can_be_other`.
- A way out through a side that is joined to a neighbor's, as from a level tile or a road's slab, is the
  game's to leave out, and the body's corners over it the game's to add back where it leans: auburn sees
  two shapes, not the road.
- `Contact::from_touch` takes the origin of the query's shapes, as bodies are placed by `f64`s and
  shapes by `f32`s, a millimeter off 10 km out.

### The randomized suites and the build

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

What the suites don't hold (fifteenth review):

- One way out is held by its length alone, which grows with the square of the normal's angle from
  the shortest way, so that 0.06 rad off is within the slack on a curve of radius 1. The angle is
  held by how many of a test's ways out are more than 1e-2 rad off, 0.015% and two more at most, as
  where the reach is nearly level a rounding turns any one of them further. A step that turns normals
  a little less can pass: for such a change, print each `Report`'s count before and after, at 200
  times the cases of the `cast::own` tests.
- `each_touch` at 200 times the cases is wrong on 7 of 8 million, each on a sliver, by up to 1e-3 of its
  size: a place that rounding puts on the other side of an edge.
- Before a step goes or stays on what the suites answer, count the cases that take it, and ask
  which check would show what it does.
- A move's first hit is held by the plane of its normal, which can cut half a skin into the two, and
  its later hits by where the move ends alone.
- A contact's point on a stretched curve is held along it only to the library's `TILT` times the
  curve's radius, and to the tolerance off it. To take the curve's own point instead of those found
  along tilted ways, a flat side has to be told from a curve: by how far the point moves with the
  tilt, half as many casts were wrong in 2D at stretches up to 3 and as many in 3D, and at up to 10,
  7 times as many in 3D.

Neither glam nor bevy (#111):

- A crate built with neither fails by one `compile_error!`, by `with_vectors!` in `lib.rs`, which
  `features.yml` checks. glam is `dep:glam`, so `feature = "default"` stands for it: a `glam`
  feature would be a second way to say the default features.
- The crates declare no `rust-version`: forge's MSRV job would test the workspace with
  `--all-features`, which bevy holds at 1.94 (sixth review).

### The API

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
- Each public type has one path: a shape and `Primitive` in `shape`, a transformation in
  `transformation`, `CastHit` in `cast`, `Slide` in `slide`, `Touch` in `touch`, and `Rotation2d` at
  the root, as `Quat` is in 3D. A module of one type, or of trait impls alone, is private. The
  prelude has what a game names.
- `Collider::new` stays beside a shape's `at`: it is a `const fn`, for a collider in a `static`.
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
- A heightfield waits under Later beside tilemaps: a `Poly3d` of three points is a triangle, and a
  prism's depth keeps a walker from catching on the edge between two from below.
- auburn has no switch of its own for its forced inlining apart from debug assertions, which cost
  the city's walker 0.18 µs a step at most in its debug build (#127).

## Reviews

- Every ten or so merged pull requests, and before a release that breaks the API, review: the
  public API (names, what each query answers, two ways to do one thing, what nothing uses),
  and what the pull requests since the last review chose, against what came of it
  (measurements that no longer hold, workarounds that stayed). Done lines and `git log` show
  when the last one was.
- A review is an item under Now, with a details file of what it is to look at. Its findings
  go into `BACKLOG.md`, and what it settles under Design, as rules, in a few lines: not the
  timings it checked, which its pull request keeps. Put the next one in when it is due.
- It reads the city's log of what got in its way, `git -C ~/repos/city show origin/main:FRICTION.md`
  once that is fetched, and doesn't wait to be handed it: a capsule that went through a `Poly3d`
  since 0.7.13 was in it, with the code that shows it, and no suite drew such a hull (sixteenth
  review).
- It cuts this file back under 40 KB, by what Design's opening says belongs here: every session reads
  it whole, and it grew to 140 KB in 18 days (#179), and from 39 to 63 in the nine after.
- It runs both randomized suites whole at 1000 times the cases, which a pull request's 20 times
  can't reach: `AUBURN_RANDOMIZED_SCALE=1000 cargo test --profile randomized --all-features -p
  auburn3d --test randomized -- --test-threads=22`, and `-p auburn2d` beside it. They take 5.3 and
  4.4 hours of CPU, 16 minutes on the 48 CPUs that the runner's container has by
  `/sys/fs/cgroup/cpu.max`, and 23 beside other sessions (sixteenth review). The tenth's found 12
  wrong casts of 3 million there that 100 times had missed.
- To try a constant's values, a scratch build reads it from the environment, one build for every
  value. A switch for each step, and a count of the casts that take it, printed as the process ends,
  say which steps still run and what each is for (fifteenth review).
- `python3 tools/api-diff.py v0.7.45`, with the last review's release, says which public items
  came, went or changed since, their docs too, by rustdoc's JSON with every feature and the
  hidden items.

## Decisions

- auburn is the collision code every game would otherwise write itself, from a bullet hell to
  a platformer: overlaps, the shortest way out, casts, and helpers such as `move_and_slide`,
  called from the game's own movement and physics. Performance comes first, and each use has
  the simplest API that does it (owner, 28 Nov 2026).
- It grows from the bottom up. A layer above, such as projectiles with a range and continuous
  collision, tilemap collision, or a 2D or 3D character controller, comes only once the layer
  below is right (owner, 28 Nov 2026).
- No broadphase and no world, for the foreseeable future (owner, 28 Nov 2026).
- auburn is shared: physics that a second game could use is committed here and is auburn's own, and
  games take it from crates.io, not by a fork or a commit (owner, 28 Dec 2026). `CONTRIBUTING.md`
  says how.
- Rigid bodies and joints are part of it, in the crates there are, not one of their own (owner, 28 Dec
  2026). They are `auburn3d::dynamics`, always built, as it is small and shares no code with the
  queries' loops. In 3D alone until a 2D game wants them.
- The agent leads the project's design and maintenance; the owner tests it and answers
  questions (owner, 27 Nov 2026).
- Releases are up to the agent (owner, 27 Nov 2026). Merging a version bump releases it
  (`.github/workflows/release.yml`), so a bump goes in a pull request of its own.
- The two core dumps #216 committed stay in the history: the token they held is changed and
  opens nothing, and a rewrite would break the tags and every clone (owner, 22 Dec 2026).
