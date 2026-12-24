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

## Tests

- Tests that fail because of a known bug are `#[ignore = "backlog/<slug>.md, ..."]`, naming
  every backlog item that has to land first. When an item lands, grep the tests for its
  details file, run them with `--ignored`, and un-ignore what passes. In the randomized
  suites (`tests/randomized`), move the pairs that pass into the main test instead.
- The randomized suites draw the same cases on every run. Check them at 20 times the cases
  before un-ignoring anything:
  `AUBURN_RANDOMIZED_SCALE=20 cargo test --profile randomized --all-features -- --ignored`.
  The profile is release's with debug assertions on, which turns off the forced inlining
  below and checks auburn's `debug_assert`s: 2D's suite builds in 36 s at 1.5 GB, and 3D's in
  39 s at 1.4 GB (fifteenth review), where in release 2D's took about 11 minutes and 17 GB when
  it built in 86 s here (seventh review). They run as fast as in release, and give the same
  answers, since Rust doesn't let inlining change a float's result.
- A case the randomized suites found can pass by rounding alone. Before it becomes a regression
  test, run it with one shape's position nudged, 2000 times each by 0.01, 1 and 30 for a `huge`
  case, on the branch and on `main`, and set the test's threshold above the worst nudge, as
  3D's `a_round_deep_in_a_pill_near_its_core_goes_out_the_shortest_way` does: as drawn, that
  case passed on x86-64 and failed on macOS (#219), and 57% of its nudges were wrong on `main`.
- auburn forces inlining by `#[cfg_attr(not(debug_assertions), inline(always))]`, never
  `#[inline(always)]` alone. The randomized suites use each query for every pair under every
  transformation, and in an unoptimized build nothing folded away the arms a pair never takes,
  so each use carried them all: 2D's suite took 31 s and 10.8 GB to compile before capsules,
  and 107 s and 27 GB with them, more than CI's runners have. rustc leaves out the arms behind
  a hidden constant itself since #206, and the inlining hasn't been forced there again. Built
  as CI builds it, 2D's suite takes 10 s and 2.6 GB now, and 3D's 8 s and 1.6 GB (fifteenth
  review). The benchmarks' profile has no debug assertions, and their code is the same to the
  byte (#76).
- A function that is generic over the pair, or its support functions, is in a suite's build once for
  each pair under each transformation, and as CI builds it each copy is compiled whole, whether the
  pair ever runs it: the steps at a curve, a copy for every pair, of which few can curve, took 2D's
  suite from 2.8 GB to 5.0 (#185 to #189), until the pair's types said which (#207). So is it once
  for each closure it is handed, as a closure is a type of its own where it is written: a sweep's
  entry and exit each wrote out `|dir| self.support(dir)` for the ray cast, which was then in the
  build twice for each pair, with `Reached::hit` and what they call, an eighth of each suite, until
  both took one from `Sweep::supports` (#211). After a change to the casts through the support
  functions, or to the suites' own checks, `python3 tools/ir-lines.py auburn2d` lists the suite's
  functions by their lines of LLVM IR and their copies: put what grew in the pull request.
- The suites' checks are compiled once (#208): each takes a `check::Pair`, which draws it scenes
  with their types forgotten, a `dyn Overlaps` or a `dyn Casts`, and only those traits' methods
  are compiled for each pair. Generic over the pair, and the casts' over a closure for each
  test, they were a third of each suite. A trait for each kind of query, as every method of a
  trait is compiled for a pair, called or not: in one, every pair of the casts' checks had
  `collides` and `penetrates` too, both ways round. A change to the checks has to draw the same
  cases: print each `Outcome`'s counts in `Report::push`, before it and after, at 20 times the
  cases, and compare.

## Benchmarks

- `cargo bench -p auburn-benches` times the queries next to parry and the hand-written formula, and
  `move_and_slide` alone, in the groups [`benches/README.md`](benches/README.md) lists. For a change
  to a query's speed, or a move's, run the benchmarks it touches before and after it
  (`-- --save-baseline before`, then `-- --baseline before`) and put the numbers in the pull
  request.
- A change to GJK, EPA, the ray cast or the steps at a curve runs `own2d` and `own3d`, a game's
  own shapes, which no other benchmark's pairs take all of: untimed, the steps at a curve took a
  game's own ball's `cast` in 3D from 1.1 to 1.7 times parry's time to 11 to 27 (#185 to #194).
- Run them on a quiet machine, `cat /proc/loadavg` first: another busy process inflates every time.
  Compare times taken on one machine, ratios to the formula too, as both move from one machine to
  another (eleventh review). The server is a Zen 2, `llvm-mca -mcpu=znver2`.
- Times of a few nanoseconds move by up to one when unrelated code changes, the formula's too, as
  the code lands elsewhere in the benchmark: rerun before reading a change that small, and diff the
  loop's assembly with the baseline's. If it is the same, the change is where it landed: built with
  every function aligned to 64 bytes, by `-C llvm-args=-align-all-functions=6`, both take the same
  time (#165).
- A longer loop moves with where its code lands too, and aligning the functions doesn't settle
  it: two hulls held in a game's enum, 220 to 450 ns, took 5 to 7% longer in one build than in the
  next, whose functions for them were the same instruction for instruction, and their `cast` 4%
  longer in one of two builds that were the same with every function aligned (#206, #207). The
  loops a change never touched spread as wide, 0.96 to 1.05 over `polyhedra3d`'s. So before
  reading a change of that size, time a build beside it whose code for the loop is the same,
  and compare the functions in the binaries that were timed, not `diff-loops`' build: `objdump
  -d` from each symbol to the next, with the addresses left out.
- The pairs come in an order drawn as the loop goes, which never comes round again (`Order` in
  `benches/common.rs`), so that a branch on them costs what it would in a game: taken in turn, the
  branch predictor learned which pairs hit (#70, #71). So a query slower than the formula branches
  where the formula doesn't: count the conditional jumps in their loops. Times taken before #70, as
  in some of the code's comments, had the pairs in turn.
- A query that the loop calls out of line hands its answer back through memory, and a load wider
  than the callee's stores, as `black_box` makes for an `Option`, stalls for about 5 ns. So the
  benchmarks' closures and wrappers, and the formulas, are `#[inline(always)]`
  (`benches/common.rs`), so that only auburn and parry decide what of theirs is inlined: keep new
  ones so. A formula goes in as `formula!(f)`, a closure, as a function goes through the shim that
  makes it a `Fn`, which LLVM left out of line; and within a formula, a helper takes no closure or
  `fn`, which it called out of line too, but a loop of its own for each (#138).
  `rg 'callq.*formula'` in the loops' assembly finds any that are called.
- After a change to the basic pairs' code, `python3 benches/diff-loops.py` lists the benchmark loops
  it moved, against `main` or another commit, and how ([`benches/README.md`](benches/README.md)):
  put what it says in the pull request, and time the loops it moved before keeping code to hold
  them where they were: #177 kept a wrapper that does nothing, as without it ten of the basic
  pairs' loops moved, and moved, two of them took 0.39 times as long (twelfth review). The other
  pairs' code never reaches those loops (the pairs by their shapes' types, under Design), nor does
  the other benchmarks' code, as each is a binary of its own: rustc splits a crate into units of
  code generation by their sizes, and what LLVM makes of a loop depends on which of its callees
  share its unit. So a change to the code they share, `common.rs` and `pairs2d.rs`, still moves
  them (#85), and so does the crates' version, which goes into every symbol's hash: diff a change
  against its parent, not across a release's bump (eleventh review).
- The script's build emits assembly, and can differ from the binary the benchmark runs (#123):
  where a loop times otherwise than its diff says, look for its calls in `objdump -d` of the binary,
  whose path `cargo bench --no-run` prints, `target/release/build/auburn-benches/<hash>/out/` as
  cargo 1.100 lays it out.
- To see why a query is slower than the formula, read the loop that times it: the script writes
  each one to `target/loops/head/<id>.s`, by benchmark id, followed by the functions it calls, and
  `llvm-mca` on its body estimates its cycles. A call left in it hides which pair it is, so every
  other pair's code stays. Each loop is a `Bencher::iter`, which LLVM merges with any other that is
  the same to the byte, as parry's of a pair at `Vec2` and under `Transform2d`: the script finds
  each benchmark's from its pair's `queries`, through the calls and vtables.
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
- Where the machine won't go quiet, take turns: for each pair, `main`'s binary and the branch's
  one after the other, two or three rounds at `--warm-up-time 0.5 --measurement-time 2`, and
  compare each one's best, by its ratio to the formula in the same run. At loads of 2 to 83 that
  gave what a quiet run did, to about 1 ns (#141). The load average lags a burst, so time again
  anything that moved by more than 5%.
- The benchmarks' pairs start within 3 of each other along each axis, so what a change costs the
  pairs that are far apart, and miss, doesn't show: time those too, with the 3.0 in `pairs2d.rs` and
  `pairs3d.rs` at 12 and 40 in a scratch copy, for `main` and the branch alike (#227).
- To learn whether a rare path runs on the benchmarks' pairs, put an `eprintln!` in it for a
  moment and run the benchmark with `--test`: its check against parry goes over all 1024 pairs
  (#146).
- To time `main` beside a branch, give a worktree of `main` a target dir of its own: cargo hashes a
  workspace's crates by their path within it, and took the build of one checkout as fresh for the
  other's, so that both runs timed `main`.

## Design

The rules each change leaves the next: what to keep, and what not to try again, with why in a
clause. How each method works is in its module's docs, and the numbers behind a rule in the pull
request it names. A pull request that chooses something adds a few lines here, under the heading
it belongs to, or changes a note, and keeps what it measured in its own description.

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
- A function that isn't generic is inlined into a game's crate, where the queries are
  monomorphized, only if it is `#[inline]` (#123).
- LLVM inlines a function of one caller, which can move the code beside it, and leaves one of two
  callers a call: keep the first out of line where it did (#177), and force the second where it is
  the hot path (#165, #168).
- Whether a vector is zero, or lies along an axis, is one comparison or a bitmask: `==` on a vector,
  or `|` of comparisons, is a branch for each component (#87, #88, #139).
- Four lanes go as glam's `Vec4`s, by its selects, as arrays of four were a branch each (#161).
  Arrays of eight stay vectors (#134).
- Take a closure by reference: as an `impl FnMut` handed on, LLVM called it out of line in the
  benchmark's binary, where diff-loops' build had it inlined (#123).

The pairs by their shapes' types (#82):

- Each query takes the basic pairs by a path of their own, picked by an `if` on `Shape::BASIC`, a
  hidden constant, whose other arm is left out once the query is monomorphized: so the basic
  pairs' code has none of the other pairs', and only their own code moves their loops. On
  booleans, as a `match` on an enum constant keeps every arm on stable 1.100.
- Every `if` on a hidden constant is on an inline `const`, as `if const { S::BASIC.0 }` (#206):
  rustc leaves the other arm out itself, as it monomorphizes, only of that, or of an `if` on a
  `bool` constant of a type parameter as it is. Of an `if` on a constant's field, as
  `S::BASIC.0`, or on a `const fn`'s call outside a `const`, it compiles both arms, and LLVM
  leaves one out only where it optimizes: as CI builds the randomized suites, each pair's code
  held the arms it never takes, and every function they call.
- Any other pair goes by `primitive`, and hands the basic pairs to the same `basic_*` functions.
- `Shape` isn't dyn compatible, as no trait with a constant is: a game with shapes of several kinds
  makes an enum of them.

Transformations that never turn, by type (#83, #84):

- `TURNS` says a transformation never turns, and `Shape::BOX` that a shape can be a box. Each query
  takes two boxes turned different ways first, by `turned_boxes`, after an `if` on both in an
  inline `const`, in the query itself: in `turned_boxes`, its call stayed in the other pairs' loops.
  A wrong constant fails a `debug_assert` in `Form::of`. 2D's take the boxes from the forms they
  have found, by `turned_boxes::of`, as a polygon's form under a turn collects its vertices.
- 3D's contact point of two turned boxes stays a call, and their `collides` `#[inline]`: forced, it
  made ball–box `collides` store its forms and read them back.

The pairs held in an enum (#94, #115, #200, #204):

- Each query hands two points, balls or boxes that an enum hands out by `primitive` to itself
  first, as colliders of their own types, by `by_types!`, behind an `if` in an inline `const`
  (`by_type::may_be`): through the other pairs' path, they took up to 14 times as long.
- The other pairs of those shapes go to copies out of line, `collides_others`, `penetrates_others`,
  `toi_others` and its kin, so that the basic pairs' loops don't hold every pair's code.
  `collides_others` inlined for those shapes alone moved ten of the basic pairs' loops.
- In 2D, every pair of which either shape can be any, by `by_type::either_can_be_any`, goes there,
  and the copy hands each built-in shape to its own types' path, by `by_own_types!`: by their
  forms, a segment's or a capsule's pairs held in `Shape2d`s took up to 4.1 times their own types'
  time in the casts, and 10 in `penetrates`, and a polygon's held in a game's enum up to 1.4
  under a `Transform2d`, as the copy found its form twice. A `Shape2d` holds no polygon, and LLVM
  leaves its arm out of a `Shape2d`'s copies. The casts take a box and a segment along an axis
  first, inline: through the call, `toi_and_exit` took 1.7 times as long.
- There, `Form::upright_boxes` finds no polygon's form, as a polygon's under a turn collects its
  vertices, which the copy then collects again. It asks whether the shape is a polygon, not
  whether it is a box: asked so, a `Shape2d`'s point–box `cast` under a `Transform2d` took 1.04
  times as long, with 137 more spills in the loop.
- A type can be any shape, by `by_type::can_be_any`, where it keeps both `BOX` and `SEGMENT`:
  each built-in shape's type gives up one, and has to, as `by_own_type!` would hand one that kept
  both to itself for ever. So a new hidden constant needn't join the test, in 3D either, where a
  `Shape3d` can't be a polyhedron (fourteenth review).
- 3D calls each basic pair's cast out of line, by `toi_of_types` and its kin: inlined, the nine
  were one loop, which copied `vel` to the stack and read it back across the stores.

### The casts

The casts (#49):

- Every cast looks forward, from now on: `toi`, `cast` for how the shapes touch, and `toi_and_exit`
  for whether the moving shape gets through. A game that wants the past casts from where the shape
  was, so there are no casts over all of time.
- A query has a name a reader can say: `toi` is the field's own term, `toiae` was not.

Casts from far away (#162, #168, #174, #227):

- A cast's times are good only to a rounding of how far it came, so one that picks among slabs or
  crossings by when the path enters them picks by rounding near a tie. So each sweep starts its
  search where the path enters a bound of its own near the shapes, and its tolerances are roundings
  of the shapes' sizes, not of how far it starts: #162's term for that took a capsule 0.18 above a
  face as on it, from 1e5 away. The support functions' `Sweep` takes its times from the middle of
  the set's slab across the path, with no term for the support points' own rounding, as the ray
  cast stops on the hull of the points it found: a game's own ball and capsule, curved through
  their support functions, come from far away within the `far` tests' slack in 2D, and in 3D miss
  it only by their size, from 10 away, as a sliver's normal goes (twelfth review).
- 2D's two segments take all four crossings from the same two numbers, `dir × offset` and
  `dir · offset`, each rounded once: from each end, a path near a corner passed both sides or none.
- The separating axis tests take a far cast's contact again from nearby, by 3D's `from_nearby` and
  2D's `hit_from_far`, cold and out of line: 3D's of boxes, segments and polyhedra, and 2D's of
  polygons, turned boxes and two segments, once the path to the entry is more than 4 times the
  shapes' size, `FAR`, find the normal and the point by the same test from where `a` is their
  size short of it. The entry's slab is picked by a rounding of the path among those entered at
  once, and the features that face each other are found within 1e-5 of the shapes' size, a
  rounding of a path 84 sizes long: not by a wider tolerance, as above. The time stays the far
  test's, so that the three casts agree to the bit and `toi` does no more, and a point, which
  touches where it is, takes none of it. At 16 sizes, a segment 7 from a box's edge was 3e-3 off
  it on a quarter of its nudges.
- No benchmark's pair takes `hit_from_far`, 2D's, yet where it was called moved the casts by up to
  1.2 times (#227). It returns the whole hit, as a contact handed back to a hit already made was the
  slowest. It takes the colliders by value, and `hit_by_forms` drops the forms before it: a `Form`
  can own a polygon's vertices, so one held across a call that can unwind stays in memory on every
  pass, for its landing pad. `drop_glue` in a loop's assembly shows it. A point's pairs have none of
  it, by `can_have_corners`.
- Ask whether shapes are far apart only once they touch: asked first, two turned boxes 40 apart took
  1.7 times as long to miss, and a game with no broad phase casts against many such. Those two then
  go by the distance between them, the path's to within their size: by the path, their `cast` took
  1.07 times as long near each other, and by the distance, 1.01.
- The suites' `far` tests cast `a` through `b`'s middle from 10 to 1e5 away, every pair, and hold
  each to one slack, 8 roundings of how far it came and 2e-5 of the shapes' reach, by the truth's
  depth, not the time along a normal. A path no deeper than twice the slack is too close to call.
  They hold `cast`'s contact where neither shape is rounded, its point to the slack over the
  cosine of the path's angle to the normal: the time is good to the slack across the face it
  meets, so `a` is where it says only to that along the path.

The ray cast and the casts through the support functions (#154, #177, #183):

- A step of the GJK ray cast that finds a new support point looks for the nearest part only among
  the faces with that point as a corner, and the inside of a triangle, never the face across from
  it, by GJK's own rule: rounding took it back there, and boxes parted 0.06 late. `settle`, the GJK
  distance, keeps that face, where it stops with the better answer (tenth review).
- A face's normal is taken at the corner across from its longest edge, by `face_normal`, so that
  it crosses the shortest: GJK's support points pile up near the touch, and on a capsule's side
  come from both of its ends, so the simplex has slivers, whose normal across their two long edges
  put the ray's point on the wrong side of a face, and a cast 1.1e-4 early from 10 away (#183).
- Each cast takes one ray, for the entry, forward from where the path enters the set's slab, or
  from now. Only `cast` works out the normal and the point from where it reached the set, and only
  `toi_and_exit` and the way out the exit. The three take the same entry, so their times agree to
  the bit.
- 3D's `grown_cores_hit`, `span_by_cores` and `toi_of_cores` stay out of line: inlined, they moved
  the sweeps beside them. 2D's `toi_and_exit` hands the span on as it is, from now on, with no
  cut: #177 kept `from_span::toi_and_exit` around it to hold ten of the basic pairs' loops where
  they were, and moved, point–box's and box–box's take 0.39 times as long at `Vec2`, their answer
  picked by a `cmov` where it was a branch on whether the path hits (#181).
- The entry and the exit share one copy of `first_along` and of `Reached::hit`, which LLVM calls
  out of line, where it inlined a copy of each into each: the casts take what they took, as
  `reach_entry` and `reach_exit` were a call each with the ray cast inlined (#211).

Contacts at a curve through the support functions (#185, #187, #189, thirteenth review, #192):

- A core that can be curved, a game's own shape or a ball or a capsule under an uneven scale, has
  `Radii::curved`, by `Form::can_curve`, and a polytope's cast takes none of what follows. A
  normal found by distances, GJK's, EPA's or the last separating plane's, is good at a curve only
  to the square root of a rounding over its radius: so `Reached::hit`, for every ray cast, brings
  it to where the support points hold the ray's point by `Simplex::align`, and where the shapes
  overlap now, moving or not, `out_along` brings the way out to where the normal where `a` leaves
  is the way out, each by Newton's method, as their docs say.
- A few support points come first, by `Simplex::quick`: where the set at the ray's point is a
  face, an edge or a point of a curve, as a game's own ball's or box's is nearly everywhere,
  they give the normal and the point, and `align`, `face`, `by_shapes` and `refresh` are for
  where it finds none, as where a curve meets a face. It keeps a normal only once its face holds
  the cores' point within a rounding and 1e-5 of the set's size, with 1e-5 rad left to turn by
  how far the miss came for its last step: not by the probes' rate, which a probe across a
  face's end takes for too high.
- The way out of shapes that overlap is the same question with the origin for the ray's point,
  as the set's face along the shortest way out holds the point straight out from the origin. So
  `out_along` asks `quick`, then `align`, and only then moves the way out by Newton's method on
  the turn, each try a ray cast and a contact. `align`'s answer is kept only where the set's
  normal where `a` leaves along it, by a ray cast, is the way out: `align` is for a normal that
  is nearly right, and from EPA's, 0.13 rad off where two capsules are deep in each other, its
  step went past an edge's normals and it stopped where it started. Kept as it was, 50 casts
  of 3 million were wrong at 200 times the cases.
- Deep in a set that is nearly a ball about the origin, every way out is nearly as short: EPA
  stops on any, and Newton's method on the turn has no slope to go by. So before `align`,
  `out_along` takes the way out down how far the set reaches, by `Simplex::lower`, a search by
  the support points alone along the way the reach falls fastest, and asks `quick` again where
  it stops; and first of all, the other way round where the set reaches less far that way,
  which the sweep has for nothing, as the reach is level on the far side too, and on the
  further face of a flat set, as two capsules', where `quick` kept it. Each part of `lower` is
  there for a case: its way squared to the way out again at unit length, as the miss rounds by
  the reach, which read as the reach rising; along a crease, the edge's ends found again tilted
  along it, as `toward`'s are the radius times its tilt off; and the tilt by its half angle's
  tangent, four times as far at a time, so that one search comes round from the far side.
  Looking either way where the face holds the point found nothing the other way's reach doesn't.
- 3D's EPA takes 128 steps, not 64, for a cast's way out of shapes that can be curved, by
  `way_out`: where a ball of a game's own is about a box's or a polyhedron's middle, the steps
  above go down to the nearest face's normal from where EPA stops, and stay, so only EPA tells
  apart two faces that are nearly as near. `penetrates`, held to 1% of the depth, keeps 64:
  ordinary overlaps of two balls come within EPA's tolerance at about 64, and take longer with
  more. 2D's 64 around a circle are right to 1e-6, and its EPA is as it was. More steps are no
  rule for the cases left at 1000 times the cases (Later): each doubling costs four times the
  scan for the closest face, and a binary heap for that face, the removed ones left in it, is
  no way round: with one, `own3d`'s `cast` took 1.08 to 1.19 times as long and `penetrates`
  1.20 to 1.33 (fifteenth review).
- The suites' `deep` tests put a `Round`'s or a `Pill`'s middle within 2% of the shapes' reach
  of the other's, against every shape, and hold `cast`'s contact to the casts' slack: the other
  checks draw few this deep, and passed one by rounding at 1000 times the cases, whose nudges
  a regression test holds. 2D's pass without `lower`, at 1000 times the cases too.
- Only a cast's hit from outside and the way out's first try take `quick`, by `Reached::touch`
  and from the origin. Each try of Newton's method on the turn keeps the steps alone,
  `Reached::hit`, so that where `quick` and `align` find nothing, the way out is the one it was,
  to the bit: with `quick`'s normals there, 2 of the suites' casts were wrong at 1000 times the
  cases that are right with the steps', and none at 200. Both by rounding: the method is at its
  limit near the middle of a set that is nearly a ball, where the turn changes by the tilt times
  the distance to the middle over the radius, 2e-3 of it where a ball's center was 96 from a
  capsule's core, 51,610 deep, and nudged by 0.01, that case was wrong either way (#219), until
  the way out went down the reach before that method starts. Since then the suites answer the
  same with `quick` in the tries, at 1000 times the cases, and the ways out turn as little from
  the shortest: the rule stays until a check holds that turn (fifteenth review).
- A cast works out its entry's contact only once it is ahead, by `Sweep::enter` and
  `Sweep::touch`: where the shapes overlap now, it takes the way out's, and the entry's was
  thrown away. `Entry` has none of the sweep's types, so that what handles it is in a build
  once, not for each pair.
- The steps are in a pair's code only where its types say that a core can curve, by
  `Cores::CAN_CURVE` (#207): a shape that can be a game's own, by `Shape::OWN`, or one that can
  be a ball or a capsule, by `CURVED`, under a transformation that can stretch it, by `STRETCHES`,
  as bevy's `Transform` and a game's own can. The casts hand the pair's types on as a tuple,
  `support_hit::<(S1, S2, T1, T2), _, _>`, as on stable a constant reaches `Reached::hit` only as
  a constant of a type parameter. `out_along`'s `if` on `C::CAN_CURVE && radii.curved` leaves
  `lower` and the loop around `quick` out of the other pairs too, as rustc drops the arm behind
  an `&&` that such a constant starts (fifteenth review). Each step is generic over the support
  functions, so a build has a copy for each pair under each pair of transformations, which few
  can run: built as CI builds the suites, a fifth of 2D's and a quarter of 3D's. Not tried: one
  copy for every pair, out of line, with the support functions as `&dyn Fn`, a call for each
  support point of a game's own shape.
- `align` tells a curve from a face by the support point tilted 1e-2 rad and a quarter of that,
  either way, and each of its tests is there for a case: the near probes, as a parallelogram's
  face jumps as far either way, so symmetry alone missed it; a jump ahead is past a face's end
  only with the ray's point behind the support point, as a face's corners tie along its normal;
  a jump back four times as far or more crosses a face to the curve past its far end, by
  Newton's step on that curve before the jump is taken for a flat way, which alone left the
  normal on the face from far away, and in 3D, onto the face, whatever the probe ahead does past
  the near one, as a `Pill`'s normal on its rounding beside the face it touched jumped across
  another face past it, and stayed, 2.5e-3 rad off; where the probe back jumps but not yet at
  Newton's step on the curve ahead, that step, as the ray's point is on the curve short of the
  face; and a step on the curve past a face's end goes no further than the probe, or the normal
  turned along `vel`.
- Newton's method on the support points measures the miss from the cores' point, not the ray's,
  which is the radius above it, as a normal tilted along a flat way then missed by the radius
  times the tilt and drifted along it. It finds the simplex's points again each tilted away from
  their middle, by `fresh`: tilted away from the ray's point, two points nearly below it came
  back at one end of a capsule's side. 3D's then go toward the cores' point by `toward`, GJK in
  the face's plane with the normal tilted 1e-4 rad toward it, so that the miss is the set's face's,
  not that of the part of it the points span: by those alone, a face missed by 8750 where its
  edge, past which a huge `Round` touched, was 17 away. Where the face holds the point within a
  rounding, there is no miss, and none is taken out along a flat way, as where the face holds the
  point there is none along one: taken out, a way the support point jumped across a face, 39°
  from the edge a `Round` touched past, left the miss along that edge, from far away.
- The point is where the face holds the cores' point below the ray's: by `Simplex::face`, which
  3D takes only where `align` stopped on a flat way, found twice or where the normal stays,
  tilted along it and across it at once so that no corner ties with the next, and then toward
  the point, as four tilts found two corners of a pentagon; then `by_shapes`; then `refresh`,
  whose points go toward the point too in 3D. `face` and `by_shapes` are kept only if
  they hold that point as well, within a rounding and `Radii::rounding`, as a game's own support
  function rounds in world space, and `refresh` within a rounding and the tilt times the set's
  size. Compare distances, not their squares, which a radius turns into the radius times them.
- `by_shapes` takes a shape's own point only where its face along the normal is one point: its
  support point, tilted a sixteenth of the probe and a quarter either way, moves four times as far
  for four times the tilt, or not at all, each within the slack. Without the test, a box's corner
  held the ray's point 1e-4 better than a `Round`'s own point on its face, from far away.
- Tried and worse, at 1000 times the cases: taking a shape's own point, the cores' point and `a`'s
  together, wherever only its face is one point, as the other's points from GJK need not span the
  touch, since the point is then off by the radius times the normal's error, 1e-2 rad from far
  away, where GJK's points of a face are exact; and where 3D's `align` takes the set as flat both
  ways but the face misses the cores' point, aligning again from the normal tilted toward it, as
  at an edge it found the same flat way twice and pulled a right normal onto the face beside.
  3D's own pairs' casts got 78 wrong, where `main` gets 19.
- `refresh` tilts by 1e-4, and 4e-4, no further: a curve's points are the radius times the tilt
  apart, and the wider slack kept faces collapsed onto one corner. 3D's `on_triangle` takes the
  inside's point only where it is nearer than the edges', as a sliver's plane is a rounding's.
- 3D's `out_along` steps across the way out both ways at once, as a secant along one line went
  out to a capsule's end, and 2D's along its one way across. Where Newton's step goes nowhere, as
  where 3D's determinant isn't positive, or takes `a` out no sooner, the step is the turn itself,
  not doubled: #189 doubled it while the set reached less far, as along a flat way the turn is
  the depth over the radius whatever the way out, which changed no answer at 1000 times the
  cases once the way out was the one along which the set reaches least (#192), though near a
  set's middle it had kept the method going: without it, 57% of one case's nudges were past the
  slack, where 3.6% were (#213), and put back, 180 of the `deep` tests' cases at 20 times were,
  where 270 were, and none are by `lower`. 3D takes 10 steps, where 6 stopped short, which
  since `lower` they no longer do (fifteenth review). Its normal is the way out, not the normal
  where `a` leaves, as the suites look for the point along it.
- `out_along` stops once the normal where `a` leaves turns from the way out by 1e-4 rad at
  most, a tenth of the suites' slack: at a few roundings of a unit vector, which the normal's own
  rounding seldom let it reach, it ended on a step that found nothing better, and two of a
  game's own balls took 43 tries of a way out, each a ray cast and `align`, where they took 11,
  and take none since `quick` finds it. Against two balls' exact way out, the normals are as
  far off either way, 1.3e-4 rad at the median and 2e-3 at most, where the centers nearly meet:
  the turn changes by the distance between them over the radius. The suites pass at 1e-3 at 100
  times the cases, and fail at 1e-2.
- 2D keeps `refresh`'s second tilt and `align`'s bisection of a side's normal, though only 3D's
  suite still needs them (fourteenth review), and has `lower`, which its suite passes without:
  the two crates take one method, which a change to either reads once, and 2D's bisection came
  for a `Pill`'s side of its own, from far away.
- The shortest way out is the one along which the set reaches least, by its support, exact to a
  rounding, and within a rounding, the one whose normal turns less. By where `a` leaves, good only
  to the ray cast's tolerance of the set's length, exits 3e-5 sooner by it swung a `Pill`'s way
  out back and forth; and past the normals of a capsule's rounded edge, where `a` still leaves on
  the curve and only the reach grows, a way out went 3.4e-3 rad past them, 1e-9 later.
- Tried and worse: finding a face again by each point tilted toward its own support direction, or
  toward where it lies, alone, as every tilt on a capsule's side picked the same end; and stopping
  `align` once the miss is within the slack, as from far away its steps below that still mattered.

Ties (#159, #161, #163, #165, eleventh review):

- Where rounding puts a touch, or a way out, within a tolerance of another, a sweep takes whichever
  normal has the shapes the further apart, by `furthest_apart`: only the right one reaches their
  distance, so a wider tolerance can't make the answer worse. A rounding of the square of a distance
  is the distance times the shapes' size.
- The three sweeps, a polyhedron's, a box's and two segments', share their method, not their code,
  as what they could share is small.

Contact points where the facing features miss (#146, #148):

- Rounding can take an axis only nearly that of the touch, and the facing features then miss each
  other by a rounding over an edge's slope. So the point is where they overlap, or a corner only
  where the other holds it, and otherwise from GJK's nearest points, out of line and cold: `b`'s in
  3D, where `b` is the polyhedron, and their middle in 2D, as `b` can be a capsule's core.

### Boxes and segments

Two turned boxes (#67, #72, #84):

- 3D's take the separating axis test in `b`'s frame, where the cross products of its edges with
  `a`'s are exact, each span along the axis as computed, with no padding: padded, as usual, two
  nearly parallel edges' slab widens by the padding over the sine of their angle, and hits early.
- 2D's take the formula of a point and a box that doesn't turn, twice, inlined, all of it: out of
  line, `collides` took four times as long. Polygons keep the polygons' test.

Segments and rays (#74, #86):

- A ray is a point's cast, as `cast`'s docs say: a `Ray` type would be a second way to call it.
- A segment is its two ends in its own frame, so a level's walls go at `Vec2::ZERO`.
- In 2D, a point or a segment moving against a segment goes by where their lines cross: the
  polygons' test took that moment across two flat slabs, and a ray missed a wall. A point's answer
  is picked by a select. Along the segment's line, it takes the polygons' test, out of line and
  cold, handed the point and the segment's vector, not the forms, and answers no `None` that would
  tell the query the pair has no formula: then LLVM kept the support functions' cast in the loop.
- A point is on a segment by `Segment::holds`, which `collides`, `penetrates` and the casts at rest
  take. `penetrates` of the other pairs takes `shortest_move`, with no normal, which kept it from
  inlining under a `Transform2d`.
- Only two segments' crossing inlines its touch, by a copy of `from_span`: everywhere, it moved
  thirteen other loops.

Segments in 3D (#75):

- A segment has no width, so a point or a segment touches one only where it is on it, as computed,
  with no tolerance. Its pairs are out of line, in `interactions/segments.rs`, and a cast at rest
  takes `collides`' answer, so that the two agree.
- The separating axis test's helpers put `a` and `b` in `b`'s frame themselves, after `vel`: by the
  caller, LLVM ordered the span out of line otherwise.

A box or a ball against a segment along an axis (#87, #88):

- A box that doesn't turn and a segment along an axis are two boxes turned the same way, by the
  basic pairs' formulas. Each query takes them first, by `upright_boxes`, after an `if` in an
  inline `const` on `Shape::BOX` and `Shape::SEGMENT`: in the shared matches, the test made 2D
  ball–capsule `cast` three times the size. It finds the box's form first, and the segment's only
  if the box doesn't turn, as both first slowed the turned pairs.
- A box and a segment that aren't go to a copy out of line that takes the colliders: inlined, the
  polygons' test's forms were stored on every pass.
- Whether a segment lies along an axis is one comparison, by `upright_extent`, as a level's
  segments split about evenly between x and y.
- A 2D segment's box merges with the other before the formula, as LLVM doesn't thread a float
  comparison through the merge. Only `collides` takes a copy of the formula for each, by
  `Segment::by_box`, and `as_box` takes the same box. Forced inline, `collides` moved eight of the
  basic pairs' loops.

### Capsules

Capsules (#76, #77):

- A capsule is a box of no width along its segment, rounded by its radius, so its pairs with a
  point, a ball, a box, a segment or a capsule turned the same way are a point against a rounded
  box, a `RoundedPair`, by the formula of a ball against a box.
- In 3D, a segment along none of its frame's axes is a box turned by a quaternion of its own: glam's
  `from_rotation_arc` takes a turn within 7e-4 rad of none as none.
- Where two segments nearly cross, the way out is the part of the short vector between them square
  on to both, or to the one whose inside the nearest point is in: otherwise `a.penetrates(b)` and
  `b.penetrates(a)` disagreed.
- The casts at rest take `collides`' answer, so that the two agree. The pairs without a formula go
  out of line, to the `*_by_cores`, which take the colliders.

A capsule's casts, inlined (#139, #141, #152):

- Each cast takes a capsule's pairs after the basic pairs, a `RoundedPair` inlined with the forms it
  has found, and any other pair out of line. 2D's does so only where the shapes' types can be a
  capsule, by `can_have_capsule`, and a `Shape2d`'s or a game's own only out of line, as above:
  inline in their casts, whose loops held every pair's code, it slowed the basic pairs.
- 3D's `rounded_edges_touch` and `rounded_edges_exit` are inlined, as the formula has them.
- The test of whether the path starts in the rounded box, which the formula doesn't have, stays: a
  third of the pairs start there, and went on to the edges without it.
- 2D's `hit` keeps its path through support functions written out: as a function, it moved three
  of the basic pairs' loops. 2D's `collides` and `penetrates` stay in the matches: taken first, or
  forced inline, they took as long, and forced all the way, moved ten.
- 2D's `Form::of` tests whether a capsule is one point by `==` on its vector, a branch for each
  component: by one bitmask with whether it lies along an axis, as 3D does, two capsules' `toi`
  took 1.10 times as long (#152).
- A `RoundedPair` whose box has width along one axis alone takes a capsule's own formula, with that
  axis's part picked by `Vec3::select`, as an index goes through memory unless it is a constant.
  Each arm of `RoundedPair`'s match says whether it is one, and only two capsules turned the same
  way test the box: a capsule against a segment never takes it, as a branch on whether a level's
  segment lies along it would split them by chance.

A 3D capsule against a box, a segment or a capsule turned another way (#157, #161, #163, #165):

- The casts sweep the capsule's segment (`interactions/turned_capsules.rs`,
  `interactions/rounded_segments.rs`), each touch worked out only where it holds, so the first is
  when they touch, by a select, with no tolerance. Against a segment, their cross product is in
  `f64`, as in `f32` its direction is good only to a rounding over the sine of their angle.
- The test that leaves out most paths, the box's widened slabs or the ball around `b`'s middle, is
  inlined into the casts' functions of the colliders, and the rest is one call: called apart, the
  steps went from one to the next through memory. So is the test of the box's faces in the way out,
  by `Turned::way_out`, where the forms are in registers: behind `capsules::way_out`, it read the
  capsule back through memory.
- At rest, a cast takes `collides`' way out, and `b`'s point nearest the segment as it is: by the
  features facing along the normal, a box's edge was taken for its corner, 1.27 outside.
- A move takes the sweeps out of line, in `grown_support_hit`, after an `if` on
  `turned_capsules::can_be_pair` and `rounded_segments::can_be_pair`, as each cast does in
  `toi_by_cores` and its kin. Its start branches to the formula for a turned box, which a move on
  upright tiles never takes: the capsule's segment taken through every box's rotation, with no
  branch, slowed the move on 16 tiles (#163).
- `segments_way_out` is forced inline, as with two callers LLVM left it a call: not forced, a
  capsule's `collides` and `penetrates` against a segment took 1.05 times as long (#170).

### Polyhedra

`Poly3d` (#117, #171):

- It is the hull of its points, in any order, as a mesh's are: its vertices are private, behind
  `vertices()`, and it is always convex.
- The hull is found on the points snapped to a grid of integers, by exact orientations in `i128`,
  so that its faces always close: by floats, it panicked. A point within 16 ulps of the hull of the
  others, the ray cast's tolerance, isn't a vertex, each checked against its neighbors' hull one at
  a time: at 8 ulps, a turned grid kept its edges' points.
- `Features::of` compares directions while there are at most 64, `FEW`, and hashes past that: for
  the few dozen faces of most of a game's polyhedra, a hash costs more than it saves, and any limit
  from 16 to 128 takes as long (twelfth review).
- `Shape3d` has no polyhedron, as `Shape2d` has no polygon: its vertices are an `Arc`. 3D has no
  `regular`, as there are only five regular polyhedra.

A polyhedron's separating axis test (#121, #123):

- It takes a pair only up to 256 pairs of edge directions, `MAX_EDGE_PAIRS`, one limit for every
  query, so that a cast at rest takes the same test as `collides`, and the two agree, though
  `collides` loses where the casts gain most (seventh review).
- It is out of line, after an `if` on `Shape::POLYHEDRON`. Its contact point orders corners by a
  measure that costs a division, not `atan2`.
- A ball or a capsule takes the test of its core, the polyhedron's faces first and a segment's
  crossings with the edges only if every face's slab holds it, and GJK's distance where the core is
  outside: through EPA, `penetrates` was off by 2.4e-3 of the shapes' size. `collides`,
  `penetrates` and the casts at rest take the same steps, so that they agree. Tried and no faster:
  a support function 8 vertices at a time, GJK before the edges, or stopping it past the radius.
- They go by an enum of their own, `Rounded`, an inlined match on the forms: in `Pair`, LLVM built a
  box's forms in pieces before its `penetrates` called the test.

A ball's and a capsule's casts against a polyhedron (#134, #159, #168):

- Each cast sweeps the core across the faces' slabs widened by the radius, and then the edges and
  corners, 8 at a time, with no branch, the first by a select: with a branch each, a ball against a
  ramp took 0.5 µs more.
- Where the core, moved back across the face it crosses, is within a rounding of its plane, `meets`
  moves it onto the plane, and finds whether it is over the face by the other slabs as they are:
  widened by the rounding, a nearly coplanar face's or a sliver's slab let it past their edge.
  `meets` is inlined into its four calls: called, it read the core back through memory.
- Where it touches no face across the slab it crosses first, it tries the others it crosses within
  the tolerance, by `touches_across_tied`, only where the radius times the face's `bend`, one less
  the cosine of its angle to the plane nearest to parallel, is within the tolerance: on every
  path, the scan slowed a ball's casts.
- `touching` takes two sides as parallel where the gap between them changes by no more than a
  rounding along the longer.

### Bounding boxes and moves

A collider's bounding box (#96):

- `Collider::bounding_box` gives the least and greatest corners of the box along the world's axes,
  a tuple whose order its name gives: rustdoc finds it by `aabb`, which a reader can't say. It is
  for a game's own grid, as auburn has no broad phase.
- It is the box as computed, with no padding, which the randomized suites check to 16 ulps. Under
  a transformation that never turns, a box takes its half size: turned by the identity, it
  multiplies by 0, which rustc can't leave out.

`move_and_slide` (#56, #93):

- What a character touches is found by casting along `vel`, not by what is nearest: along a floor
  of tiles, the nearest part of the next tile can be its rounded corner.
- 3D's is 2D's, by the same skin and the same `Slide` and `SlideHit`. Where sliding along the last
  hit goes into one before, or back against the way the move set out (Quake's guard), it slides
  along their crease, and stops if that does too. 2D slides on up the second slope (#113): stopping
  there, a ball in a valley went side to side for ever.
- It slides along every hit, whatever its slant, with no mode that stops. A game steps up or stands
  on an edge by its own casts, from the hits' normals, as `tests/slide.rs` steps up a box. A
  parameter comes with a game that needs what that can't do.

A game's own moves, and the skin (#100):

- A walker's moves down onto the ground and up onto a step go by `move_and_collide`,
  `move_and_slide` stopped at its first hit, so that the skin stays auburn's and free to change: a
  `Collider::skin` would leave each game to work out how far short of a slanted hit to stop.
- It stops back along `vel`, not back past where it set out: stepped back along the normal, a move
  down onto an edge crept outwards. Touching already, it goes no nearer and doesn't move out.
- `move_and_slide` keeps `out_of` and `first_hit` written out: called there, LLVM made its copies
  larger or smaller, and 3D's random scenes took 7% longer (sixth review).

`move_and_slide` by the pairs' types (#131, #136):

- Each obstacle's cast, and the start's test, is inlined into the move's loop, which finds the
  moving shape's form first, so that LLVM knows the pair. Only the casts through support functions
  are out of line. A `RoundedPair` of grown shapes is built from the forms as they are, with the
  skin on its radius: growing the forms copied each tile's box through memory.
- A hit finds its point only once it is the move's first, by `hit_point`.
- A cast looks ahead as far as it takes, so a path down onto a floor comes beside the edges of the
  tiles ahead. So the move finds the hits beside edges after the rest, in `beside_edges_hit`, out of
  line, only where they come sooner than the first of the rest. Kept in a plain struct, or a variant
  of the hit, they slowed the loop back, and `#[cold]` changed nothing.
- Time a move by replaying its inputs, not by a test that does more: LLVM inlined the city
  wanderer's own search for the solids nearby into the move.

### The randomized suites and the build

The randomized suites' truth (#117, #126):

- Their polyhedra come from a pool for each kind of scene, and the truth finds a polyhedron's faces
  once, in its own frame: made and found for each scene, they took most of 3D's suite.
- They sample a game's own ball and capsule, `Round` and `Pill`, by their support functions alone,
  as `a` against every shape, the casts under fewer transformations than the other pairs, as the
  support functions' cast is the same for every pair: no other check sampled a curved shape with
  no radius to round by (#183).

What the suites don't hold (fifteenth review):

- A way out is held by its length: by how far the plane across its normal cuts into the shapes
  once `a` has moved out by the depth, which grows with the square of the normal's angle from
  the shortest way, so that 0.06 rad off is within the slack on a curve of radius 1. So "no
  answer changed", at any number of cases, is no leave to take out or keep a step that turns a
  normal: with no step of Newton's method on the turn, both suites answer as they do with it
  at 1000 times the cases, and 3% of the ways out of a game's own shapes are more than 3e-3 rad
  from the shortest, where 0.15% are. Until a check holds that angle, measure it for such a
  change, by a search from the way out for the least reach with the truth's support functions.
- Before a step goes or stays on what the suites answer, count the cases that take it, and ask
  which check would show what it does: the `far` tests hold a rounded shape's times from far
  away, not its contact, and no check draws an uneven scale (Later).

Neither glam nor bevy (#111):

- A crate built with neither fails by one `compile_error!`, by `with_vectors!` in `lib.rs`, which
  `features.yml` checks. glam is `dep:glam`, so `feature = "default"` stands for it: a `glam`
  feature would be a second way to say the default features.
- The crates declare no `rust-version`: forge's MSRV job would test the workspace with
  `--all-features`, which bevy holds at 1.94 (sixth review).

### The API

The first review (#57):

- A query is a method of `Collider`, with no trait of its own: traits were a second way to call
  it. A trait can come back if a query against something other than a collider needs one.
- Only what a game calls is public: GJK, EPA and the ray cast are free to change. A game's own
  shape implements `Shape`, which asks for its support function and nothing else.
- One name for one thing, the same in 2D and 3D, as a collider's `transformation`.
- The casts answer when, so they take `vel` alone and look as far ahead as it takes:
  `move_and_slide` answers where, so it takes the step's `time` too. A cast with a horizon would be
  a second way to write `toi(..) <= dt`.
- An answer whose parts need names is a struct, as `CastHit` and `Slide`. `toi_and_exit` gives a
  tuple, whose order its name gives. `penetrates` keeps its name, the field's.
- `move_and_slide`'s skin stays 1/256 of the shape's size: a parameter comes with a game that
  needs one.

The second and third reviews (#68, #78, #79):

- Each public type has one path: a shape and `Primitive` in `shape`, a transformation in
  `transformation`, `CastHit` in `cast`, `Slide` in `slide`, and `Rotation2d` at the root, as
  `Quat` is in 3D. A module of one type, or of trait impls alone, is private. The prelude has what
  a game names.
- 2D and 3D have the same API, but for what only one has: `Rotation2d` and angles in 2D, `area` and
  `volume`, `square` and `cube`. A method that one has, the other has too, by the same name.
- `Collider::new` stays beside a shape's `at`: it is a `const fn`, for a collider in a `static`.
- 2D's rotation is `Rotation2d`: not `Complex`, as it is always of unit length, nor bevy's `Rot2`,
  which auburn2d can't take as it takes bevy's `Vec2`.
- `Shape2d` and `Shape3d` are `Copy` and exhaustive, with `const fn` constructors that take what
  the shapes' own `new` take: a new shape goes out with a release that breaks the API.
- With `bevy`, each crate converts its transformation into bevy's `Transform` and back as exactly as
  the two allow, and none drops a part without saying so. A `Transform2d` goes in with a z scale
  of 1, as `(s, s, s)` would mirror a negative scale, a half turn in the plane, and a `Transform`
  turned off z comes back as its turn about z, normalized.

The fourth review (#89):

- The hidden constants that pick a query's path, `Shape::BASIC`, `BOX`, `SEGMENT`, `POLYHEDRON`,
  `CAPSULE`, `CURVED` and `OWN`, and `TURNS` and `STRETCHES`, are sealed,
  `sealed::Flag(pub(crate) bool)`, read as `S::BASIC.0`: they say which path auburn takes, not
  what a game means, and have to be free to change. A game keeps the defaults, which are always
  right. `sealed.rs`' doctests check that a game can't set or read one: on stable, rustdoc
  doesn't check a `compile_fail`'s error code, so each tries one line in an example that compiles
  without it (#91).
- A game with shapes of several kinds, polygons too, makes an enum that hands out each one's
  `primitive`, two arms each in `support` and `primitive`, as `Shape2d`'s docs show (#128).

The fifth to eleventh reviews (#99, #109, #124, #133, #145, #156, #167):

- What a walker does beside `move_and_slide`, standing at the edge of a ledge, stepping up and
  keeping to the ground, is a character controller's, above the base layer, which owes it only
  `move_and_collide`. The platformer's floor, walls and one-way platforms are its own (tenth
  review).
- A velocity for each obstacle, and a field of `Slide` for what a move started or ended in, wait for
  a game that needs what moving in a mover's frame, or `penetrates`, can't do.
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
- A review runs both randomized suites whole at 1000 times the cases, which a pull request's 20
  times can't reach: `AUBURN_RANDOMIZED_SCALE=1000 cargo test --profile randomized
  --all-features -p auburn3d --test randomized`, and `-p auburn2d`. 3D's takes 5.0 hours of CPU
  since the `deep` tests (#222), and 2D's 3.7, with 1.3 more in the kernel: on the 48 CPUs the
  runner's container has by `/sys/fs/cgroup/cpu.max`, 16 minutes side by side, each
  `-- --test-threads=22` (fifteenth review). The tenth review's found 12 wrong casts of 3
  million there, older than #146, that 100 times had missed.
- To try a constant's values, a scratch build reads it from the environment, one build for every
  value, as the twelfth review tried `FEW` and the thirteenth the curve's. A switch for each
  step, and a count of the casts that take it, printed as the process ends, say which steps
  still run and what each is for (fifteenth review).
- `python3 tools/api-diff.py v0.7.36`, with the last review's release, says which public items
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
- The agent leads the project's design and maintenance; the owner tests it and answers
  questions (owner, 27 Nov 2026).
- Releases are up to the agent (owner, 27 Nov 2026). Merging a version bump releases it
  (`.github/workflows/release.yml`), so a bump goes in a pull request of its own.
- The two core dumps #216 committed stay in the history: the token they held is changed and
  opens nothing, and a rewrite would break the tags and every clone (owner, 22 Dec 2026).
