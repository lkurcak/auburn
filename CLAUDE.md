# Notes for agents

## Backlog

What's next is tracked in `BACKLOG.md` at the repo root. It's shown as it stands on the
default branch, so it has to be true there.

- Sections: a `# Backlog` title, then `## Now` (one ordered list, in order), `## Later`,
  `## Done`. Later may be grouped under `###` headings; Now may not. Every item under Now
  may be numbered `1.`, so that removing one doesn't renumber the rest.
- An item is one list item of a line or two, and something that can be finished. If it needs
  more, it links to a details file as a plain Markdown link
  (`1. [Jump and fast fall](backlog/jump.md)`), deleted when the item is done. A details
  file starts with a link back, `[← Backlog](../BACKLOG.md)`, above its title. A standing
  practice (read the feedback first, audit the data) isn't an item: it goes in the repo's
  `CLAUDE.md`.
- An item that can't start before a date starts with it: "From 17 Dec: …". An item only the
  owner can do (a decision, a key, a setting on their account) starts with "Owner:".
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

## Tests

- Tests that fail because of a known bug are `#[ignore = "backlog/<slug>.md, ..."]`, naming
  every backlog item that has to land first. When an item lands, grep the tests for its
  details file, run them with `--ignored`, and un-ignore what passes. In the randomized
  suites (`tests/randomized`), move the pairs that pass into the main test instead.
- The randomized suites draw the same cases on every run. Check them at 20 times the cases
  before un-ignoring anything:
  `AUBURN_RANDOMIZED_SCALE=20 cargo test --profile randomized --all-features -- --ignored`.
  The profile is release's with debug assertions on, which turns off the forced inlining
  below and checks auburn's `debug_assert`s: 2D's suite builds in 86 s at 2.0 GB, where
  release takes about 11 minutes and 17 GB, and 3D's in 64 s at 1.7 GB with its polyhedra,
  where release took about 3 minutes before them (seventh review). They run as fast as in
  release, and give the same answers, since Rust doesn't let inlining change a float's result.
- auburn forces inlining by `#[cfg_attr(not(debug_assertions), inline(always))]`, never
  `#[inline(always)]` alone. The randomized suites use each query for every pair under every
  transformation, and in an unoptimized build nothing folds away the arms a pair never takes,
  so each use carried them all. 2D's suite took 31 s and 10.8 GB to compile before capsules,
  and 107 s and 27 GB with them, more than CI's runners have: built as CI builds it, it takes
  14 s and 2.8 GB now, and 3D's 11 s and 2.3 GB, with its polyhedra (seventh review). The
  benchmarks' profile has no debug assertions, and their code is the same to the byte (#76).

## Benchmarks

- `cargo bench -p auburn-benches` times the queries next to parry and the hand-written formula:
  the basic pairs in `queries2d` and `queries3d`, the pairs a game has most of segments and
  capsules in `segments2d` and `segments3d`, the basic pairs held in an enum of shapes in
  `enums2d` and `enums3d`, and a polyhedron's pairs, with no formula, in `polyhedra3d`, and
  `move_and_slide` alone, a character running on a floor of tiles, in `slide2d` and `slide3d`,
  and on a slope of prisms and a ramp of turned boxes in `slide3d`
  ([`benches/README.md`](benches/README.md)). For a change to a query's speed, or a move's, run
  the benchmarks it touches before and after it (`-- --save-baseline before`, then `-- --baseline
  before`) and put the numbers in the pull request.
- Run them on a quiet machine: another busy process inflates every time. `cat /proc/loadavg`
  first. Compare times taken on one machine, ratios to the formula too: with the same loops, the
  formula's capsule–box `cast` at `Vec3` took 30.6 ns where #139 was timed and takes 38.5 on the
  server's Zen 2, and ball–box `toi_and_exit` at `Vec3` 1.11 times the formula's time there and
  1.18 here (eleventh review). `llvm-mca -mcpu=znver2` is the server's.
- Times of a few nanoseconds move by up to one when unrelated code changes, the formula's too,
  as the code lands elsewhere in the benchmark: rerun before reading a change that small, and
  diff the loop's assembly with the baseline's. If it is the same, the change is where it
  landed.
- The pairs come in an order drawn as the loop goes, which never comes round again (`Order` in
  `benches/common.rs`). Taken in turn, the branch predictor learned which pairs hit, as far as
  where the loop landed let it: 3D box–box `penetrates` at `Vec3` took 1.5 ns before #67 and
  6.4 since, with the loop the same to the byte, and 15.9 at random, until #71 took out the
  branches the formula doesn't have. A branch on the pairs costs what it would in a game: the
  formula's `penetrates` takes 8.6 ns there to its `collides`' 1.4, though it branches only on
  whether the boxes overlap, one pair in four, and on the face. So a query slower than the
  formula branches where the formula doesn't: count the conditional jumps in their loops.
  Times taken before #70, as in some of the code's comments, had the pairs in turn.
- A query that the loop calls out of line hands its answer back through memory, and a load
  wider than the callee's stores, as `black_box` makes for an `Option`, stalls for about
  5 ns, whatever the query. The benchmarks' own closures and wrappers, and the formulas, are
  `#[inline(always)]` (`benches/common.rs`), so that only auburn and parry decide what of
  theirs is inlined: keep new ones so. A formula goes in as `formula!(f)`, a closure: passed as
  itself, a function goes through the shim that makes it a `Fn`, which LLVM left out of line
  for the larger ones, though the function is `#[inline(always)]`. So within a formula: a helper
  of 3D's rounded box that took the query of an edge as a closure and `f32::min` as a `fn` called
  both out of line, where a loop of its own for each is inline (#138). `rg 'callq.*formula'` in
  the loops' assembly finds any that are called.
- After a change to the basic pairs' code, `python3 benches/diff-loops.py` lists the benchmark
  loops it moved, against `main` or another commit, and how: the instructions that came or
  went, the jumps and the calls, and the functions they call that changed, auburn's out-of-line
  ones included ([`benches/README.md`](benches/README.md)). Put what it says in the pull
  request. The other pairs' code never reaches those loops: see the pairs by their shapes'
  types, under Design. Nor does the segments' and capsules' benchmarks' code, as the basic
  pairs' are binaries of their own: rustc splits a crate into units of code generation by their
  sizes, and what LLVM makes of a loop depends on which of its callees share its unit. A change
  to the code the benchmarks share, `common.rs` and `pairs2d.rs`, still moves them: #85's
  `compare` moved 22 of the basic pairs' loops, by registers, and 3D box–box `cast` under
  `Transform3d` took 227 ns instead of 219, and its `toi_and_exit` 137 instead of 141. Diff the
  loops after such a change too. So does the crates' version, which goes into every symbol's
  hash: #156's code built at 0.7.19 and at 0.7.23 differs in four of `enums2d`'s loops, by stack
  slots and a spill, so diff a change against its parent, not across a release's bump (eleventh
  review). The script's build emits assembly, and can differ from the binary the benchmark runs:
  in #123, the binary called a closure's shim out of line for each of a polyhedron's faces, where
  the script's build had it inlined. Where a loop times otherwise than its diff says, look for its
  calls in `objdump -d` of the binary, whose path `cargo bench --no-run` prints:
  `target/release/build/auburn-benches/<hash>/out/`, as cargo 1.100 lays it out.
- To see why a query is slower than the formula, read the loop that times it: the script
  writes each one to `target/loops/head/<id>.s`, by benchmark id, followed by the functions it
  calls. `llvm-mca -mcpu=znver4` on a loop's body estimates its cycles. A call left in it hides
  which pair it is, so every other pair's code stays, and a branch on a sign mispredicts on
  random inputs. Each loop is a `Bencher::iter`, which LLVM merges with any other that is the
  same to the byte, as parry's loops of a pair at `Vec2` and under `Transform2d` are: the
  script finds each benchmark's from its pair's `queries`, through the calls and vtables.
- A rare path kept as a call, `#[cold]` or not, slows the loop though it is never taken: 2D
  ball–ball `toi` took 10.1 ns with `point_ball_times_scaled` a `#[cold]` call, and 7.8 with
  it inlined (#71). So does one that takes what it needs by value: #86's path along a
  segment's line takes two vectors, and kept a cold call, it costs a ray's casts 0.2 to 0.4 ns
  (fourth review). A path that needs the forms in memory, as the polygons' test takes them by
  reference, is the exception: inlined, LLVM builds and stores them on every pass of a loop that
  never takes it, and a box's `toi` against a segment took 14.2 ns, where it takes 5.4 with that
  path a call that takes the colliders (#87).
- Branch where most pairs go one way, and answer there, as a game's formula does: a path from
  outside that misses a ball. Where they split about evenly, as which face of a box a point is
  nearest, whether a path that meets a ball is ahead, or whether two balls overlap, pick by
  `std::hint::select_unpredictable` between 1 and 0, and weigh by it: LLVM makes a select
  between two vectors a branch, splits `all()` and `&&` into a branch for each part, tested in
  the order their inputs are ready, puts alike comparisons into one vector comparison and
  branches on each lane of it, and `f32::min` adds a fixup for NaN. Count the loop's jumps
  after each change. So 2D box–box `penetrates` takes 8.3 ns, where the formula's, which
  branches on the face, takes 10.0, and 2D ball–ball `toi` 8.1, where it took 14.4 with a
  branch on whether the balls overlap.
- To time `main` beside a branch, give a worktree of `main` a target dir of its own. In this
  one's, cargo took the build of one checkout as fresh for the other, as it hashes a
  workspace's crates by their path within it, and both runs timed `main`.

## Design

How performance and edge cases fit together (agent, 28 Nov 2026):

- The basic pairs, points, balls and boxes that don't turn, in 2D and 3D, have a closed form
  for every query, and they are the hot path: as fast as the formula a game would write by
  hand. GJK and EPA are for the shapes and transformations without one. They bring edge
  cases of their own (tolerances, iteration caps, degenerate simplices) that the formulas
  don't have.
- An edge case is settled by the definition, chosen so that the formula gives it without a
  branch where it can: touching counts as overlapping, and IEEE infinities handle a move
  along an axis. A special case may slow the general path, never the basic pairs. The
  benchmarks check that.
- A query computes only what it answers: `toi` doesn't look for the exit.
- Inputs outside the contract, such as a non-convex polygon or a negative radius, are
  `debug_assert`ed, at no cost in release builds.

The casts (agent, 29 Nov 2026, #49):

- Every cast looks forward, from now on: `toi`, `cast` for how the shapes touch, and
  `toi_and_exit` for whether the moving shape gets through, as a bullet through a wall. A game
  that wants the past casts from where the shape was, so there are no casts over all of time:
  `tttoi` and `tttoiae` went.
- A query has a name a reader can say: `toi` is the field's own term, `toiae` was not.

`move_and_slide` (agent, 30 Nov 2026, #56):

- What a character touches is found by casting along `vel`, not by what is nearest to it: along
  a floor of tiles, the nearest part of the next tile can be its rounded corner, whose normal is
  turned up and back, while a cast along `vel` reaches the face beside it first. So a step too
  short to reach the skin counts the cast's hit as touching if the character is within a sliver
  of the skin of it along the normal, however far ahead along `vel` the cast found it.

Two 3D boxes turned different ways (agent, 1 Dec 2026, #67):

- They go through the separating axis test, in `b`'s frame, where the cross product of one of
  `b`'s edges with one of `a`'s is exact. Each span is worked out along the axis as computed,
  with no tolerance added: an axis that rounding turns, as two nearly parallel edges' is, still
  tests the boxes as they are, and the cast's slab across it stays as wide as theirs. The
  usual shortcut, which takes those spans from the rotation's other entries and pads them
  against rounding, widens that slab by the padding over the sine of the edges' angle: where
  two nearly parallel edges meet first, it would bring the hit early.

Two 2D boxes turned different ways (agent, 3 Dec 2026, #72):

- They have a test of their own, from `b`'s frame: `a`'s center is in a box along `b`'s axes
  and in one along `a`'s, each of half size how far the two reach together, so each query is
  the formula of a point and a box that doesn't turn, twice. Polygons keep the polygons' test.
- It is inlined, all of it since #84: out of line, the boxes reached it through memory, read
  back with loads wider than the stores that wrote them, and `collides` took 16.8 ns instead of
  3.9. Each query takes two turned boxes first, by type, as 3D's do (#83), so no other pair's
  code has the test, and a change to it moves only two turned boxes' loops.

Segments and rays (agent, 3 Dec 2026, #74):

- A ray is a point's cast. A `Ray` type or a `raycast` would be a second way to call it: `cast`'s
  docs say so instead, and rustdoc finds `cast` by `ray`.
- A segment is its two ends in its own frame, so a level's walls go at `Vec2::ZERO`, their
  ends where they are in the world.
- A point or a segment moving against a segment goes by where their lines cross. The polygons'
  test takes that one moment across two flat slabs, one along each normal, and rounding can put
  one slab's entry after the other's exit: a ray missed a wall turned by a quarter turn. A path
  along the segment, at rest, or against a segment of one point goes through the polygons'
  test, which has no flat slab there, but for a point at rest since #86. Against the other
  shapes, a segment is a polygon of two vertices, with one edge's normal.
- Only the crossing's arm inlines the touch it makes of its span, by a copy of `from_span`
  that is `#[inline(always)]`: as a call, LLVM kept the cast through support functions in a
  ray's loop, and `toi` took 21.2 ns instead of 17.4. Inlined everywhere, it changed thirteen
  of the other pairs' loops, and 2D box–box `cast` at `Vec2` took 13.1 ns instead of 12.6.
  Since #86, only two segments take that arm.

Segments in 3D (agent, 3 Dec 2026, #75):

- A segment against a box takes the separating axis test, in the box's frame, on six axes: the
  box's faces, and the segment crossed with its edges, which is exact there. It shares the turned
  boxes' sweeps, behind a trait of the pair's axes, and their contact point's pieces.
- A segment has no width, so a point or a segment touches one only where it is on it, as
  computed, with no tolerance, as two points touch where they coincide. Moving, a point hits one
  if its path goes through it within rounding, as through another point, and a segment hits one
  at the moment it sweeps across it, by Cramer's rule. Where that has no single moment, two
  parallel segments, or a segment moving in the plane of both, go through support functions, as a
  ball does against a segment: its formula is a point's against a capsule.
- A segment's pairs are out of line, in `interactions/segments.rs`, as only a segment needs them,
  and a cast at rest takes `collides`' answer, so that the two agree.
- The separating axis test's helpers take `a` and `b`, and put them in `b`'s frame where they
  need them, after `vel`, as they did before segments: put there by the caller first, LLVM
  ordered the rest of the out-of-line span otherwise, and two turned boxes' `toi` took 148 ns
  instead of 140. The basic pairs' loops, and auburn3d's functions, are `main`'s.

Capsules in 2D (agent, 3 Dec 2026, #76):

- A capsule is a box of no width along its segment, rounded by its radius, as a ball is its
  center rounded by its own. So a point or a ball against one, a ball against a segment, and a
  capsule against a box, a segment or a capsule turned the same way, as an upright character
  against a level's walls, are a point against a rounded box: the formula of a ball against a
  box, with the radii summed and `b`'s box widened by `a`'s. A capsule of one point is a ball.
- Against a shape turned another way, or a polygon, `collides` and `penetrates` take the
  separating axis test with each span widened by the radii, and one more axis, between the
  cores' nearest corners, where two rounded ends meet: exact, as the randomized suite checks.
  The casts go through support functions, and at rest take `collides`' answer, so that the two
  agree, as a ball's against a polygon now does too.
- `move_and_slide` grows a box by its skin into a box rounded by it, so a box against a capsule
  or a segment has a capsule's exact casts.
- A capsule's pairs, and a ball against a segment, are inlined into the matches of `collides`
  and `penetrates`, by `RoundedPair`, since #82. Out of line, taking the forms, a capsule's
  `collides` took 11 to 13 ns, against the formula's 1.4 to 1.6, as the call read the forms back
  with loads wider than the stores that wrote them.

Capsules in 3D (agent, 3 Dec 2026, #77):

- As in 2D, a capsule is a box of no width along its segment, rounded by its radius, and the
  same pairs are a point against a rounded box, by the formulas of a ball against a box. A
  segment along none of its frame's axes is a box turned to point along it, by a quaternion of
  its own: glam's `from_rotation_arc` takes a turn within 7e-4 rad of none as none.
- Turned another way, `collides` and `penetrates` are exact: two segments by where they are
  nearest, and a segment against a box by the separating axis test if it is in the box, and by
  their distance if not, GJK's until #163. Where two segments nearly cross, rounding turns the
  short vector between their nearest points, by 1e-3 rad at 5e-4 apart, and `a.penetrates(b)`
  and `b.penetrates(a)` disagreed: the way out is the part of it square on to both segments, or
  to the one whose inside the nearest point is in. The casts sweep its segment, against a box
  since #161 and against a segment or a capsule since #165, and at rest take `collides`' answer.
- Each query takes a capsule's pairs to functions of the colliders, which find the forms again:
  `collides` and `penetrates` still do, and the casts take them inline since #139.
- In those functions, the formulas' path takes nothing by reference. `way_out` did, out of line,
  so the forms stayed in memory, and the formulas read a capsule's rotation back with a load
  wider than the stores that wrote it: ball–capsule `collides` took 15.7 ns, where it takes
  5.8. The pairs without a formula go to functions of their own, the `*_by_cores`.

The pairs by their shapes' types (agent, 4 Dec 2026, #82):

- Each query takes points, balls and boxes against each other, the basic pairs, by a path of
  their own, which it picks by an `if` on `Shape::BASIC`, a hidden constant that only those
  shapes set. Once a function is monomorphized, rustc leaves out the other arm of an `if` on a
  constant before LLVM sees it, so the basic pairs' code has none of the other pairs': an
  unoptimized build of the benchmarks has no function of theirs, where `main`'s had them all.
  On booleans, as a `match` on an enum constant keeps every arm on stable 1.100.
- So the other pairs' tests, where they go, their inline attributes and their names no longer
  move the basic pairs' loops, as they did in #72, #76 and #77: renaming `pair_with_capsule`
  and making 3D's `capsules::toi` `#[inline]`, which moved them then, left all 284 loops as they
  were. Only the basic pairs' own code moves them, a turned box's test included.
- Any other pair, `Shape2d`'s and a game's own shapes included, goes by `primitive`, and the
  other pairs' matches hand the basic pairs to the same functions, the `basic_*`.
- `Shape` is no longer dyn compatible, as no trait with a constant is: a collider's shape is
  sized, so nothing took a `dyn Shape`, and a game with shapes of several kinds of its own makes
  an enum of them, as `Shape2d` is. That goes out in 0.7.0.

Transformations that never turn, by type (agent, 4 Dec 2026, #83):

- `Vec3` and `ScaleTranslate3d` never turn a shape, and say so by a hidden constant,
  `Transformation3d::TURNS`, and a point, a ball, a segment and a capsule are never a box, and
  say so by `Shape::BOX`. Each 3D query takes two boxes turned different ways first, by
  `turned_boxes`, after an `if` on both in an inline `const`, so that rustc leaves the separating
  axis test out of every other pair's code, and out of boxes at positions. A wrong constant
  fails a `debug_assert` in `Form::of`.
- The `if` goes in the query itself. In `turned_boxes`, the call of it stayed, and loops at
  `Vec3` moved; with `TURNS` alone, the test moved the other pairs' loops under `Transform3d`,
  though they never ran it. With both, only two turned boxes' loops changed, and ball–box
  `penetrates`, whose `basic_penetrates` lost the test that LLVM folded away, by a register.
- So 3D's test is inlined, as 2D's is, but it gained less: two turned boxes take 32.7 ns in
  `collides`, from 35.6, 219 in `cast`, from 231, 139 in `toi` and 141 in `toi_and_exit`, from
  141 and 144, and 80 in `penetrates`, as before. Most of it is the test itself. The contact
  point stays a call, as inlined it took as long, and so does `collides` for two turned boxes,
  `#[inline]`: forced, it made ball–box `collides` at `Vec3` store its forms and read them back
  with wider loads.
- `Transformation3d` is no longer dyn compatible, as `Shape` isn't since #82: a collider's
  transformation is sized too. That goes out in 0.7.0.
- 2D does the same since #84, by `Transformation2d::TURNS`, with a polygon never a box too. Its
  queries take the boxes from the forms they have found, by `turned_boxes::of`, rather than
  finding them again, as a polygon's form under a turn collects its vertices. Taking the turned
  arms out of the shared matches moved 15 of the other basic pairs' loops once, by registers and
  layout, and they time as `main`'s, and two turned boxes' `toi` took 16.1 ns instead of 18.6.
  Then `toi_and_exit`'s span and the contact point, calls since #72, were inlined, and moved
  only two turned boxes' loops: their `cast` takes 34.7 ns instead of 38.7, and `toi_and_exit`
  16.2, as before. `Transformation2d` is no longer dyn compatible either, for 0.7.0.

A ray against a segment, in 2D (agent, 4 Dec 2026, #86):

- A point is on a segment where it is on its line, by a cross product of zero, and between its
  ends, as in 3D: `collides`, `penetrates` and the casts at rest take `Segment::holds`, and a
  point on it parts from it by no move at all. The polygons' test, which they took, gave a point
  on a slope a way out of 3e-8.
- A moving point crosses a segment where the formula has it, and picks its answer by a select
  between the query's own and none, as whether it crosses, and whether ahead, split about
  evenly: with a branch on each, a ray's `toi` took 17.1 ns, to the formula's 2.5, and it takes
  3.8. Along the segment's line, it takes the polygons' test, out of line and cold, handed the
  point and the segment's vector: handed the forms, the loop stored them on every pass. While
  that path's `None` was the one that tells the query the pair has no formula, LLVM kept the
  cast through support functions in the loop, though it could never be taken.
- `penetrates` of the other pairs takes the move itself from `shortest_move`, and a point on a
  segment needs no normal there: with one, `penetrates` was too large for LLVM to inline under a
  `Transform2d`. A call in it, even a cold one, kept it out of line at `Vec2` too.
- What is left of the gap is the segment's form, two ends about an origin, where the formula
  has a half vector about a center, and under a turn, turns them both. The test of whether it is
  at rest costs 0.5 ns of `toi`, and testing that with the cross product in one comparison
  saved 0.07.

A box against a segment along an axis (agent, 4 Dec 2026, #87):

- A box that doesn't turn and a segment along an axis, as a crate against a level's floors,
  walls and beams, are two boxes turned the same way, the segment's of no width, by the basic
  pairs' formulas. At positions, a box's `collides` against a segment takes 2.0 ns in 2D and 2.9
  in 3D, from 25.0 and 18.1, and `toi` 5.4 and 6.1, from 59.2 and 56.3.
- Each query takes them first, by `upright_boxes`, after an `if` in an inline `const` on whether
  one shape can be a box and the other a segment, by a new hidden constant, `Shape::SEGMENT`,
  that only a segment and a game's own shapes leave true. That goes out in 0.7.0. In the shared
  matches instead, the test made 2D ball–capsule `cast`, which never runs it, three times the
  size.
- A box and a segment that aren't go to a copy of the query, out of line, that takes the
  colliders, after an `if` on `are_box_and_segment`: inlined, the forms that the polygons' test
  takes by reference were built and stored on every pass of a loop that took the formula, and
  2D's `toi` took 14.2 ns. In 3D, the casts' copies take `vel` as three `f32`s: a `Vec3`, a
  struct of 12 bytes, goes in integer registers, and the formula read its y and z back from the
  stack with one load across two stores. Passed by reference, it moved three of the loops of two
  turned boxes, which never take it.
- `upright_boxes` finds the box's form first, and the segment's only if the box doesn't turn:
  finding both first made turned pairs up to 7 ns slower, 3D's `collides` 41.6 ns from 34.6.
  Turned, they take what they took on `main`, within 1.3 ns in 2D.
- Whether a segment lies along an axis is one comparison: in 2D, the lesser of its extents,
  picked by a select, against zero. LLVM split `e.x == 0.0 | e.y == 0.0` into a branch on each,
  which a level's segments split about evenly.
- The basic pairs' loops are `main`'s, and so is every other segment's and capsule's.

A ball against a segment along an axis, in 2D (agent, 4 Dec 2026, #88):

- Whether a segment lies along x or along y, or a capsule's segment in its frame, is one
  comparison, the lesser of its extents against zero, by `upright_extent`, as #87's
  `upright_box` took it. `Rect::along` branched on `e.y == 0.0` and then on `e.x == 0.0`, and
  missed the first on every other one of a level's segments: a ball's `collides` against a
  segment took 8.7 ns at `Vec2`, to the formula's 1.3, and its `toi` 20.4, to 19.2. It takes
  15.0, and `penetrates` and the other casts take less than the formula too. A capsule's
  `collides` against a segment takes 5.3 ns, from 11.5, and against a box 4.3, from 7.0.
- A segment's box, the one that doesn't turn or the one turned as it points, merges with the
  other before the formula, which then tests whether it turns: LLVM doesn't thread a float
  comparison through the merge. `collides` takes each box by a copy of the formula of its own, by
  `Segment::by_box`, and takes 2.2 ns, from 2.6, though LLVM leaves it a call at `Vec2`, which
  hands back a `bool` in a register. The other queries take one box: with a copy for each, a
  ball's `penetrates` took 9.3 ns, from 7.1, and its casts up to 6 ns longer, and under a
  `Transform2d` up to 10.
- A segment's box is `by_box`'s, which `as_box` takes as it is, so that `collides` and the other
  queries find the same one. The turned one no longer turns the segment's vector by the identity,
  which a capsule's box needs, and under a `Transform2d`, a ball's `penetrates` against a segment
  takes 14.6 ns, from 16.6, and `cast` 28.9, from 31.1.
- What is left of the gap in `collides` is the call, the segment's form, two ends about an origin,
  as for a ray (#86), and the test of whether it lies along an axis: with the box known not to
  turn and no test, it took 1.9 ns. Forced inline, `collides` moved eight of the basic pairs'
  loops and inlined every capsule's, which are calls on `main` too.
- The basic pairs' loops are `main`'s. A capsule's casts through support functions, under a
  `Transform2d`, take within 2% of `main`'s time.

`move_and_slide` in 3D (agent, 4 Dec 2026, #93):

- It is 2D's, by the same skin, step back and touching, and the same `Slide` and `SlideHit`. A
  pair grown by the skin has exact casts where 2D's does: the basic pairs, and a capsule's or a
  segment's that is a `RoundedPair`, as the city's upright capsule against boxes that don't turn
  is. The way out of what it starts in is exact for a capsule's other pairs too, by their cores.
- Where sliding along the last hit goes into one before, or back against the way the move set
  out, it slides along the crease of the two, and stops if that does too. The second is Quake's
  guard: `vel` has slid along what it hit before, so in a corner of three slopes it slid up the
  third, into neither of the others, and the third's crease with either points up too, as the
  corner's edges are more than a right angle apart. Between two slopes more than a right angle
  apart, it keeps what of `vel` goes along their gutter, where it would slide up the second. 2D
  stops where 3D takes a crease, as two obstacles meet at a point, so it is 3D's on a scene drawn
  out along z. Since #113, that is up the second slope too: sliding on up it, a ball under gravity
  at the bottom of a valley of slopes at 20° and 40° went side to side for ever, by up to 1.6 mm a
  step, with a `Slide::vel` of up to 0.1, where it now comes to rest within 2 s, as in 3D, moving
  by a step back, 1/16 of the skin, at `vel` zero. It slides up and back the same until then.
- It slides along every hit, whatever its slant, with no mode that stops: an upright capsule
  walks up a curb half its radius high by its rounded bottom, in one move a step, and slides off
  an edge it stands past, as a ball rolls off. That settles what the city found, which moved its
  fall without sliding, so as to stand on a curb's edge. A game steps up what is taller, or stands
  on an edge, by its own casts or by more than one move, from the hits' normals, as
  `tests/slide.rs` steps up a box. A parameter comes with a game that needs what that can't do.

The basic pairs held in an enum (agent, 4 Dec 2026, #94):

- Each query hands two points, balls or boxes that a `Shape2d` or a game's enum of shapes hands
  out, by `primitive`, to itself first, with colliders of their own types, by `by_types!`, so that
  they take the basic pairs' path, with their formulas alone. Through the other pairs' path, with
  every pair's code, they took up to 14 times their own types' time in 2D and 7 in 3D, and take
  0.9 to 1.4 times, but for `collides`, 2D's `penetrates` of a point and `toi` of a box at
  `Vec2`, which take up to 2.4.
- It goes behind an `if` in an inline `const` on whether each shape can be one of them, by
  `BASIC` or `BOX`, as a shape that can be a box but isn't one by its type can be any, and one of
  them isn't known to be (`by_type::may_be`). So the basic pairs', segments' and capsules' code
  has none of it, and their loops are `main`'s.
- `collides`, and 2D's `penetrates`, hand the other pairs of those shapes to a copy out of line,
  `collides_others`: with them, `collides` of two `Shape2d`s was 1164 instructions at `Vec2`, and
  two boxes took 3.2 ns, where it is 135, and they take 2.3, to their own types' 1.0. LLVM leaves
  it a call. Inlined for those shapes alone, by an `if const` in `Collider::collides`, it took 0.2
  to 0.4 ns less, and moved ten of the basic pairs' loops, one to twice its size.
- A call hands back an `Option<Vec2>` through memory, which the benchmarks' `black_box` reads
  across the stores: a point's `penetrates` against a ball takes 6.1 ns, to its own types' 3.1.
- 2D's casts take the nine pairs inlined. 3D's call each pair's cast out of line, by
  `toi_of_types` and its kin, with `vel` as three `f32`s: inlined, the nine pairs' casts were one
  loop, which copied `vel` to the stack in two stores and read it back with loads across both, at
  `Vec3` from calls that took it by reference, and under `Transform3d` with none. Ball–ball `toi`
  at `Vec3` took 19.5 ns, where it took 14.8 through the forms, and takes 12.4, to its own types'
  11.9.

A collider's bounding box (agent, 5 Dec 2026, #96):

- `Collider::bounding_box` gives the box along the world's axes that holds a collider, as its
  least and greatest corners: a tuple, whose order its name gives, as `toi_and_exit`'s does.
  `aabb` is the field's term, which a reader can't say: rustdoc finds the method by it. It is for
  a game's own grid of cells, as auburn has no broad phase: what a game does with the boxes,
  sweeping them along a move included, is the game's.
- Each built-in shape has a formula under `rotation_and_scale`: a segment's, a polygon's and a
  capsule's core by their vertices. A ball under an uneven scale is an ellipse, which reaches
  along each axis as far as its radius times the length of the linear part's row for it.
  A shape of the game's own, and any but a point under a transformation without one, goes
  through the support function, along each way of each axis, as exact as that is.
- For a shape and a transformation known by their types, it is the formula a game would write: a
  ball's or a box's at a position is a subtraction and an addition, and no shape's but a
  polygon's, which goes through its vertices, has a branch or a call. It places a segment's and a
  capsule's ends by the rotation and scale, as the queries' forms do: by `apply`, `Transform3d`'s
  was a call, twice. Under a transformation that never turns, by `TURNS`, a box takes its half
  size, and the ends only scale: turned by the identity, they multiply by 0, which rustc can't
  leave out.
- It is the box as computed, with no padding for rounding, which the randomized suites check
  against the shapes in `f64`, to 16 ulps of how far the scene reaches. So two shapes that only
  touch can have boxes a rounding apart, where `collides` has them touch: a game's cells are far
  larger than that.

A game's own moves, and the skin (agent, 5 Dec 2026, #100):

- A walker's moves beside `move_and_slide`, down onto the ground and up onto a step, go by
  `move_and_collide`: `move_and_slide` stopped at its first hit, with the same skin, named after
  Godot's, as `move_and_slide` is. A cast leaves a shape touching, within the skin, and the next
  move moves it out the shortest way: at the edge of a ledge, outwards, so a capsule of radius
  0.3, its center 0.2 past the edge, stood on it by a cast down on every step, creeps off in 98
  steps. With a move of auburn's, the skin stays auburn's, free to change. A `Collider::skin`
  would have left each game to work out how far short of a hit to stop along a slanted normal,
  and why.
- It stops back along `vel`, where the gap along the hit's normal is what `move_and_slide`'s hits
  leave, and not back past where it set out. Stepped back along the normal, as `move_and_slide`
  does before it slides on, a move straight down onto an edge moved the shape outwards too, by
  1/16 of the skin times the sine of the edge's slant, on every step. Touching already, it goes
  no nearer, and doesn't move out to that gap either: by `max(0.0)`, rounding would move it out on
  some steps and never in.
- It gives a `Slide`, of one hit at most, whose `vel` is `vel` less what went into the hit, as
  after `move_and_slide`'s first, so that a game reads both moves alike.
- It calls the start and the search for the first hit, `out_of` and `first_hit`, which
  `move_and_slide` keeps written out, as on `main`. Called there too, even the start alone, they
  were inlined, but LLVM made each copy of `move_and_slide` up to 3% larger or smaller, and 3D's
  random scenes, `scenes::never_ends_in_an_obstacle` in `tests/slide.rs`, took 7% longer in a
  release build: 14.0 ms, to 13.0. `move_and_slide` had no benchmark of its own then: `slide2d`
  and `slide3d` time it since #130.
- A segment has no skin, as a point has none: by the box around it, as for any other shape, it
  had none along an axis and some turned. 2D's docs give a capsule's skin by its radius, as 3D's
  do, which is what both took.

Neither glam nor bevy (agent, 5 Dec 2026, #111):

- A crate built with neither has no vectors, and fails by one error, a `compile_error!` that says
  to take its default features or `bevy`. Each of its items is behind a `cfg` on either, put there
  by `with_vectors!` in `lib.rs`: without it, each failed on its own, by 16 errors, the first an
  unresolved `glam` whose help said to add it as a crate. `features.yml` checks the one error.
- glam is `dep:glam`, with no feature of its own, and the default features alone take it, so
  `feature = "default"` stands for it. A `glam` feature would be a second way to say the default
  features.
- The docs' Features say a game on bevy turns the default features off, so as not to build glam
  for nothing, with the line for its `Cargo.toml`.

`Shape3d` (agent, 5 Dec 2026, #115):

- It is 2D's `Shape2d`: `Copy`, exhaustive, with `const fn` constructors that take what the shapes'
  own `new` take, and `volume` and `cube` where 2D has `area` and `square`. 3D has no polygon, so
  it holds every built-in shape. A game with shapes of its own beside them makes its own enum.
- `enums3d` holds its pairs in it, where it held them in an enum of its own, of a point, a ball
  and a box, with whose `primitive` LLVM left every other pair's code out of the loops. With a
  segment and a capsule in the enum, `penetrates` and the casts had the other pairs' code inline,
  and the basic pairs took up to 2.9 times that enum's time: point–ball `penetrates` under
  `Transform3d` 6.4 ns, to 2.2, and `toi` at `Vec3` 7.5, to 6.1. So they hand the other pairs of
  those shapes to copies out of line, `penetrates_others` and `toi_others` and its kin, as
  `collides` does, the casts' with `vel` as three `f32`s.
- The basic pairs in `Shape3d`s take 0.96 to 1.5 times their own types' time, and 0.98 to 1.34
  times the old enum's. `collides`, a call, takes 2.3 to 2.8 ns at `Vec3`, to their own types'
  1.2 to 1.4 and the old enum's 2.1 to 2.5, as through `Shape2d`: LLVM picks the pair by jump
  tables, with a stack frame on every path. The basic pairs' loops, and the segments' and
  capsules', are `main`'s.

`Poly3d` (agent, 5 Dec 2026, #117):

- It is the hull of the points it is made of, in any order, as a mesh's are, where 2D's `Poly2d`
  takes its corners in order: a polyhedron's faces are too many to list by hand. So its vertices
  are private, behind `vertices()`, the points that are its corners, in the order they came in,
  and it is always convex, as the queries take it. Points in a plane make a polygon, on a line a
  segment, and none a point at its origin, as `Default` does.
- The hull is found on the points snapped to a grid of integers, up to 2²⁵ from the middle of
  their box, by exact orientations in `i128`, so that its faces always close into a convex
  surface. By floats, which faces a new point saw wasn't always a disk: points on a sphere far
  from the origin made a horizon that wasn't a loop, and it panicked. A point within 16 ulps of
  the largest coordinate of the hull of the others isn't a vertex, the ray cast's tolerance: at 8,
  a turned grid of points kept points of its edges as vertices, at 1000 cases. Each vertex that
  may be that close is checked against the hull of the corners within three edges of it, one at
  a time, so that two close vertices at a sharp tip don't both go. That hull is in the hull of
  all the rest, so a vertex within 16 ulps of it, by distance, is within that of all of them.
- A point outside is kept with the face it is furthest beyond, and tested against the new faces
  alone when that face goes, as Quickhull does. In a release build, 10,000 points on a sphere,
  every one of them a vertex, take 36 ms, and 100,000 0.55 s: tested against every face, as
  they were at first, and checked against the hull of all the rest, they took 14.5 s and 592 s.
- Its pairs go through the support functions, as a game's own shape does, until it has the
  separating axis test. `Shape3d` has no polyhedron, as `Shape2d` has no polygon: its vertices are
  an `Arc`. 3D has no `regular`, as there are only five regular polyhedra.
- The randomized suite's polyhedra have 4 to 8 vertices in general position, so that each face
  is a triangle, which its ground truth finds by brute force. Each kind of scene draws them from
  a pool of 256, times the scale, as one takes 50 µs to make in a debug build: made for each
  scene, they took `penetrates`, which draws many scenes for each that overlaps, to 10 s a test.
  Their pairs take the suite from 42 s to 166 s on one thread, most of it the ground truth's
  sweeps, which find a capsule's distance from each of a polyhedron's edges.

A polyhedron's separating axis test (agent, 5 Dec 2026, #121):

- `Poly3d` keeps what the test takes beside its vertices, as `Features`: its faces' normals and
  its edges' directions, each plane and each line once, either way round, and its vertices' x, y
  and z apart, padded to 8, so that a span along an axis takes 8 at a time. The hull merges two
  triangles into one face where the corner of one across their edge is within its grid's rounding
  of the other's plane: a box's 12 triangles make 6 faces, and 3 axes.
- Against a point, a box, a segment or another polyhedron, each query takes the test in the
  polyhedron's frame, by the sweeps two turned boxes take, behind `Axes`, whose `b` is any shape
  with a `Frame`. Of the edges' cross products, it takes only those whose arcs cross on the sphere
  of directions (Gregorius, GDC 2013): a box's against a rock's, about 30 of 140. An edge with a
  parallel twin, as each of a box's has, takes the whole circle for its arc, so that no axis is
  left out. A polyhedron under an uneven scale goes through support functions.
- Its work grows with the pairs of an edge direction of each shape, each axis across every
  vertex, so it takes a pair only up to 256 of them, `MAX_EDGE_PAIRS`: two polyhedra of up to
  about 7 vertices each, and a box against one of up to about 30. Random hulls under a
  `Transform3d`, against the support functions: two of 6 vertices took 0.4 to 0.8 times their
  time, two of 10 2.5 times in `collides`, and two rocks 1.2 to 6.6 µs, to 0.17 to 2.4.
- One limit for every query, so that a cast at rest takes the same test as `collides`, and the
  two agree. So `collides` loses where the casts gain most: at `Vec3`, a box's against a rock
  takes 248 ns, to GJK's 152, and two ramps' 174, to 148, where their casts take 0.30 to 0.38
  times as long.
- The contact point is where the two features that face each other along the normal, within the
  tolerance, overlap, in the plane across it: the mean of each one's corners in the other and of
  the crossings of their sides. Their corners go in order by a measure of the angle that costs a
  division: by `atan2`, a box's `cast` against a ramp took 36 ns longer.
- It is out of line, after an `if` on a new hidden constant, `Shape::POLYHEDRON`, which only
  `Poly3d` and a game's own shapes leave true, so rustc leaves it out of every other pair's code.
  The basic pairs', the segments' and the capsules' loops are `main`'s, but two turned boxes'
  `toi` under `Transform3d`, which LLVM laid out otherwise, and which times as `main`'s: 140.2 ns,
  to 140.6. A ball's and a capsule's pairs with a polyhedron take a call more, which returns at
  once, and time as on `main`, within 5%.
- So a point's queries against a ramp or a rock take 32 to 91 ns, from 51 to 682, and a box's and
  a ramp's casts against a ramp 0.12 to 0.30 times their time, and a box's against a rock 0.32 to
  0.38. Against parry's, the casts of a point, a box and a ramp take 0.23 to 1.64 times its time,
  a box's `cast` against a rock the most.
- The randomized suite's polyhedra are a quarter faceted, prisms of 3 to 6 sides and wedges,
  some with a point inside and one in a face. Its truth takes a point within 1e-9 of the scene's
  reach of a triangle's plane as in it, so that a face of four corners is four triangles, whose
  planes differ by a rounding, and finds a point's nearest over all of them: only among those
  whose plane the point is beyond, a point on such a face was 0.08 from where it was nearest.

A polyhedron against a ball and a capsule (agent, 6 Dec 2026, #123):

- A ball is its center rounded by its radius, and a capsule its segment rounded by its own, so
  `collides` and `penetrates` take #121's test of that core, a point or a segment, against the
  polyhedron. Where the core is in it, every axis's slab holds the core, and the way out is the
  least overlap's, plus the radius: exact, as for a point. Where it isn't, the shortest way out is
  along the distance between the core and the polyhedron, which GJK finds exactly between two
  polytopes, and they overlap if it is within the radius. An axis whose gap is more than the
  radius parts them at once. Through EPA, as before, `penetrates` was off by up to 2.4e-3 of the
  shapes' size on the randomized suite, and it agrees with its truth to 1.2e-6. A capsule far from
  the origin is off by 3.5e-4, by the rounding of its form's center in the world, as every query
  of it is.
- The polyhedron's faces go first, by their unit normals with no division by a length, which is a
  ball's whole test. A segment's other axes, its crossings with the edges, go only if every face's
  slab holds it: where one doesn't, the segment is outside, and GJK finds the distance. With those
  axes first, capsule–rock `collides` took 332 ns at `Vec3`.
- `collides` and `penetrates` take the same steps, so that the two agree, and the casts at rest
  take them, as a polyhedron's other pairs do. The moving casts go through support functions
  still, and take 0.31 to 1.05 times parry's time.
- A support function that takes the vertices 8 at a time, by `Features`' lanes, was slower, as a
  ramp and a rock have few, and GJK before the edges' axes, or stopping once its distance is past
  the radius, no faster.
- They go by an enum of their own, `Rounded`, which each query takes first, by `rounded`, an
  inlined match on the forms that rustc leaves out of the other pairs' code, as their forms are
  known by their shapes' types. With a ball and a capsule in `Pair`, LLVM built a box's forms in
  pieces before its `penetrates` called the test, which read them back whole: box–rock
  `penetrates` took 335 ns, to 320, and a point's `cast` 74.5, to 70.7.
- The test splits `each_axis` into the polyhedron's faces and the rest, as the ball's takes the
  faces alone, and both halves are inlined into it and take `along` by reference. As an `impl
  FnMut`, `each_axis` handed them a `&mut` of its own, which LLVM called out of line for each of
  `b`'s faces in the benchmark's binary, and box–rock `penetrates` took 340 ns, to 322:
  diff-loops' build had the call inlined, and found only a register moved.
- The polyhedron's `local`, `upright` and `turned_in`, and the cores' `InFrame::new`, are
  `#[inline]`: the queries are monomorphized in the game's crate, which can't inline a function
  that isn't generic otherwise, and a point's `collides` stored the polyhedron for the call and
  read it back. Inlined, it is a loop over the faces: 15.8 ns against a ramp, from 31.5 on `main`.
- So a ball's `penetrates` against a ramp or a rock takes 0.09 to 0.16 times its time on `main`,
  and a capsule's 0.13 to 0.19, 0.08 to 0.48 times parry's, and their `collides` 0.32 to 0.88
  times, 0.47 to 0.83 times parry's, but a capsule's against a rock at `Vec3`, 215 ns, to 170. A
  point's `collides` takes 0.50 to 0.69 times its time, its `penetrates` 0.56 to 0.60 at `Vec3`,
  and its `toi` and `toi_and_exit` 0.78 to 0.95. Every other query of a polyhedron's pairs, a
  ball's and a capsule's casts included, takes 0.95 to 1.04 times `main`'s time, and the other
  benchmarks' loops are `main`'s.

The randomized suite's truth, cheaper (agent, 6 Dec 2026, #126):

- 3D's suite took 339 s of CPU in a debug build, as CI builds it, and 82 s on four threads: a
  polyhedron's pairs took 87% of its slowest test, most of it a ball's and a capsule's sweeps. It
  takes 80 s, and 17.6 on four threads, and at 20 times the cases, in the `randomized` profile,
  8.6 s, where it took 32. It draws the same cases. On CI it takes 44 s on Linux, from 194, 41 on
  macOS, from 204, and 37 on Windows, from 170, about as long as 2D's, and the test jobs 3 to 4
  minutes, from 5.5 to 6.5.
- The truth's polyhedron is its faces, each the points in a plane with all the others behind it,
  as a convex polygon, and their sides, where it was every triangle of a face's corners, 20 for
  one of six, and their edges, diagonals and all. A point's nearest is on a face whose plane it is
  beyond, and a segment's, apart, is an end's or on a side of a face whose plane an end is beyond:
  only those count, within the hull's tolerance, which the truth's own tests check against every
  face and edge.
- It finds each polyhedron's faces once, in its own frame, and places them for each scene: found
  in each, they took most of `penetrates`' time, which draws up to 50 scenes for each it keeps,
  17 µs a scene in a debug build, and 79 for a prism of six sides.
- A sweep takes 147 depths at most, where it took 328: a golden-section search for the deepest
  point and bisections for where the depth crosses zero, each to within 1e-12 of how far it looks
  either way, where the casts' slack is about 1e-4 of that.
- Two boxes, a box and a segment, and a capsule and a box take the separating axes found once for
  the pair, as a polyhedron's pairs did: worked out for each depth, two boxes' casts took 8 times
  as long.

`move_and_slide` by the pairs' types (agent, 6 Dec 2026, #131):

- Each obstacle's cast in a move, and the start's test of whether the shape is in it, is inlined
  into the move's loop, which finds the moving shape's form before it, so that LLVM knows which
  pair it is: the basic pairs by their own formulas, by an `if` on `Shape::BASIC`, as the queries
  take them, a capsule's pairs and a ball's against a segment by the `RoundedPair` of the grown
  shapes, and an enum's points, balls and boxes by the basic pairs' formulas. Only the casts
  through support functions are out of line. On a floor of tiles, a box takes 6.6 ns a tile in 2D
  and 13 in 3D, a ball 9.3 and 21, and an upright capsule 10.7 and 35, from 80 to 106 (`slide2d`,
  `slide3d`): 0.17 µs to 0.73 on 16 tiles, from 1.32 to 1.79.
- Out of line, 2D's `grown_hit` took every pair's arms of the matches on the forms, as it took the
  moving shape's form by reference, and 3D's called the matches on the grown forms, which took
  them by reference. Inlined, a 2D capsule still took 68 ns a tile, as growing its forms copied
  each tile's box into a form, and into the pair of grown forms, and read it back: the
  `RoundedPair` is built from the forms as they are, with the skin on its radius, summed as the
  grown forms' would be.
- A hit finds its point only once it is the move's first, by `hit_point`, from the move after
  which the shape would touch but for the skin: each tile a capsule stood on gave one, by
  `rounded_contact_point`, a call that takes the forms by reference, and a 2D capsule took 24 ns a
  tile. A cast through support functions finds its point as it goes, and keeps it.
- What is left in 3D is the formula: a ball's path down onto the floor meets each tile ahead of it
  beside an edge, as a cast looks ahead as far as it takes, and `rounded_edges_touch` takes 38% of
  its time, `ball_cuboid_touch` 34% more.
- 3D's random scenes, `scenes::never_ends_in_an_obstacle` in `tests/slide.rs`, a game's own enum
  of shapes under `Transform3d`, take 10.8 ms in a release build, to 12.7, and 2D's 4.3, to 5.8,
  process start included. The queries' loops are `main`'s.

A ball's and a capsule's casts against a polyhedron (agent, 6 Dec 2026, #134):

- A ball is its center rounded by its radius, and a capsule its segment rounded by its own, so each
  cast sweeps that core across the slabs of the polyhedron's faces, each widened by the radius
  (`Features::face_lanes`), and where it doesn't touch a face as it enters the last of them, on to
  the edges and corners, rounded by the radius (`Features::segments` and the vertices): each a
  quadratic, a point's path into a cylinder or a ball, and for a capsule, its ends into them, the
  corners into its side, and its side onto the edges' where their lines are nearest. Those last
  are the faces across the segment and an edge that `collides` takes the cross products for, so
  the sweep takes the polyhedron's faces alone. It is exact but for grazes, and agrees with the
  randomized suite's truth at 100 times the cases.
- Each face, edge and corner is worked out 8 at a time, with no branch, and the first picked by a
  select, as a polyhedron's span is: with a branch for each, the edges and corners took about
  0.5 µs a use for a ball against a ramp.
- Where the core, moved back by the radius across the face it is crossing, meets the polyhedron,
  only that face's slab is widened by a rounding, and a core past another face's goes on to the
  edges and corners. Widened too, the slab of a face nearly in the plane of the one crossed let a
  ball's center 2.4e-3 past the edge between them, and the normal came out 4e-3 rad off.
- Overlapping now, `toi` answers without GJK: the core is in the polyhedron, or within the radius
  across the face that has it furthest out, or of an edge or a corner. `cast` takes the way out
  from `rounded_way_out`, with GJK's distance outside, as `penetrates` does: a capsule nearly
  square on to a face, and overhanging its edge, is nearest the edge, and the face's normal as the
  way out was off by 2e-5 at 100 times the cases. At rest, each cast takes `collides`' answer, as
  before.
- `move_and_slide` takes them for a point, a ball or a capsule against a polyhedron, with the
  skin on the radius, by `polyhedra::grown`, after an `if` on `Shape::POLYHEDRON` in
  `grown_support_hit`, out of line, as the casts through support functions were.
- At `Vec3`, a ball's `toi` against a ramp takes 123 ns, from 791, and an upright capsule's 214,
  from 1154, and against a rock 202 and 421, from 768 and 1274. Their casts take 0.11 to 0.52
  times their time on `main`, and 0.06 to 0.28 times parry's. On a slope of prisms (`slide3d`),
  `move_and_slide` takes 0.09 to 0.23 times its time: an upright capsule 0.88 µs on 2 prisms, from
  6.6, and 9.3 on 32, from 40.7. The other benchmarks time as on `main`, within 4%, and their
  loops are `main`'s, but the polyhedron's other pairs' casts, which call functions that changed,
  and two turned boxes' `toi_and_exit` under `Transform3d`, whose moves LLVM picked otherwise,
  with the same jumps and calls: 137 ns, to 140.
- A polyhedron's contact point, `touching`, takes two sides as parallel where the gap between them
  changes by no more than a rounding along the longer: a capsule's segment beside an edge crossed
  it, by rounding, anywhere along them, and a cast at rest put the point 0.08 outside the
  polyhedron, on `main` too.

A move's paths beside a box's edge (agent, 7 Dec 2026, #136):

- A path that a formula takes as a ball's against a box rounded by its radius, as a ball's, a
  capsule's, a box's or a point's grown by the skin against a box, and that enters the box widened
  by the radius beside an edge or a corner, finds when it touches the rounded edge by
  `rounded_edges_touch`, out of line until #139. A cast looks ahead as far as it takes, so a
  ball's path down onto a floor of 16 tiles came beside the edges of 5.4 of them a move, ahead of
  it, though it hits the tile under it first, and a ball took 21 ns a tile to a box's 13, and an
  upright capsule 35.
- So `move_and_slide` and `move_and_collide` take each obstacle's cast by `touch_by_faces`, which
  gives when such a path comes beside the edge, as it is outside the rounded box there and touches
  it only after, and find those hits after the rest, in `beside_edges_hit`, out of line, only for
  the obstacles beside whose edges the path comes sooner than the first of the rest. Of two hits
  at once, it keeps the one before among the obstacles, as one pass did. A path that comes beside
  an edge exactly as soon as the first hit isn't looked at, as it hits after, but by a rounding:
  the tiles next to the one under a ball come beside their edges as soon as it hits that one.
- On the floor, no move takes that pass: a ball takes 10.5 ns a tile, an upright capsule 13.7 and
  a box 12.6, and on 16 tiles 0.54, 0.45 and 0.98 times their time, but a box on one tile takes
  86 ns, to 81, as LLVM laid out its loop otherwise. Kept in a plain struct with an infinite time
  for none, or as a variant of the hit's contact, the obstacles beside edges took the capsule's
  loop back to 520 ns on 16 tiles, to 320, and `#[cold]` changed nothing. 2% of the random
  scenes' moves take the pass, and 13.5% of the city wanderer's steps: its moves alone take
  2.35 ms, to 3.13, and the random scenes 11.6 ms, as on `main`.
- Timed whole, `tests/slide.rs`'s city wanderer took 17.0 ms, to 12.9, as LLVM inlined the test's
  own search for the solids nearby, which takes most of its time, into it: kept out of line, it
  takes 13.0 ms, to 12.9. Time a move by replaying its inputs, not by a test that does more.

A capsule's casts, inlined (agent, 7 Dec 2026, #139):

- Each cast takes a 3D capsule's pairs, and a ball's against a segment, to `capsules`' casts,
  inlined into it with the forms it has found, and a `RoundedPair` by the formula of a ball
  against a box, as 2D has since #82. Any other pair goes out of line, by its cores, with `vel` as
  three `f32`s. As functions of the colliders, out of line, which found the forms again, an
  upright capsule's casts against a box took 1.15 to 1.36 times the formula's time at `Vec3`, and
  take 1.09 to 1.24, and against a segment 1.10 to 1.43, and take 1.07 to 1.37.
- `rounded_edges_touch` and `rounded_edges_exit`, a path's touch with a box's rounded edges, are
  inlined, as the formula has them. A path against an upright capsule comes beside its edges on
  every hit: with the capsule's casts inlined and those calls, two upright capsules' `toi` took
  46.5 ns, where it took 36.5 out of line, and takes 33.7. Ball–box's casts' loops are up to four
  times the size, and take 0.94 to 0.99 times their time, and through a `Shape3d` 0.97 to 1.03.
- A capsule's form tests whether it is one point by the bitmask that `Cuboid::along` takes:
  `e == Vec3::ZERO` was a branch on each component. Finding the form takes about 0.5 ns of what is
  left of the gap. The test of whether the path starts in the rounded box, which the formula
  doesn't have, saves time: without it, a capsule's `toi` against a box took 30.7 ns, to 25.0, as
  its path starts there in 38% of the pairs, where the formula goes on to the edges.
- The basic pairs' loops are `main`'s, but ball–box's casts, and two turned boxes' `cast` and
  `toi_and_exit` under `Transform3d`, by registers, which time as `main`'s. Two turned boxes'
  `toi` there, whose loop and callees are `main`'s, took 137 ns, to 133, in two runs, as LLVM laid
  out the binary otherwise. A capsule's pairs turned another way, and a polyhedron's, take
  `main`'s time within 2%, and `move_and_slide` within 1%, but an upright capsule's on 16 tiles,
  0.96 times it.
- The queries' formulas are as they were: `ball_cuboid_touch_by_faces` is a copy of
  `ball_cuboid_touch`'s first steps, and the benchmarks' loops are `main`'s.

A point or a ball against a 3D capsule (agent, 7 Dec 2026, #141):

- A `RoundedPair` whose box has no width but along one of its axes, a point's or a ball's against
  a capsule or a segment, and two upright capsules', is a point against a capsule, and the casts
  take a capsule's own formula, `capsule_touch` and `capsule_exit` along that axis, by
  `ball_capsule_touch` and `ball_capsule_entry_and_exit`. By the formula of a ball against a box,
  such a path came beside the box's edges on every hit, and `rounded_edges_touch` took the capsule
  around each, three of them past an end. At `Vec3`, a ball's casts against an upright capsule
  take 0.61 to 0.77 times their time, and 1.01 to 1.13 times the formula's, from 1.31 to 1.85,
  and under `Transform3d` 0.67 to 0.85 times it. Two upright capsules' take 0.79 to 0.89 times it,
  1.11 to 1.34 times the formula's, from 1.24 to 1.70.
- Which axis it is is known only as the box is, so each vector's part across it is picked by a
  select, `Vec3::select` on `half.cmpne(Vec3::ZERO)`, and the end it is past is the box's corner
  on its side, as across, the box's half size is 0: an index, as `capsule_touch` takes, goes
  through memory unless it is a constant. A box of one point, a segment's of one point, has no
  axis, and the capsule is a ball about it. The basic pairs' `capsule_touch` is as it was.
- Each arm of `RoundedPair`'s match sets whether it is a capsule, by `capsule`, and only two
  capsules turned the same way test the box: a capsule against a segment never takes the
  capsule's formula, though the segment may lie along it, as a level's segments lie along x, y
  and z, and a branch on which would split them by chance. So a capsule's casts against a box or
  a segment take 0.93 to 1.02 times their time, and `move_and_slide` 0.99 to 1.01.
- The casts take the slab test of the box widened by the radius first, as `ball_cuboid_touch`
  does, only to leave out the paths that miss it: a path that misses the capsule can still meet
  the infinite cylinder around its segment, past an end, and go on to the ball there, with a
  square root each. Without it, a ball's `toi` against a segment along an axis, which most paths
  miss, took 24.2 ns at `Vec3`, where it took 20.0, and with it, it takes 15.8, to the formula's
  18.0. Its casts take 0.74 to 0.84 times their time, and 0.88 to 0.92 times the formula's. A
  ball's against a capsule take as long either way.
- The ball at an end goes by `point_ball_entry_and_exit`, which works out no normal: by
  `point_ball_touch`, two capsules' `toi` kept a call of `against` for a point at the ball's
  center, which it never used.
- The basic pairs' loops are `main`'s, and so are the polyhedra's, and `enums3d`'s, which call the
  other pairs' copies that changed.

A polyhedron's contact point, where the facing features miss (agent, 8 Dec 2026, #146):

- Rounding can make the slab that a cast enters last one whose axis is only nearly that of where
  the shapes touch. Where an edge beside one's face, edge or corner lies nearly in the plane across
  that axis, but out of it by more than a rounding, the features that face each other along it miss
  each other by a rounding over the edge's slope: a box's edge and a polyhedron's crossed 1.4e-4
  past the box's corner, and a prism's corner was 3.4e-2 past the other's face, at the end of its
  long edge, on shapes about 5 across, at 100 times the cases. The middle of the two put the point
  0.81 outside the box, and the corner, taken as the point unchecked, 3.4e-2 outside the face.
- So the contact point is where the features overlap, by `touching`, or a corner only where the
  other holds it, and otherwise `b`'s point nearest to `a`, moved apart by the tolerance along the
  normal, by GJK, out of line and cold: on `b`, and within 3.1e-6 of `a` in the three cases. A
  point touches where it is, so its cast takes no test of whether the other's face holds it.
- GJK never runs on `polyhedra3d`'s pairs, and their casts take 0.95 to 1.03 times `main`'s time,
  each the best of three runs in turn with `main`'s: a point's 0.95 to 0.98, as it no longer finds
  the other's facing points, and a box's and a capsule's 1.01 to 1.03, for the test of whether the
  other's face holds a corner. Two rocks', through support functions, took 1.27 times in a run
  while the load was 45, and 0.97 to 0.99 interleaved.

A polygon's contact point, where the facing sides miss (agent, 8 Dec 2026, #148):

- As 3D's polyhedra (#146): where the side or corner of each shape that faces the other along the
  normal miss each other by more than the facing tolerance, `facing_point` takes the middle of
  their nearest points, by GJK with `a` moved apart by that tolerance, out of line and cold. Two
  `Poly2d`s some 60,000 across, at 1000 times the cases, had `b`'s corner 163 past the end of
  `a`'s side, as `b`'s side beside it runs at 2.2e-5 rad to `a`'s, 0.54 over its length, more than
  the tolerance of 0.34. The middle of the two put the point 82 outside `a`, and it is within
  7.3e-4 of each, under a rounding of their coordinates.
- The middle, not `b`'s point, as 3D takes, where `b` is always a polyhedron: in 2D, `b` can be a
  capsule's core, which the shapes touch a radius out from. At rest, a rounded pair's way out is
  off by up to the square root of a rounding, as the depth changes with the square of the angle,
  and the cores miss each other by that times the radius: a segment's end and a capsule's by
  2.5e-3, at 6e-4 rad, where `b`'s point was that far outside the segment. The middle is what
  `main` gave there, 1.3e-3 from each.
- Two turned boxes' contact point, inlined into their casts' loops, takes the middle of the facing
  sides as before: at 1000 times the cases, no cast of two boxes in the randomized suite puts it
  off them.
- GJK never runs on the benchmarks' pairs, and every loop is `main`'s: 20 of `segments2d`'s
  and `enums2d`'s reach `facing_point`, out of line, through what they call. Their casts take
  0.987 to 1.010 times `main`'s time, each the best of three runs in turn with `main`'s, and
  `move_and_slide` 0.993 to 1.004, but a box's on 16 tiles, 1.021 in five runs, whose code is
  `main`'s, 464 bytes further on: 16 bytes into a cache line, where `main`'s starts on one.

A 2D capsule's casts, inlined (agent, 10 Dec 2026, #152):

- Each cast takes a pair with a capsule after the basic pairs, by `with_capsule`, as 3D's casts
  do since #139: a `RoundedPair` by the formula of a ball against a box, with its contact point
  by the formula of two boxes turned the same way, inlined, and any other pair with a capsule out
  of line, by copies of the casts that take the colliders and find the forms again, the
  `*_by_cores`. In the matches on the forms, the loops held the cast through support functions,
  and the contact point was a call that took the forms by reference. At `Vec2`, a capsule's
  `cast` against a box, a segment or a capsule takes 0.52 to 0.68 times its time, 1.33 to 1.74
  times the formula's, from 2.31 to 2.67, and its `toi` and `toi_and_exit` 0.74 to 0.97. Turned
  another way, through support functions, the pairs take 1.01 to 1.05 times as long, for the
  forms found again.
- `toi` takes whether the ball is in the rounded box by a select, `ball_rect_entry`, as about two
  pairs in five overlap, where `ball_rect_touch` branches on it for the normal: 0.81 to 0.86
  times as long. `toi_and_exit` took as long by the same select, and so did its basic pair, a ball
  against a box, which shares `ball_rect_entry_and_exit`.
- Only where the shapes' types can be a capsule, by an `if` in an inline `const`,
  `can_have_capsule`, which a `Shape2d` and a game's own shapes, which can be any, leave false:
  they take the matches, as before. With the capsule's path in the casts of two `Shape2d`s, whose
  loops hold every pair's code, the basic pairs among them took 0.72 to 1.11 times their time. By
  `with_capsule` alone, which LLVM folds away for the other pairs, a point's and a ball's casts
  against a segment moved.
- `hit`'s path through support functions stays written out in it: as a function of its own,
  `#[inline(always)]`, which `hit_by_cores` shared, it moved three of the basic pairs' loops,
  point–box `cast` and ball–box's under `Transform2d`.
- `collides` and `penetrates` are as they were. Taken first by `with_capsule`, they took 0.97 to
  1.04 times as long, as LLVM leaves them a call either way, and forced inline for a capsule's
  pairs, by an `if const` in `Collider::collides`, as long, and `penetrates` up to 1.13 times: their
  time is the capsule's form, not the call. `llvm-mca` puts the loop of a capsule's inlined
  `collides` against a box at 11.4 cycles a pass, to the formula's 5.7, where they take 22 and 7.
  Forced inline all the way, through `generic::collides`, it inlined box–box `collides` under
  `Transform2d` and moved ten of the basic pairs' loops, as in #94. Testing whether the capsule is
  one point and whether its segment lies along an axis by one bitmask, as 3D does, made
  `collides` 0.95 to 0.97 times as long, and two capsules' `toi` 1.10.
- The basic pairs' loops, the segments' and `enums2d`'s are `main`'s: only 24 of `segments2d`'s
  moved, the casts of a capsule's pairs. `move_and_slide` takes the grown pair's `touch`, for its
  normal, and times as on `main`.

The ray cast's new point (agent, 11 Dec 2026, #154):

- A step of the GJK ray cast that leaves the ray's point where it was and finds a new support
  point looks for the simplex's part nearest the point only among the faces that have the new
  point as a corner, and the inside of a triangle: never the face across from it, which the
  simplex was. That is GJK's own rule, which holds without rounding anyway, in 2D and 3D.
- Two boxes with only a support function, turned different ways, parted 0.06 late: the ray runs
  6.5e-5 from a face of their Minkowski difference, at 1.1e-3 rad to it, and the simplex went back
  to a triangle that reaches across the set beside the face, as near by rounding, whose normal is
  5e-4 rad off. Its steps along that went nowhere, and the stall's tolerance, 1e-3 of the set's
  size, took what it had reached. The cast steps along the face's own normal now, and they part
  within 8e-6 of where they do along the path.
- Among 20 million pairs of such boxes, one turned by a quarter turn and moving along an axis, the
  cast stalled on `main` on one more, which parted 0.092 late, and stalls on none now. On 80
  million in all, in 2D and 3D, turned any way and moving any way too, no answer is off by more
  than 1e-3 of the shapes' size, as on `main`, and two fewer differ from the separating axis
  test's by a graze within the cast's rounding.
- Every benchmark's pairs get `main`'s answers, and two rocks' casts take as many steps, but each
  step looks at fewer faces: three of a tetrahedron's four, and two of a triangle's three edges.
  So the 3D casts through support functions take 0.80 to 0.93 times `main`'s time, two rocks'
  `toi` 1.48 µs at `Vec3`, from 1.86, and a capsule's against a box turned another way 1.21, from
  1.48, and 2D's 0.95 to 0.99. Every benchmark's loop is `main`'s, and the basic pairs' callees.

A capsule's contact point at rest against a turned box (agent, 11 Dec 2026, #157):

- At rest, a capsule's cast against a box turned another way takes `collides`' way out: by the
  separating axis test where the capsule's segment is in the box, and otherwise out from the box's
  point nearest the segment, by GJK's distance. That point is where they touch once the capsule is
  out, and the cast takes it as it is. By the faces, edges or corners that face each other along
  the normal, as the casts that move find them, GJK's normal, 4e-5 rad off square on to the box's
  edge that a segment 6 long crosses, took the edge for its corner, and the point was 1.27 outside
  the capsule, in one case of 3D's suite at 1000 times the cases.
- The cast at rest finds that point again, by GJK, after `way_out`, which stays `main`'s: with
  the point in its answer, two turned capsules' `collides` and `penetrates`, which take it too,
  took 1.08 times as long, as LLVM laid out `segments_way_out` otherwise around the larger answer.
  Each caller of GJK there takes the supports by closures of its own, so that
  `segment_cuboid_way_out` keeps its instance of `nearest_to_origin` inlined: shared, it was a
  call. No loop moved, and a capsule's queries against a box, a segment, a capsule and a
  polyhedron, and `move_and_slide`, take 0.98 to 1.01 times `main`'s time. Since #163, their
  distance's formula gives the point with the way out.

A capsule's cast against a polyhedron, beside an edge and at a sliver (agent, 11 Dec 2026, #159):

- Where a capsule's side reaches an edge of a polyhedron that it lies nearly along, its nearest
  point to the edge moves far along both for a little change in the gap, so the touch of its end,
  or of the edge's corner, comes no more than a rounding later, with a normal turned by up to the
  square root of that over the radius. Rounding put that touch first in six cases of 3D's suite at
  1000 times the cases, with a normal 7e-4 to 1e-3 rad off, and the plane across it cut up to
  4.8e-3 into shapes 3 to 10 across. So where the sides touch within a rounding of the first, the
  cast takes whichever of the two normals has the shapes the further apart along it, by the
  polyhedron's span: theirs has them touching, and any other cuts into them. Only a near tie
  takes the spans.
- Where the core, moved back across the slab it enters last, is within a rounding of that face's
  plane, `meets` moves it onto the plane, and finds where it is over the face by the other slabs as
  they are. Widened by the rounding instead, as since #134, the slab of a sliver's face reached
  past the sharp edge between it and the face nearly opposite, by the rounding over the angle
  between their planes, and in five cases the point was up to 3.9e-3 outside the polyhedron,
  where the capsule touches that edge a little later, which the edges and corners find. A ball's
  center, moved back, takes the same test.
- In the 11 cases, the plane across the normal cuts no more than about 1e-6 of the shapes' size
  into them, and the point is within that of both, where the suite allows 1e-3.
- `meets` is inlined into the sweep's four calls of it. Called, it read the core back from the
  stack with loads wider than the stores that wrote it, and with the face's normal to take too, a
  ball's `toi_and_exit` against a ramp took 1.08 times `main`'s time. Inlined, a ball's and a
  capsule's casts against a ramp or a rock take 0.99 to 1.02 times `main`'s time, and
  `move_and_slide` on a slope of prisms a ball's 0.96 to 0.99 and a capsule's 1.02 to 1.04, each
  the best of two runs in turn with `main`'s.

A 3D capsule's casts against a box turned another way (agent, 12 Dec 2026, #161):

- A capsule is its segment rounded by its radius, so each cast sweeps the segment, in the box's
  frame, to where it first comes within the radius of the box, and what is nearest then is one of
  three: an end and any of the box's points, the ball at that end against the box, by the basic
  pairs' formula; a point between the ends and a corner, the corner into the cylinder around the
  segment, a quadratic, for the eight corners; or a point between the ends and one between an
  edge's, where the gap between their lines closes to the radius, a division, for the twelve
  edges. The segment's side reaches a face no sooner than those: lying along it, an end is as
  near, or it overhangs an edge. The first of the three is when they touch, picked by a select,
  with no tolerance, as each is worked out only where it holds
  (`interactions/turned_capsules.rs`).
- Most of a game's hits are an end's on a face, as a character lands on a ramp or walks into a
  wall: where the other end is no nearer that face's plane, the whole capsule is beyond the
  plane then, and the corners and edges aren't looked at. The slabs across the box's faces, each
  widened by the segment's reach and the radius, go first: of `segments3d`'s 1024 pairs, 316
  paths miss them, and 143 of the 606 that go on to the search end at a face.
- The search starts where the path enters those slabs, so that a cast from 1000 away is as
  precise as one from nearby: its quadratics take the square of how far the segment is.
- The corners and edges go four at a time, as glam's `Vec4`s, by its selects. As arrays of four
  lanes, as a polyhedron's are of eight (#134), LLVM left each lane a branch, with a square root
  and a division of its own, and `toi` took 1.28 times as long.
- Each cast is inlined into `capsules`' function for the pair as far as the slabs, and the rest
  is one call: as calls of their own, the pair and the sweep went from each to the next through
  memory, read back by loads wider than the stores that wrote them, and `toi` took 1.09 times as
  long.
- Where rounding puts an end's or a corner's touch before the sides', within a tolerance, it
  takes whichever normal has the shapes the further apart, as against a polyhedron (#159).
  Where the normal is a face's, the point is the middle of where the segment, moved back by the
  radius, lies in the face's plane and over the face, within a rounding of the capsule's size:
  by one of the box's, an upright capsule's point on a slope 100 wide was 2.9e-4 up it.
- Overlapping at the start, `cast` takes `penetrates`' way out and the box's point nearest the
  segment (#157), as at rest: 43% of `segments3d`'s pairs, most of them by GJK twice, so `cast`
  took 468 ns to `toi`'s 128, and takes 195 since #163, by their distance's formula.
- The way out of a box, which `collides`, `penetrates`, the casts at rest and a move's start
  take, answers at once where a face of the box has the segment more than the radius beyond it,
  as a polyhedron's axis does (#123), before GJK, which took as long to find them apart as to
  find how near they are: the box a character stands on, by its skin, and most of those around
  it. `collides` takes 259 ns, from 424, and `penetrates` 257, from 425, to parry's 383 and 3078.
- `move_and_slide` and `move_and_collide` take the sweep with the skin on the radius, out of line,
  in `grown_support_hit`, after an `if` on `turned_capsules::can_be_pair`, and so does each cast,
  in `toi_by_cores` and its kin, so that rustc leaves it out of the code of every pair that
  can't be a capsule and a box. On a ramp of 1, 4 and 16 turned boxes, new in `slide3d`, a
  capsule's move takes 0.25, 0.84 and 2.41 µs, from 4.10, 10.7 and 25.1: 0.66, 1.79 and 5.28 by
  the sweep alone, and the rest by the faces' answer at the start. A ball's takes 0.12, 0.29 and
  0.77. Leaving the boxes whose slabs the path enters only later for a pass of their own, as a
  path beside a box's edge has (#136), gained nothing: 5.36 µs on 16, to 5.28.
- Under `Transform3d`, a capsule's `toi` against a box takes 128 ns, from 1470, `cast` 468, from
  2442, and `toi_and_exit` 216, from 1475: 0.09 to 0.19 times their time, and 0.04 to 0.13 times
  parry's, each the best of two runs in turn with `main`'s. An upright capsule's `toi` against a
  box that doesn't turn takes 27. 3D's randomized suite passes at 1000 times the cases, as it did
  through the support functions.
- No benchmark loop moved: the basic pairs' are `main`'s, and so are the functions they call,
  and 34 of `segments3d`'s, 50 of `enums3d`'s and 10 of `polyhedra3d`'s call functions that
  changed, the sweep and the way out of a box, which only a capsule against a box takes. A
  capsule's `toi` and `toi_and_exit` against a segment, a capsule and a polyhedron differ by
  which slots of the stack hold `vel` in `toi_by_cores` and `toi_and_exit_by_cores`, and every
  other query of a capsule's pairs, and `move_and_slide` on tiles and prisms, takes 0.95 to 1.02
  times `main`'s time.

A ball's and a capsule's casts against a polyhedron, from far away (agent, 12 Dec 2026, #162):

- #134's sweep takes a hit on a face where the core, moved back by the radius across the slab it
  enters last, is in that face's plane, within a tolerance, and otherwise goes on to the edges
  and corners. Where the path enters the slab is worked out from where the core starts, so it is
  good only to a rounding of how far it came. Cast straight at a face of a cube 2 wide from 1000
  away, a ball's center came out 6.1e-5 off the plane, one rounding of 1000, to a tolerance of
  2.2e-5, a rounding of the cube's size and the radius: it went on to the edges and corners, which
  it never touches, and the cast gave `None`. Of 45 casts at five places on the face, from 10 to
  1e5 away, a ball's missed 15, every one from 1000, 3e4 and 1e5, and a capsule's lying along the
  face 9 of those, where an upright capsule's, whose segment crosses the plane wherever rounding
  puts its end, hit each time. Found by casting #161's sweep from 1000 away, and this one beside
  it.
- So the tolerance takes 16 roundings of how far from the polyhedron's origin the core starts,
  along the axis of its frame it is furthest along. The steps from there to the gap, the slab's
  entry, the move to it and the plane's side of it, round by no more than about 8 of them
  together, and a miss costs more than a point a little off: the part of a tilted capsule's
  segment that counts as in the plane is longer by the tolerance over its slope, and its middle,
  the point, further from its end by half that.
- The randomized suites draw shapes within a few sizes of each other, wherever in the world, so
  none of their casts starts far from what it hits, at any scale: `tests/polyhedra.rs` casts a
  ball, a capsule along the face and an upright one from 10 to 1e5 away.

A 3D capsule's way out of a box turned another way, by their distance (agent, 13 Dec 2026, #163):

- Where the capsule's segment doesn't cross the box, and no face of the box has it beyond by more
  than the radius, the way out is from the box's point nearest the segment, and their distance is
  the least of three, as where they touch in the sweep (#161): an end's from the box, by
  `outside_aabb`; a corner's from the segment's side, where the corner is square on to it between
  its ends; and the segment's side's from an edge's, where their lines are nearest between the
  ends of both. A face is nearest only where the segment lies along it, and then an end or an
  edge is as near. The corners and the edges go four at a time, as the sweep's do, and the least
  is picked by comparisons that LLVM makes selects (`Core::nearest`). From an edge, the way is
  along the cross product of the two, square on to both, as two segments' is where they cross
  (#77).
- Where two of them are as near within a rounding, as an end and the side beside it, the
  distance is flat across from one to the other, but the way isn't: rounding picked the end, 2e-8
  nearer in the square of their distance, 0.49, where the side is nearest, and the way out was
  7.8e-4 rad off, in 5 cases of 3D's suite at 1000 times the cases, 1 in 300,000. So there it
  takes whichever has the shapes the further apart along its way, as the casts do (#159), and of
  two as far apart, as the ends over a face, the nearer, on a cold path that only such ties take:
  it costs `collides`, `penetrates` and `cast` 0.7 to 1.3%. A rounding of the square of a
  distance is the distance times the shapes' size: taken as the size squared, the tolerance tied
  a capsule's ends 0.0057 and 0.0077 above a face, and 12 casts put the point up to 1.1e-2 off.
- `collides`, `penetrates`, the casts at rest, `cast` overlapping at the start and a move's start
  take it where they took GJK's distance, and `cast` takes the box's nearest point with it, where
  it found it again by GJK (#157). Under `Transform3d`, `collides` takes 115 ns, from 259,
  `penetrates` 113, from 258, and `cast` 195, from 471: 0.30, 0.037 and 0.052 times parry's 384,
  3047 and 3748. `toi` and `toi_and_exit` take `main`'s time. 3D's randomized suite passes at 1000
  times the cases.
- The test of the box's faces, which parts most pairs at once, is inlined into the queries'
  functions of the colliders and the move's `grown_way_out`, where the forms are in registers, by
  `Turned::way_out`, and the rest is one call. Behind `capsules::way_out`, which takes the forms by
  reference, the test read the capsule's center back with a load wider than the stores that wrote
  it, as a call of its own read the segment: a capsule's `collides` against a turned box whose
  face it is beyond took 38 ns on `main`, and 43 so, where it takes 32, and the start of a move on
  `slide3d`'s ramp of 16 turned boxes 662 ns on `main`, where it takes 206. The capsule's move
  there takes 1.97 µs, from 2.41, on 4 boxes 0.73, from 0.84, and on 1 0.23, from 0.25.
- Each of `collides_by_cores` and `penetrates_by_cores` finds the forms for the capsule and the
  box apart from those for the other pairs: found once for both, two turned capsules' `collides`
  took 1.15 times as long. `capsules::way_out` calls the formula out of line, as it called GJK, so
  that its code, which they take, is `main`'s but for the callee's name.
- A box that starts a move in a capsule or a segment turned another way comes out of it: the way
  out took the box, rounded by the skin, for a capsule, along its diagonal, which was apart from
  them, and it stayed in them. Its casts against a segment take the support functions still: the
  sweep's normal is the way between the nearest points, as long as the radius, and the skin is
  1/256 of the box's size, so rounding turned it by 4e-5 rad, where GJK's is exact
  (`backlog/performance.md`).
- No benchmark loop moved: 34 of `segments3d`'s, 50 of `enums3d`'s and 10 of `polyhedra3d`'s call
  functions that changed, and the capsule's other pairs, and `move_and_slide` on tiles and prisms,
  take 0.98 to 1.02 times `main`'s time, each the best of two runs in turn with `main`'s, but two
  turned capsules' `collides`, whose code is `main`'s, 1.02 to 1.03, and a capsule's move on one
  upright tile, 1.04 to 1.07 in three builds, and on four 1.00 to 1.03, where on 16 it takes 0.98
  to 1.00 times as long. That is the start's branch to the formula, which the move on tiles never
  takes: without it, one tile took 114 ns, as on `main`, to 121, but the ramp's 16 boxes 2.44 µs,
  to 1.97. A turned box nearby saves the move about 28 ns. The capsule's `move_and_slide` at
  `Vec3` is 9.9 KB, from 12.2, as every capsule and box take the formula, and its copy of the way
  out through GJK and EPA is gone. Computing the capsule's segment through the box's rotation, so
  that nothing of the branch is the same for every obstacle, took the move on 16 tiles to 586 ns.

A 3D capsule's casts against a segment or a capsule turned another way (agent, 14 Dec 2026, #165):

- Two capsules touch where their segments come within the sum of their radii, and a capsule and a
  segment where they come within the capsule's, so each cast sweeps `a`'s segment against `b`'s:
  `a`'s less `b`'s is a parallelogram, rounded by the radius, and what touches first is one of
  three: an end of one and the other's side, the end into the cylinder around it, a quadratic, for
  the four ends; an end of each, a quadratic, for the four pairs; or the sides, where the gap
  between their lines, along the cross product of the two, closes to the radius, a division. Each
  is worked out only where it holds, four lanes at a time, so the first of them is when they
  touch, picked by a select, with no tolerance (`interactions/rounded_segments.rs`), as against a
  box (#161).
- The cross product is worked out in `f64`, as in `f32` its direction is good only to a rounding
  over the sine of the segments' angle, and the gap along it is how far apart the segments are
  along it as computed, so that the shapes touch along the normal the cast gives, as #67's spans
  are taken. Where rounding puts another touch within a tolerance of the first, the cast takes
  whichever normal has the shapes the further apart, as against a box (#159, #161).
- Two parallel segments touch all along where their spans overlap, and the point is the middle of
  that, as two upright capsules turned the same way have it by the formula of a point against a
  box: by the touch that comes first, an end's against the other's side, it would be an end of the
  overlap, wherever rounding put it. Two upright characters that face different ways are such a
  pair.
- The test of whether the path enters the ball around `b`'s middle that holds every place `a`'s
  middle touches from is inlined into the casts' functions of the colliders, and the rest is one
  call. Most paths that miss the capsule miss that ball, and the rest start the search where they
  enter it, so that a cast from 1000 away hits as from nearby. Overlapping at the start, `cast`
  takes `penetrates`' way out, `segments_way_out`, and `b`'s point nearest `a`'s segment, as at
  rest.
- Each cast takes the sweep, and `move_and_slide` and `move_and_collide` with the skin on the
  radius, in `grown_support_hit`, after an `if` on `rounded_segments::can_be_pair`, by a new hidden
  constant, `Shape::CAPSULE`, sealed, that only a capsule and a game's own shapes leave true, so
  that rustc leaves the sweep out of every other pair's code.
- Under `Transform3d`, a capsule's `toi` against a segment takes 142 ns, from 790, `cast` 159, from
  944, and `toi_and_exit` 158, from 792: 0.17 to 0.20 times their time, and 0.06 to 0.09 times
  parry's 1797, 1781 and 2601. Against a capsule, they take 135, 172 and 181 ns, from 1044, 1534
  and 1051: 0.11 to 0.17 times their time, and 0.02 to 0.03 times parry's 6420, 6401 and 8960. Each
  is the best of two runs in turn with `main`'s. 3D's randomized suite passes at 1000 times the
  cases.
- `segments_way_out`, which the sweep takes at the start, is forced inline: once it had two
  callers, LLVM left it a call in `capsules::way_out`, and two turned capsules' `collides` took
  1.12 times as long in a run. Forced, every function that their `collides` and `penetrates`
  reach is `main`'s code but for `way_out`'s stack slots and a register in `segments::across`,
  but they still take 1.06 to 1.07 times `main`'s time, as each function starts elsewhere in a
  cache line: with every function aligned to 64 bytes in both builds, by
  `-C llvm-args=-align-all-functions=6`, they take 0.99 to 1.02 times as long, and `main`'s
  `collides` took 106.4 ns so, to 101.3.
- Every loop of `queries3d` is `main`'s, and so is every loop of `enums3d`, though 50 of them
  call functions that changed. In `segments3d`, the casts of a capsule against a segment and a
  capsule moved, and so did capsule–box's `toi` and `cast`, ball–capsule's `cast` at `Vec3`, and
  two upright capsules' `cast` and `toi` at `Vec3`, by registers and the stack, and a jump more or
  less, with the same calls. In `polyhedra3d`, a capsule's `toi` moved, by registers. A capsule's
  other pairs, and `move_and_slide`, take 0.98 to 1.02 times `main`'s time, each the best of two
  runs in turn with it, but for three that LLVM laid out otherwise, each 1.03 in two such runs:
  two upright capsules' `cast` at `Vec3`, 42.7 ns to 41.4, ball–capsule's `toi` at `Vec3`, 29.2
  to 28.4, whose loop and callees are `main`'s, and the capsule's move on 4 tiles, 191 to 186,
  whose code is `main`'s, 64 bytes further on.

Casts from far away (agent, 14 Dec 2026, #168):

- A cast that picks among slabs, or among crossings, by when the path enters them picks by
  rounding where two are within a rounding of each other, and when the path enters each is good
  only to a rounding of how far it came. Beside the eleventh review's two, the randomized suites'
  new `far` tests found such picks going wrong in two 2D segments' casts and in a capsule's leaving
  a prism, in up to 6 casts of 20,000.
- #134's sweep takes a core that starts more than twice the shapes' size from where it enters the
  slabs to that size short of there first, along the path, and works the slabs out again from
  there, as #161's and #165's sweeps start their search where the path enters a bound of their
  own. Its times go from then, and a touch at once, a graze that rounding put before it, is a touch
  then. So #162's term for how far the core is stays in the tolerance, but is a rounding of the
  shapes' sizes, or of a capsule's ends if it is far longer: from 1e5 away, it was 0.18, and took a
  capsule's segment that far above the face whose slab it entered last as on it, as the part of it
  that near the plane was over the face, and it hit 0.26 early along its path.
- Where the core doesn't touch across the slab it crosses first, by rounding, the sweep tries the
  other slabs it crosses then within the tolerance, by `meets` as #159 left it, before the edges
  and corners (`touches_across_tied`, out of line, as only those paths take it). Rounding decides
  which of two faces nearly in one plane, or parallel within a rounding, the core crosses the slab
  of first, and in the plane of the one it didn't, it can be past the other's by a rounding, and
  past their edge by that over the angle between them, over the other face: it touched neither,
  and went on to the edges and corners. From 1e4 away, a ball beside a face 1.2e-3 rad from the
  one it touches came 0.21 late along its path, and from 100 away, a capsule leaving a prism whose
  two long sides are parallel within 1e-6 rad left the slab of the side it came in by first, whose
  side there is only a corner, while still 0.049 into the prism. The other face's slab holds the
  core only where it is on that face. Widened instead by the tolerance, on the side that faces the
  way the crossed face does, the slab of a face 2.5e-3 rad from it held a ball's center past their
  edge, and the contact took the crossed face's normal and point, 2.6e-3 from where they touch, in
  22 of 3 million casts in 3D's suite at 1000 times the cases.
- So only faces nearly in one plane, or parallel, can tie so: by convexity, a ball's center as far
  out from two faces' planes as the radius, within the tolerance, is over either face only if the
  radius times one less the cosine of the angle between them is within the tolerance too, and
  otherwise it is beside their edge, where the edges and corners find it. Each face keeps that for
  the plane nearest to parallel to its own, its `bend`, found with the hull by a grid of the
  normals' directions, and the sweep scans the other slabs only where it is within the tolerance.
  Scanned on every path that goes on to the edges and corners, a third of a ball's against a ramp,
  they took its `toi` 1.04 times as long, and its `toi_and_exit` against a rock 1.11.
- The start from nearby is out of line, and cold, and the slabs' work forced inline into both
  starts: with two callers, LLVM left it a call, and a ball's `toi` against a ramp took 1.05 times
  as long.
- A ball's casts against a ramp or a rock take 1.00 to 1.03 times `main`'s time, for the test of
  whether it starts far and of the face's bend, and its `move_and_slide` on a slope of prisms
  1.03 to 1.07, about 5 ns a cast. A capsule's casts take 0.97 to 1.01 times as long, and its move
  0.97 to 0.98, and every other query of `polyhedra3d`, every move of `slide3d`, the casts of
  `segments3d`'s capsules and of `enums2d` and `enums3d` 0.97 to 1.03, each the best of two runs in
  turn with `main`'s. The basic pairs' loops are `main`'s, in 2D and 3D. Eleven of `segments3d`'s,
  a capsule's casts, moved by registers and the stack, though no code of theirs changed, as rustc
  split the crate otherwise, and so did a capsule's `toi` in `polyhedra3d` and a point's `cast`
  against a ball through a `Shape2d` at `Vec2`.
- 2D's two segments take all four crossings of the parallelogram of the moves that put one on the
  other from the same two numbers, `dir × offset` and `dir · offset`, each rounded once, so that
  they are of one line within a rounding of the path: whether it is within a side, and when it
  crosses it, as where it does along `dir`. Each crossing worked out from its end, a path that
  enters near a corner could pass both sides there or neither, and it entered where it leaves, or
  left where it enters, by up to 6.8 along its path, from 1e5 away, in 1 to 6 of 20,000 pairs; and
  with the time by each side's cross product with `offset`, a path nearly along a side crossed it
  a rounding over the sine of their angle from where it is within it, and entered 10 roundings
  early from 1e4 away, in one pair of 100,000.
- The `far` tests cast `a` straight through the middle of `b`'s points from 10 to 1e5 away, for
  every pair, at positions and under a turn, and ask that it enter before the middles pass and
  leave after, and that the shapes be no further into each other or apart, by the truth's depth,
  at either time than the slack: a pair with a formula, a separating axis test or a sweep 8
  roundings of how far it came, `f32::EPSILON` times that, and 2e-5 of how far they reach
  together, the sweeps' tolerance in their ties, and one through the support functions 24
  roundings, by the ray cast's tolerance, and the same of their size. At 1000 times the cases,
  the first come within 5.5 roundings from 1000 away, and a capsule against a polyhedron within
  61 from 10 away, its tolerance, and the second within 18, 27 from 100 away and 81 from 10
  (Later). The
  depth, not the time along a normal: near an edge, a polyhedron's cast against a point from 1e4
  away took the face whose slab the point entered last by rounding, 14.5 roundings late along the
  normal of the other, square on to it, where the shapes overlap by no more than the slack. A
  path that goes no deeper into `b` than twice the slack, as through a sliver from far away, is
  too close to call.

A hull's features, few and many (agent, 14 Dec 2026, #171):

- `Features::of` finds each face's and each edge's direction once by comparing it with those it
  kept before while there are at most 64, `FEW`, and by a hash of their bits past that, and the
  faces' bends pair by pair up to 512 faces, and by #168's grid past that. Most polyhedra a game
  makes have a few dozen faces, for which a hash costs more to build than it saves: by the grid
  alone, a hull of 6 points on a sphere took 21.3 µs, where it took 10.2 before #168 and takes
  10.7, and by comparison alone, one of 100,000 took 40 s, where it takes 14.5. What is left is
  each face's reach, by `span` over every vertex (Later).

Casts through the support functions from far away (agent, 15 Dec 2026, #174):

- `sweep` measures the set of the moves that put `a` onto `b` from the middle of where the path's
  line is in the set's slab across it, which the two support points it takes for the slab give,
  and takes its times from there. The cores are measured from `b`'s origin, so the set's points
  and the ray's were about as far from there as the shape started, and the ray cast stops once
  it is within 16 roundings of its coordinates of the set: up to that, over the cosine of the
  angle the path meets the set at, early. From 1e5 away, a 2D segment's cast against a capsule
  came 1.35 early, 113 roundings (eleventh review). A point less the middle rounds by a rounding
  of the difference, about the set's size, so each is as precise as the support function gave it.
- The randomized suites' `far` tests hold every pair to one slack, 8 roundings of how far it came
  and 2e-5 of how far the shapes reach together, and `Slack::SUPPORT`, 24 roundings, went. Past
  that size's term, at 1000 times the cases, the pairs through the support functions come within
  3.3 roundings in 2D and 4.3 in 3D, where on `main` they came within 17.7 and 16.0 at 100 times,
  and the other pairs within 3.4 and 5.5.
- The middle of the slab, not where the path enters a ball around `b`, as the backlog had it: the
  slab's two support points are there already, and only a path that comes near the set needs the
  precision, whose coordinates are then about the set's size from the slab's middle.
- The tolerance has no term for the support points' own rounding where the cores are, of about
  how far the shape started: a curved shape's support function, as an ellipsoid's, gives a new
  point, rounded there, for each direction, but the ray cast stops on the hull of the points it
  has found, which their rounding doesn't change. Of 12,000 slanted casts of a point at an
  ellipsoid from 1e3 to 1e6 away, none missed, and each came within 2.5 roundings along its path,
  to `main`'s 20.5. With 4 roundings of how far as such a term, a ball's slanted casts at a cube's
  edges and corners came within 4.7 roundings in depth, and come within 1.6 without, to `main`'s
  16.3.
- Each ray cast starts from the support point that the sweep found for the slab, where it found
  it again. So two rocks' casts in `polyhedra3d` take 0.92 to 0.95 times `main`'s time, each the
  best of two runs in turn with `main`'s, where measured from the middle and found again they took
  1.01 to 1.04 times, for a subtraction more a support point. `segments2d`'s capsules turned
  another way take 0.98 to 1.01 times as long, and `segments3d`'s, whose sweeps take no ray cast,
  0.99 to 1.01.
- The basic pairs' loops are `main`'s, in 2D and 3D. Five of `enums2d`'s moved, by an instruction,
  the `cast` of the basic pairs held in `Shape2d`s at `Vec2`, whose loops hold the casts through
  the support functions inline, and take 0.999 to 1.002 times `main`'s time, and 131 of
  `segments2d`'s, `segments3d`'s, `enums2d`'s, `enums3d`'s and `polyhedra3d`'s call functions that
  changed.

Casts through the support functions, from now on (agent, 15 Dec 2026, #177):

- Each casts one ray for the entry, forward from where the path's line enters the set's slab, or
  from now where that is past: from inside the set, the ray hits at once, and the shapes overlap
  now. A set the path has left behind has no entry, and no ray. `sweep` cast the entry and the
  exit over all of time, and `from_span` cut them to now on, so `toi` took the exit too.
- The ray cast hands back where it reached the set, `Reached`, and only `cast` works out the hit's
  normal and point from it. The exit goes only into `toi_and_exit`, and into the way out of a
  `cast` or a move that starts overlapping, by `exit_along`. The three take the same entry, so
  their times agree to the bit, as the randomized suites check.
- Two rocks' `toi` takes 0.42 times its time, `cast` 0.49 to 0.50 and `toi_and_exit` 0.65 to
  0.66, and a 2D capsule's against a box, a segment or a capsule turned another way 0.37 to 0.42,
  0.55 to 0.60 and 0.65 to 0.70, each the best of two runs in turn with `main`'s.
- 3D's `grown_support_hit` calls the move's cast through the support functions out of line,
  `grown_cores_hit`: inlined, LLVM made the polyhedra's sweep beside it otherwise, and a ball's
  move on 8 and 32 prisms took 1.02 and 1.03 times `main`'s time, where it takes 0.99 to 1.00.
- 3D's `span_by_cores` and `toi_of_cores`, a capsule's casts through the support functions, are
  out of line: with one caller each, LLVM inlined them into `toi_and_exit_by_cores` and
  `toi_by_cores`, and the sweeps beside them, against a turned box, segment or capsule, took up
  to 1.06 times as long. They take 0.98 to 1.01, and a capsule's `cast` against a turned segment
  165 ns, to 207 on `main`, as #165 timed it.
- 2D's `toi_and_exit` keeps `from_span::toi_and_exit` around the span, though the span needs no
  cut: without it, ten of `queries2d`'s basic pairs' loops moved. `toi`'s own path, `support_toi`,
  moved box–box's and ball–box's under `Transform2d`, by a jump and an order, which time as
  `main`'s. An upright capsule's `toi` against a box at `Vec2`, whose loop holds that path, takes
  15.0 ns, to 14.5, and two upright capsules' 1.02 to 1.04 times as long: with it out of line for
  a capsule's pairs, by `toi_by_cores`, they took as long.

The API, from its first review (agent, 30 Nov 2026, #57). What it renames and takes away goes
out in 0.5.0:

- A query is a method of `Collider`, with no trait of its own. The traits were a second way to
  call each query, with a second copy of its docs, and only the tests' bounds named them. A
  function over any two colliders bounds their shapes and transformations, as
  `move_and_slide` does. A trait can come back without breaking anything, if a query against
  something other than a collider needs one: a method of the type wins over a trait's.
- Only what a game calls is public. GJK, EPA and the ray cast are how the queries work, and
  free to change: a game with a shape of its own implements `Shape`, which asks for its
  support function and nothing else. A trait asks an implementor only for what the queries
  call.
- One name for one thing, the same in 2D and 3D: a collider's `transformation`, and its
  `translation` and `rotation`.
- The casts answer when, so they take `vel` alone and look as far ahead as it takes.
  `move_and_slide` answers where the shape ends up, so it takes the step's `time` too. In
  both, `vel` is a velocity and a time is in the unit it is per: a game passes its velocity
  and compares `toi` with its step. A cast with a horizon would be a second way to write
  `toi(..) <= dt`, and would not say when a later hit comes.
- An answer whose parts need names is a struct, as `CastHit` and `Slide` are. `toi_and_exit`
  gives a tuple: its name gives the order, and it destructures in one line.
- `penetrates` keeps its name: the field calls its vector the penetration, and it reads
  beside `collides`.
- `move_and_slide`'s skin stays 1/256 of the shape's size: the platformer needed no other. A
  parameter comes with a game that needs one.

From the second review (agent, 2 Dec 2026, #68). The paths it moves go out with the next
release that breaks the API:

- Each public type has one path: a shape, and `Primitive`, in `shape`, a transformation in
  `transformation`, `CastHit` in `cast`, `Slide` in `slide`, and `Rotation2d` at the root
  beside `Vec2`, as `Quat` is in 3D. A module of one type, or of trait impls alone, is private. The
  prelude has what a game names.
- 2D and 3D have the same API, but for what only one of them has: `Rotation2d` and angles in 2D,
  `area` and `volume`, `square` and `cube`, and `Poly2d` until 3D has its own, as
  `move_and_slide` was until #93. A method or a constructor that one has, the other has too, by the same name, and
  in its prelude if the other's is.
- `Collider::new` stays beside a shape's `at`: it is a `const fn`, for a collider in a
  `static`, and `at` calls it.
- 3D's separating axis test works in `b`'s frame, for the cross products of its edges (#67).
  2D's axes are the shapes' own edges' normals, with no cross products, so its test, in the
  world from `b`'s anchor, is as exact, and polygons keep it. A pair that the polygons' test
  makes slow can have a test of its own, as two turned boxes have since #72.
- 2D's rotation is `Rotation2d`, which was `Rotor2d`: the type of a `rotation`, in plain words,
  with auburn2d's `2d`. Not `Complex`, as it is always of unit length, and not `Quat`'s style:
  that is glam's name, and auburn3d takes glam's type as it is. bevy's `Rot2` is a type of its
  own, which auburn2d can't take as it takes bevy's `Vec2`.

From the third review (agent, 3 Dec 2026, #78). What it changes goes out in 0.6.0:

- `Shape2d`'s constructors take what the shapes' own `new` take, and are `const fn` as theirs
  are.
- `Shape2d` stays exhaustive. A game that draws its shapes by matching on it learns of a new one
  from the compiler, and a new variant goes out with a release that breaks the API, as
  `Segment` and `Capsule` do in 0.6.0.
- With `bevy`, each crate converts its own transformation into bevy's `Transform` and back, as
  exactly as the two types allow, and has no conversion that drops a part without saying so.
- auburn2d turns a shape by an angle, or by a rotation's cosine and sine. `Quat` is 3D's: in 2D,
  bevy's `Transform` is a transformation as it is.
- The basic pairs' loops change with code they never run, as LLVM inlines and lays out a query
  before it folds away the arms that a pair never takes. A change to the queries is checked by
  diffing those loops with `main`'s. A query that picks its path by the shapes' types would keep
  them apart by construction: rustc leaves out the other arm of an `if` on a constant once a
  function is monomorphized. A `match` on an enum constant keeps every arm on stable 1.100.

The API before 0.6.0 (agent, 3 Dec 2026, #79):

- A `Transform2d` converts into bevy's `Transform` with a z scale of 1, not its own: a negative
  scale is a half turn in the plane, which `(s, s, 1)` keeps, where `(s, s, s)` would mirror.
- A bevy `Transform` turned off the z axis converts into its turn about z, `w + z k` normalized,
  so that the `Rotation2d` is of unit length, as `from_cos_sin` checks in a debug build. Divided
  by the whole quaternion's length, as it was, it came out shorter and shrank the shape: to
  nothing, under a quarter turn about x.

The fourth review (agent, 4 Dec 2026, #89). What it changes goes out in 0.7.0:

- The hidden constants that pick a query's path, `Shape::BASIC`, `BOX` and `SEGMENT`, and the
  transformations' `TURNS`, are sealed, of a type a game can't name. They say which path auburn
  takes, not what a game means, and each fast path since #82 has added one, so they have to be
  free to change. A game's shapes and transformations keep the defaults, which are always right:
  set wrongly, the constants gave the same answers by slower paths, but `BASIC` on a capsule,
  whose `penetrates` then went through EPA.
- Their type is `sealed::Flag(pub(crate) bool)`, public in a private module, and a query reads
  one as `S::BASIC.0` (#91). A trait has no other way to keep a constant from being overridden:
  a game can't name the type, nor leave it to inference, as `const BASIC: _` is an error. The
  doctests in `sealed.rs` try both, and reading one, and fail to compile; on stable, rustdoc
  doesn't check a `compile_fail`'s error code, so each tries one line in an example that compiles
  without it. The benchmarks' loops are `main`'s.
- `Rotation2d` is made from an angle by `from_angle`, as `Transform2d` is, and gives it back by
  `angle`.
- `Shape2d` stays `Copy`, with `const fn` constructors, and has no polygon, whose vertices are an
  `Arc`: a game with polygons and other shapes in one enum makes its own.
- Now that `Shape` takes no `dyn`, a game with shapes of several kinds makes an enum of them that
  hands out each one's `primitive`, as `Shape2d` does. Through it, the basic pairs took the other
  pairs' path, up to 14 times their own types' time, until #94 handed them to their own types'
  formulas.
- The split held: #86 to #88 changed segments' and capsules' code, and moved none of the basic
  pairs' loops, in 2D or 3D, but for the numbers of one callee's blocks. Among the other pairs,
  code a pair never runs still moves its loop: in the shared matches, #87's test of a box and a
  segment made 2D ball–capsule `cast` three times the size, so each query takes them first, by
  `Shape::SEGMENT`.

The fifth review (agent, 5 Dec 2026, #99):

- 2D and 3D have the same API still, but for what only one of them has: 3D's `move_and_slide`,
  `Slide` and `SlideHit` are 2D's, field for field, with the same `MAX_HITS`, and both have
  `Collider::bounding_box`.
- What a walker does beside `move_and_slide`, standing at the edge of a ledge, stepping up and
  keeping to the ground down a stair, stays the game's: it is a character controller, above the
  base layer, as the city's walker is. What the base layer owes it is a way to make those moves
  that keeps the skin auburn's own. A cast leaves the walker touching, inside the skin, and the
  next `move_and_slide` moves it out the shortest way, which at the edge of a ledge creeps it off,
  so the city keeps twice the skin clear, by the docs' number. `move_and_collide` is that way
  (#100).
- The seal holds (#91): each `compile_fail` in `sealed.rs` fails with the one error it names, on
  stable and on nightly, whose rustdoc checks the code.
- So do #94's two calls, on the nightly of 4 Dec 2026. With the other pairs of `Shape2d`s inline
  in `collides`, as before `collides_others`, two `Shape2d`s took 1.1 to 1.5 times as long, two
  boxes 3.4 ns at `Vec2`, to 2.3. With 3D's casts of each pair inlined, as 2D's are, they took up
  to 2.7 times as long, ball–ball `toi` at `Vec3` 19 ns, to 12.1.
- Every timing these notes and the backlog's Later give holds within 5%, on a nightly that moved
  none of the benchmarks' loops, only the ray cast's simplex functions, out of line, which the
  casts through support functions call. #96 and #98 moved no loop.

The sixth review (agent, 5 Dec 2026, #109):

- 2D and 3D have the same API still, but for what only one of them has: `move_and_collide` is in
  both, with the same parameters, and gives the same `Slide`. It isn't a second way to do what
  `move_and_slide` does: one stops at the first hit, as a game's own moves need, and the other
  slides on along it.
- The city's walker pins #93's auburn, so it still stands on the ground by a cast and keeps twice
  the skin clear by its own `CLEAR`, in `ground` and `headroom`. Each is one `move_and_collide`,
  down or up by its reach, kept if the hit faces the right way, as `walk` in 3D's `tests/slide.rs`
  stands a capsule at the edge of a ledge. Moving its `rev` is the city's.
- A velocity for each obstacle, which the city's log leaves open, waits for a game that needs what
  moving in a mover's frame can't do: the walker rides movers and is pushed by them, by a
  `move_and_slide` in each one's frame, in about 50 lines, and every mover there goes along at
  one velocity through a step.
- auburn keeps glam 0.32 until the next release that breaks the API, and takes bevy's then, 0.33
  as of bevy 0.20.1, though glam 0.34 is out: every game of the owner's takes the `bevy` feature,
  whose vectors are bevy's own, and one that takes auburn's glam beside bevy shares its vectors
  with bevy only if they are the same version. No release breaks the API for glam alone.
- `move_and_slide` keeps `out_of` and `first_hit` written out (#100): calling them, its copies in
  3D's `tests/slide.rs` came out from a third smaller to 8% larger, and the random scenes took
  12.3 ms, to 11.7, in two runs of 30 interleaved, though the wanderer took the same.
- The Tests note's build times hold, though #107 moved the suites' ground truth onto bevy_math's
  glam: by the `randomized` profile (#102), 2D's suite builds in 88 s at 2.0 GB and 3D's in 44 s
  at 1.3 GB, and as CI builds them, in 15.1 s at 2.8 GB and 7.3 s at 1.7 GB.
- With neither glam nor bevy, the crates have no vectors and don't build, a set no game can
  take: a `compile_error!` says so since #111. Both build on Rust 1.88 with their default
  features, and declare no `rust-version`: forge's MSRV job would test the whole workspace with
  `--all-features`, which bevy holds at 1.94.
- Every timing these notes and the backlog's Later give holds: on the nightly of the fifth
  review's run, every benchmark loop is the same as then. 28 of 3D's call EPA's `carve`, whose
  panic message #103's spelling made a byte shorter.

The seventh review (agent, 6 Dec 2026, #124):

- 2D and 3D have the same API still, but for what only one of them has, and for how a polygon and
  a polyhedron give their vertices: `Poly2d` as a public field, `points`, in the order a game
  listed them, and `Poly3d` by `vertices()`, the hull's. With the next release that breaks the
  API, `Poly2d` takes any points too, and gives its hull's vertices by `vertices()`, in order
  around it, as its test takes them: one name in 2D and 3D, no concave polygon, which debug
  builds panic on and a game's dragged or generated vertices make, and room to keep what its
  test takes beside them, as `Poly3d` keeps `Features`. A game that lists a convex polygon's
  corners in order gets the polygon it listed.
- A game that draws a polyhedron it made from a mesh draws the mesh. Only one made from points,
  as a rock drawn at random, needs the hull's faces, which `Poly3d` finds and doesn't keep: they
  come with the first game, or the playground in 3D, that draws one. No game of the owner's has
  a polyhedron yet.
- A game with polygons beside the other shapes wraps `Shape2d` or `Shape3d` in an enum of its
  own, `Shape(Shape2d)` and `Poly(Poly2d)`, and implements `support` and `primitive` by two arms
  each: about 20 lines, which work in both crates, tried in a crate of their own. That is no more
  than it should write, as `Shape2d` stays `Copy` (fourth review). `Shape2d`'s and `Shape3d`'s
  docs show one (#128).
- The city's walker, caught between a mover and a wall, ends up in one of them by as much as the
  room is short, and asks `penetrates` how deep, in 8 lines, after a step in which something
  stopped a push, at no cost that shows (its `FRICTION.md`). `Slide` says nothing of what it
  started in or ended in: a field for that waits for a game that needs what `penetrates` can't
  tell, as the walker dies first.
- The queries are generic, so they compile at the opt-level of the game's crate that calls them,
  not at the one it sets for its dependencies: the city's bake took 6.6 s at 0, and 0.8 at 1 or
  3. auburn can't change that, and its docs can say so.
- #121's one limit of edge pairs for every query, and #123's test of a ball's and a capsule's
  core, keep `collides` in agreement with the casts at rest and with `penetrates`, and are worth
  what they cost: at `Vec3`, a box's `collides` against a rock takes 249 ns, to GJK's 152 before
  #121, and a capsule's 215, to 170 before #123, as those pull requests found, but where a game
  turns its rocks, under `Transform3d`, they take 283 and 241, to GJK's 315 and 368. At `Vec3`,
  parry's take 259 and 294.
- 3D's randomized suite takes most of CI's test job since #117: on Linux 23 s of it before #117,
  86 after, and 130 to 170 since #121, and on macOS up to 233, of a job that takes 4.5 to 7.5
  minutes on each system, where it took 1.5 to 4.5. A polyhedron's pairs take 87% of its slowest
  test, `toi_and_exit` under `Transform3d`, most of it the truth's sweeps of a ball and a
  capsule, each of 328 depths, a point's nearest over every triangle and a segment's distance from
  every edge. So the truth goes cheaper next. In the `randomized` profile, at 20 times the cases,
  the suite passes in 32 s, as #121's did in 36.
- #111, #113 and #115 hold: `features.yml` checks the one error, 2D's valley tests pass, and the
  basic pairs in a `Shape3d` take #115's time, as `enums3d`'s loops are #115's.
- Every timing these notes and the backlog's Later give holds: on the nightly of the sixth
  review's run, every 2D benchmark loop, and every 3D one of the basic pairs, the segments and
  the capsules, is the same as then, but for two turned boxes' `toi` under `Transform3d`, which
  #121 timed as before. 18 of `segments3d`'s and 20 of `enums3d`'s call EPA's `carve`, whose rare
  growth of a vector LLVM now shares with `Poly3d`'s hull, and 5 of `enums3d`'s `toi_of_types` of
  two boxes, which holds that `toi`.

The eighth review (agent, 6 Dec 2026, #133):

- Neither crate's public API changed from 0.7.8 to 0.7.11, item for item and signature for
  signature, by rustdoc's JSON with every feature. 0.8.0 isn't due: no game of the owner's needs
  what waits for it, `Poly2d` as the hull of any points, behind `vertices()` (seventh review), and
  glam 0.33 (fifth review), as only the playground makes a `Poly2d`, and every game takes the
  `bevy` feature, whose vectors are bevy's. glam 0.34.3 and bevy 0.20.1, on glam 0.33, are still
  the latest. Both go out with the first change a game needs that breaks the API.
- The city walks on slopes since its Highlands (city #43), on 0.7.9 (#125): a `Poly3d` prism under
  each triangle of its land's heights, beside its boxes, in an enum of its own, `Form`, by two arms
  in `support` and `primitive`, which worked the first time. It draws its land's mesh, not the
  prisms' faces, which still wait for the playground in 3D. A step of its walker on the land
  takes some 18 µs, to 0.5 among Downtown's boxes, most of it a capsule's casts against the
  prisms, which go through support functions: 1264 ns a cast, to 39 against a box, by its
  `FRICTION.md`. In `polyhedra3d`, an upright capsule's `cast` against a ramp takes 1594 ns at
  `Vec3`, where against a box it takes 37.5. They go under Now. A heightfield goes under Later,
  beside tilemaps, as a `Poly3d` of three points is a triangle already, and a prism's depth is
  what keeps the walker from catching on the edge between two from below.
- #131 holds, in a game too. Built against 0.7.9 and against 0.7.11, and run in turn 5 or 6 times
  each, Downtown's wanderer, the city's capsule among boxes in its enum, takes 7.3 ms for its 20,000
  steps, from 10.2, and the Highlands' 532 ms for 30,000, as on 0.7.9's 534, as its time is the
  casts against the prisms, which #131 leaves out of line. Each of the walker's two copies of
  `move_and_slide` is 12.2 KB, from 3.0, but auburn's code in its binary is 203 KB, from 222, as
  the calls they inlined are gone. `slide2d` and `slide3d` take #131's time, within 3%: 3D's ball
  and capsule take 22 and 35 ns a tile, to a box's 13.
- #127: no game of the owner's needs a switch of auburn's own for its forced inlining, apart from
  debug assertions. In the city's debug build, at opt-level 1 and its dependencies at 3, built with
  auburn's debug assertions and without them, and run in turn 4 times each, Downtown's walker took
  16.6 ms for its 20,000 steps, to 13.1, and the Highlands' 743 ms for 30,000, to 734: at most
  0.18 µs a step, of a frame of 16.7 ms. Its bake, 30 million rays, takes 0.8 s at start at
  opt-level 1, with them, as at 3.
- #130 holds: of 3D's 1024 scenes of a ball on 16 tiles, one still hits the next tile's rounded
  edge first, with its normal turned by 2.1e-4, and keeps 1.06e-4 more speed, which the benchmark
  allows, and no scene of a box's or a capsule's does.
- #126 holds: since it, 3D's randomized suite takes 24 to 44 s of CI's test job on Linux, 19 to 61
  on macOS and 29 to 49 on Windows, as 2D's takes 24 to 42, 18 to 51 and 28 to 41, in test jobs of
  1.5 to 5.2 minutes. At 20 times the cases, in the `randomized` profile, it passes in 8.5 s. The
  Tests note's build times hold with its truth: 2D's suite builds in 88 s at 2.0 GB and 3D's in
  61 s at 1.7 GB in that profile, and in 15.2 s at 2.8 GB and 10.6 s at 2.4 GB as CI builds them.
- Every timing these notes and the backlog's Later give holds: on the nightly of the sixth and
  seventh reviews' runs, every benchmark loop is #123's, and so is every function they call, but
  for which type's name LLVM gives the one growth of a vector of 24 bytes that 58 of 3D's call,
  `HorizonEdge`'s where it was `DVec3`'s: the same code.

The ninth review (agent, 8 Dec 2026, #145):

- Neither crate's public API changed from 0.7.11 to 0.7.15, item for item and signature for
  signature, by rustdoc's JSON with every feature. 0.8.0 isn't due: no game of the owner's needs
  what waits for it (eighth review), as the arena game is on auburn2d 0.3.3, the platformer has no
  code yet, and the city takes auburn3d with the `bevy` feature. glam 0.34.3 and bevy 0.20.1, on
  glam 0.33, are still the latest.
- The nightly of 6 Dec 2026 moved no benchmark loop: #134's code, built by it and by the nightly
  of 4 Dec, has the same 1012 loops, by a copy of the older build's assembly kept aside before
  `diff-loops.py` threw it out for the new rustc. From #134 to #144, no 2D loop moved, and each 3D
  one moved where its pull request said: #136 none, #138 only the formulas' new loops, #139
  ball–box's casts, two turned boxes' `cast` and `toi_and_exit` under `Transform3d` by registers,
  and a polyhedron's casts of a point, a ball and another polyhedron, 23 instructions longer,
  which it timed within 2%, and #141 the capsules' and `enums3d`'s callees.
- #134 holds: at `Vec3`, a ball's `toi` against a ramp takes 124 ns and a capsule's 216, and
  `move_and_slide` of a capsule on 2 and 32 prisms 0.90 µs and 9.5. In the city, built against
  0.7.9 and 0.7.15 and run in turn 5 times each, the Highlands' wanderer takes 114 ms for its
  30,000 steps, to 540, on the same walk: 3.8 µs a step, to 18. The three casts that 3D's suite
  fails at 100 times the cases fail on #133 too, the same cases with the same answers, and #134
  fixed two more there, a capsule's casts at rest against a polyhedron, whose point was 0.89
  outside it. Each of the three puts the point outside the shapes, by up to 0.81, at the right
  time and normal: they go under Now.
- #136 holds on its floor of tiles: a ball takes 10.4 ns a tile, a box 12.5, and a capsule 12.8,
  from #136's 13.7 by #139, and a box on one tile 85.7 ns, to 81.1 on 0.7.12. The city doesn't
  gain by it, as Downtown's ground is one box, so that the walker crosses no seams: its walker
  takes the pass beside the edges in 974 of its 25,534 searches for a first hit, on 667 of its
  20,000 steps, and the Highlands' never. Downtown's steps took 7.42 ms on 0.7.13, to 7.23 on
  0.7.12, and take 7.22 on 0.7.15, after #139.
- #138's formula is still the one a game would write: Ericson's 5.5.7, the slab test of the box
  grown by the radius, and the capsules around the edges where the path gets there beside them.
- #139's inlining of `rounded_edges_touch` and `rounded_edges_exit` still pays, though a
  capsule's box no longer reaches them: out of line, as before it, a ball's casts against a box
  take 1.00 to 1.07 times as long, through a `Shape3d` 0.97 to 1.04, and a capsule's against a box
  or a segment up to 1.04. But two upright capsules' `toi` and `toi_and_exit` take 0.95 and 0.94
  times as long, as their loop holds the box's edges, which they never reach (Later). Two turned
  boxes' `toi` under `Transform3d` takes 134.7 ns, to 133 before #139 and 137.7 with the edges out
  of line: where LLVM lays out the binary.
- #141 holds: by a capsule's own formula against a segment along its axis, a third of
  `segments3d`'s, a capsule's casts against a segment took 1.10 to 1.16 times as long at `Vec3`,
  as the branch on which splits the pairs by chance, as #141 expected.
- Every timing these notes and the backlog's Later give holds within 3%, where it was taken: the
  loops are the same, and those that moved time as their pull requests found. But a capsule's
  `toi` against a segment at `Vec3` has taken 25.0 ns since #141, to the formula's 22.6, where
  Later had 24.3, from #139.

The tenth review (agent, 11 Dec 2026, #156):

- Neither crate's public API changed from 0.7.15 to 0.7.19, item for item and signature for
  signature, by rustdoc's JSON with every feature. 0.8.0 isn't due: no game of the owner's needs
  what waits for it (eighth review), as the arena game is on auburn2d 0.3.3, the city pins
  #125's auburn3d with the `bevy` feature, and the platformer's own repo has no code yet: the
  playground's platformer is auburn's. glam 0.34.3 and bevy 0.20.1, on glam 0.33, are still the
  latest.
- The nightly of 10 Dec 2026 moved no benchmark loop: #145's code builds the same 1030 loops by it
  and by the nightly of 6 Dec, and every function they call. From #145 to #155, each loop moved
  where its pull request said: the 24 casts of a 2D capsule's pairs (#152), and no other loop but
  by what it calls, `cast::nearest` (#148) and `Simplex::nearest` (#154).
- #146 and #148 hold: GJK never runs on the benchmarks' pairs, as a print in each cold path
  printed nothing over every benchmark's check of its 1024 pairs. 3D's randomized suite passes
  at 100 times the cases, and 2D's, whole, at 1000.
- 3D's suite at 1000 times the cases finds no cast that stalls (#154), but 12 casts of about 3
  million put the normal or the point off: a capsule's against a polyhedron, each just past the
  suite's slack, 1e-3 of the largest size a scene draws, and a capsule's at rest deep in a turned
  box, whose point is 1.27 outside it. #145's code gives the same 12 answers, and 9 more, each a
  point off the shapes by up to 0.64, that #146 fixed. They go under Now.
- `settle`, the GJK distance, keeps the face across from its new point as #154 left it: in 3D's
  suite at 20 times the cases, rounding takes it back to that face in 1 to 2% of its calls, each
  time at the very distance it had, and it stops there. Of the new point's faces, the nearest is
  up to 7.8e-4 further, its way 6.9e-4 rad off: where the ray cast has to get on from where it
  stands, `settle` can stop, and that face is the better answer. Looking only at the new point's
  faces took 0.94 to 0.99 times as long where it runs, which a copy of the simplex it had could
  keep, with its answers (`backlog/performance.md`).
- The platformer's collision code (#150, #151), the floor and a wall by the hits' normals, a cast
  of its lower half for a wall beside it, and one-way platforms by a filter on `bounding_box`, is
  a character controller's, with the game's own thresholds: nothing that the base layer owes it.
- #152's `can_have_capsule` holds: a capsule's pairs held in `Shape2d`s, which take the matches,
  take 1.24 to 2.44 times their own types' time in the casts at `Vec2`, and up to 4.10 in
  `collides`, but no game of the owner's casts one in a loop: the playground's platformer casts its
  capsule in `wall_near` alone, twice for each tile nearby a step. A copy out of line for the
  other pairs of those shapes stays under Later, with the numbers.
- Every timing these notes and the backlog's Later give holds, where it was taken: the loops are
  the same, and those that moved time as their pull requests found. A 2D capsule's own types at
  `Vec2` take #152's multiples of the formula's time, within 0.03, and a capsule's pairs turned
  another way, in 2D and 3D, and a ball's and a capsule's `toi` against a polyhedron, #154's and
  #134's times within 2.2%.

The eleventh review (agent, 14 Dec 2026, #167):

- Neither crate's public API changed from 0.7.19 to 0.7.23, item for item and signature for
  signature, by rustdoc's JSON with every feature, but for `Capsule`'s docs in 3D, and with its
  hidden items, `Shape::CAPSULE`, sealed as the others are (#165). 0.8.0 isn't due: no game of the
  owner's needs what waits for it (eighth review), as the city pins #125's auburn3d with the
  `bevy` feature, the arena game is on auburn2d 0.3.3, and no other repo of the owner's takes
  auburn. glam 0.34.3 and bevy 0.20.1, on glam 0.33, are still the latest.
- Every pair hits from far away. Cast straight through the other's middle from 10 to 1e5 away,
  4000 times a pair, turned and not, in 2D and 3D, against the cast on the same line from 3 away,
  none misses, and every pair by a formula or a separating axis test, #161's and #165's sweeps
  included, comes within 7 roundings of how far it came, `f32::EPSILON` times the distance, late
  or early. A ball's and a capsule's casts against a polyhedron, #134's sweep, don't: from 1e4
  away a ball's came 0.21 late, as rounding had it enter last the slab of a face nearly in the
  plane of the one it is over, and from 1e5 a capsule's 0.27 early, as #162's tolerance, 16
  roundings of how far the core starts, took a tilted segment 0.18 above the face as on it. They
  go under Now, with a test of far casts for every pair: the suites draw shapes within a few sizes
  of each other, so none of their casts starts far from what it hits, and the probe found these
  in seconds, as it would have #162. The casts through the support functions come early, by up to
  45 roundings in 3D and 113 in 2D, by the ray cast's tolerance (Later).
- #159's, #161's and #165's ties, and #162's far tolerance, could be one tolerance. The box's and
  the segments' sweeps take one, a rounding of the shapes' sizes and of how far the core starts,
  in their ties alone, where a wider one can't make the answer worse: `furthest_apart` takes the
  way that has the shapes the furthest apart, and along any way they are at most their distance
  apart, which only the right normal reaches. The polyhedron's sweep takes the sizes' rounding
  alone in its ties, and the far term in whether the core is on a face, which is what brought the
  capsule's hit early: the Now item's fix leaves it the ties' alone too.
- #157's and #163's ties hold beyond the cases #163 tuned them on: 3D's suite, cut to a capsule's
  pairs with a box, a segment and a capsule, passes at 5000 times the cases. At 200 times, the
  way out of a turned box takes the cold path of ties in 0.69% of its calls, 37,684 of 5.4
  million, where 1 case in 300,000 needed it: 14% of them the ends of a segment level over a face,
  and the rest two of an end, a corner and an edge nearest at about one point. The sweep against a
  box takes its ties in 299 calls of 3.6 million, and #165's in 0.57%.
- The three sweeps share their method, not their code, and should: what they could share is
  small. The quadratic of a point entering a ball or a cylinder, four lanes at a time, `entries`,
  is the one piece alike in two, the box's corners' with one velocity and the segments' ends' with
  one for each lane: one could call the other with the velocity splatted, at five vector
  operations more a call. The polyhedron's goes eight lanes at a time as arrays, which LLVM keeps
  in vectors where four as arrays branched on each (#161). Each starts its search where the path
  enters a bound of its own, the box's widened slabs, the ball around the segment's middle and the
  polyhedron's faces' slabs, and weighs its ties by its own shape's span.
- 2D's capsule against a shape turned another way can take the same sweep once a game turns one:
  two segments in a plane are nearest at an end of one, so it is the ends' balls against the
  shape, and the shape's corners against the capsule's side, with no term for the sides. No game
  of the owner's turns a capsule in 2D, and it stays under Later.
- #163's and #165's inlining hold for `collides` and `penetrates`, each the best of two runs in
  turn with #163's: under `Transform3d`, a capsule's against a turned box take 115.5 and 114.0 ns,
  to #163's 115.4 and 113.4, against a segment 112.0 and 113.3, and two turned capsules' 107.9 and
  104.2, 1.05 and 1.06 times #163's, as #165 found. But #165's forced inlining of
  `segments_way_out` costs a capsule's `cast` against a turned box, whose pair never takes it,
  229.4 ns, to 194.5 on #163, where #165 had a capsule's other pairs within 0.98 to 1.02 of
  `main`'s time: not forced, it takes 194.4, and two turned capsules' `collides` 114.6 and a
  capsule's against a segment 115.9. Under Now. `move_and_slide` of a capsule on tiles, prisms and
  the ramp takes 0.97 to 1.05 times #163's time. Built at 0.7.24, that `cast` takes 194.8 ns
  forced and 194.4 not, where LLVM lays the binary out otherwise, and not forced, a capsule's
  `collides` and `penetrates` against a segment, and two turned capsules' `penetrates`, take 1.05
  times as long, each the best of two runs in turn: it stays forced.
- This server, a Zen 2 Threadripper PRO 3975WX, timed #157 to #165, and Later's 3D timings from
  #138 to #141 come from another machine: with the same loops, the formula's capsule–box `cast` at
  `Vec3` takes 38.5 ns here, to Later's 30.6, and the queries' ratios to the formula move by up to
  0.1 either way, ball–box `toi_and_exit` at `Vec3` 1.18, to 1.11, and `cast` under `Transform3d`
  0.96, to 1.05 (Benchmarks).
- From #156 to `main`, each loop moved where its pull request said: #161 and #163 none, and #165
  the casts of a capsule against a box, a segment and a capsule, ball–capsule `cast` at `Vec3` and
  a capsule's `toi` against a polyhedron, by registers and the stack. The other loops of
  `segments3d`, `enums3d` and `polyhedra3d` that call the sweeps and the way out are the same
  themselves. Four of `enums2d`'s casts through `Shape2d` at `Vec2` moved, by stack slots and a
  spill, though no code of 2D changed: #156's code built at 0.7.23, `main`'s version, has every
  2D loop `main` has (Benchmarks).
- Both suites pass whole at 1000 times the cases: 3D's 109 tests, 2D's 106. CI's test jobs take
  2.1 to 4.9 minutes on `main`.

## Reviews

- Every ten or so merged pull requests, and before a release that breaks the API, review: the
  public API (names, what each query answers, two ways to do one thing, what nothing uses),
  and what the pull requests since the last review chose, against what came of it
  (measurements that no longer hold, workarounds that stayed). Done lines and `git log` show
  when the last one was.
- A review is an item under Now, with a details file of what it is to look at. Its findings
  go into `BACKLOG.md`, and what it settles under Design. Put the next one in when it is due.
- A review runs both randomized suites whole at 1000 times the cases, which a pull request's 20
  times can't reach: `AUBURN_RANDOMIZED_SCALE=1000 cargo test --profile randomized
  --all-features -p auburn3d --test randomized`, and `-p auburn2d`. 3D's takes 7.5 minutes on 32
  threads, and 2D's 6.2. The tenth review's found 12 wrong casts of 3 million there, older
  than #146, that 100 times had missed.

## Decisions

- auburn is the collision code every game would otherwise write itself, from a bullet hell to
  a platformer: overlaps, the shortest way out, casts, and helpers such as `move_and_slide`,
  called from the game's own movement and physics. Performance comes first, and each use has
  the simplest API that does it (owner, 28 Nov 2026).
- It grows from the bottom up. A layer above, such as projectiles with a range and continuous
  collision, tilemap collision, or a 2D or 3D character controller, comes only once the layer
  below is right (owner, 28 Nov 2026).
- No broadphase and no world, for the foreseeable future (owner, 28 Nov 2026).
- The agent leads the project's design and maintenance; the owner tests it and answers
  questions (owner, 27 Nov 2026).
- Releases are up to the agent (owner, 27 Nov 2026). Merging a version bump releases it
  (`.github/workflows/release.yml`), so a bump goes in a pull request of its own.
