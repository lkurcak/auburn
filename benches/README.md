# auburn benchmarks

How fast auburn's queries are, next to [parry](https://parry.rs) and the formula a game would
write by hand: `collides`, `penetrates`, `toi`, `cast`, `toi_and_exit` and 3D's `each_touch`, at
`Vec2`/`Vec3` positions and turned by a `Transform2d`/`Transform3d`.

- `queries2d` and `queries3d` time the basic pairs, points, balls and boxes against each other.
  These pairs are auburn's hot path, and they should be as fast as the formula.
- `segments2d` and `segments3d` time the pairs a game has most of segments and capsules: a ray
  against a segment, in 2D, a ball and a box against a segment, a ball against a capsule, and a
  capsule against a box, a segment and a capsule.
- `enums2d` and `enums3d` time the basic pairs, and `segments2d`'s and `segments3d`'s, held in an
  enum of shapes, as a game with shapes of several kinds holds them, as a platformer its character
  and its level: auburn2d's `Shape2d` and auburn3d's `Shape3d`. Their ids end in `/Shape2d` and
  `/Shape3d` before the implementation's. A pair held so takes its own types' formulas, after a
  match on what each shape is, so it should take little longer than in the other benchmarks.
  `enums2d` holds a polygon's pairs too, a ball against a ramp and two hulls, held in a game's own
  enum of a `Shape2d` and a `Poly2d`, `Shape2d`'s second example's `Hitbox`, beside the same pairs
  by their own types: their ids end in `/Hitbox`, or in neither. `enums3d` has `Shape3d`'s
  `Hitbox`, with a level's boxes and ramps in it, and a character against it by its own type: an
  upright capsule against a box and a ramp, and a ball against a ramp, whose own types' times
  `segments3d` and `polyhedra3d` have.
- `polyhedra3d` times a polyhedron, `Poly3d`, against what moves against a level's ramps and
  rocks: a point, a ball, a box and an upright capsule, and another of its kind. It has no
  formula: a game's would be the separating axis test, which auburn takes for a point and a box
  against either, and two ramps, but not for two rocks, which have too many pairs of edges (#121).
  A ball's and a capsule's `collides` and `penetrates` take it for the ball's center and the
  capsule's segment, and GJK's distance where that isn't in the polyhedron (#123), and their
  casts sweep the center or the segment across the slabs of the faces, widened by the radius, and
  onto the edges and corners, rounded by it (#134).
- `own2d` and `own3d` time a game's own shapes, which auburn takes by their support functions
  alone: a ball and a box, against a box and against each other. They take GJK, EPA and the
  ray cast, and since #185 the steps at a curve, as auburn takes any shape of the game's own as
  one that can be curved, which no other benchmark's pairs take. parry takes the same shapes by
  its `SupportMap`, and there is no formula: a game that has one has a built-in shape, as
  `queries2d`'s and `queries3d`'s are. Their ids name the game's own shapes `own_ball` and
  `own_box`, and the built-in box `box`. They time each scene apart, a miss, a hit from outside
  and an overlap, as each takes steps of its own, and count the support points that each query
  takes ([below](#support-points)).
- `touches3d` times `each_touch` for pairs at rest, one laid on the other to within 0.005 of touching
  and hanging over its edge by up to its half size, as a game's bodies are on every step: a box, a ball
  and a lying capsule on a box, two crossed capsules, a box and a capsule on a ramp, a box on a rock
  and two rocks. parry's is a contact manifold made anew, not kept from step to step. Before the times,
  it prints how many places each finds, and on how many pairs the two differ by how deep.
- `slide2d` and `slide3d` time `move_and_slide`, as a game moves its player on every step: a
  box, a ball or an upright capsule running on a floor of 1, 4 or 16 tiles, under gravity, and in
  3D a ball and an upright capsule running on a slope of 2, 8 or 32 prisms, as a game's land of
  heights is (#134), and on a ramp of 1, 4 or 16 turned boxes. parry has no such move, and a
  game's own would be a loop of casts, as auburn's is, so they time auburn alone, for what a
  change to it gains.

```sh
cargo bench -p auburn-benches                     # all of them, about an hour
cargo bench -p auburn-benches --bench queries2d   # the basic pairs in 2D
cargo bench -p auburn-benches -- 2d/collides      # those whose id starts so
python3 benches/turns.py queries2d                        # the working tree against main
```

Each benchmark's id is `<2d|3d>/<query>/<moving shape>-<other shape>/<transformation>/<who>`,
with `auburn`, `parry` or `formula` last. A game's own shapes have the scene before it, as
`3d/cast/own_ball-box/Vec3/overlap/auburn`. `move_and_slide`'s is
`<2d|3d>/move_and_slide/<character>-tiles/<tiles>/auburn`, on the slope
`3d/move_and_slide/<character>-prisms/<prisms>/auburn`, and on the ramp
`3d/move_and_slide/<character>-ramp/<tiles>/auburn`. The time criterion gives is for one query,
or one move.

## What they time

- **The pairs.** 1024 of each kind, drawn the same on every run, are queried in an order drawn
  as the loop goes, which never comes round again, as a game's pairs don't. In an order that
  comes round, even 8192 pairs in turn, the branch predictor learns which pairs hit, as far as
  where the loop lands lets it, and a query that branches on them took the time of what it had
  learned. Drawn so, a branch on the pairs costs what it would in a game, and a query that
  branches on them takes several times one that doesn't, the formula's too. Drawing the pair
  costs about 0.2 ns of each time. In 2D, a point is in the other shape in about one pair in
  eight, and two balls or boxes overlap in about two in five; in 3D, in one in thirty to sixty,
  and one in six to one in four. From a quarter to two thirds of the casts hit.
- **Polygons** are the same bodies, each of its body's half size: a ramp, the triangle under its
  body's diagonal, rising along +x of its frame, and a hull, a pentagon on the ellipse in its body's
  box, its first corner at the top.
- **Polyhedra** are the same bodies too, of two kinds, each of its body's half size: a ramp, a
  wedge that rises along +x of its frame, with 6 vertices and 5 faces, three of them
  rectangles, and a rock, the hull of 20 points drawn for each body, in directions drawn for
  it and from 3/4 to all of its half size along them, with 13 to 20 vertices, 18 on average,
  and 31 faces. A polyhedron against another is two of a kind. The ramp's and the rock's pairs
  are the same code, of the same types: [`diff-loops.py`](diff-loops.py) names their loops
  `poly`.
- **A game's own shapes** are the same bodies: a ball of its body's radius, whose support
  function is `dir.normalize_or_zero() * radius`, as the randomized suites' `Round`'s is, and a
  box of its half size, whose support is the half size with the signs of `dir`. There are 1024
  pairs of each scene, drawn on until there are, so that the branch predictor learns no more of a
  rare one: the first 1024 of all are the other benchmarks' pairs. Which scene a pair is, the
  built-in shapes of its bodies say, by their formulas, so that a change to GJK or the ray cast
  is timed on the same pairs, and a ball meets the built-in box and the game's own in the same
  ones.
- **Segments and capsules** are the same bodies, each with its core, the box of no width along
  it, as its half size along one axis of its frame, so that it is its box's size. At positions,
  a segment lies along x or y, or z, drawn for each, as a level's floors and walls, and a
  capsule along y, upright, as a character; under a transformation, they turn with their
  bodies, as the boxes do. There is no ray against a segment in 3D, where a point's path almost
  never meets one.
- **Moves** are 1024 scenes, drawn and taken as the pairs are, each a character standing on a
  floor of tiles of side 1, boxes that don't turn, side by side: a row along x in 2D, and a
  square in 3D. A character is a box 1 wide and 2 tall, a ball of radius 1/2, or a capsule 1.8
  tall, of radius 0.3, and stands where it lands, dropped onto the floor at a place drawn for it,
  with its center over the floor. It runs at a speed drawn up to 8 along x, and along z in 3D,
  with gravity's pull of one step of 1/60 s, so it hits the floor and runs on along it: the move
  goes through the tiles three times, for what it starts in, for the hit, and for the move along
  the floor after it. A game hands it the tiles near the character, from a grid of its own.
  The slope rises by 1/4 along x and 1/8 along z, about 15.6°, over a square of 1, 2 or 4 cells
  of side 1 a side, each two triangles, with a `Poly3d` prism under each, down to 1 below it, as
  the city's Highlands are. The character stands where a move straight into it leaves it, and
  runs along it at a speed drawn up to 8, pushed into it by one step of gravity's pull, so it
  hits the slope and runs on along it, up or down. The ramp is the same slope, made of the
  floor's tiles, each turned to lie along it, with their tops in its plane, as a game's ramp of
  turned boxes is: a ball takes each by the formula of a ball against a box, in the box's frame,
  and a capsule, which the turn leaves upright, by the sweep of its segment.
- **auburn** through its public API, as a game calls it: `a.at(&pos).collides(&b.at(&pos))`.
- **parry** 0.31 through its public query functions: `intersection_test`, `contact`, and
  `cast_shapes` for `toi` and `cast`, or a point query and a ray cast for a point, as parry
  has no point shape, and its `Segment`, `Capsule`, `ConvexPolygon` and `ConvexPolyhedron`, the
  hull of the same points. It has no exit, so its `toi_and_exit` is two casts: the second one
  back from where the moving shape is past the other one. They choose the algorithm at run time
  from the shapes, as they would in a game. A game's own shape is its `SupportMap`, through the
  queries of two support maps in `query::details`, which its dispatcher calls for two shapes
  that it has no formula for, with the poses taken as its query functions take them. Every
  answer is turned into auburn's terms, which costs a move or two.
- **The formula** in [`formula2d.rs`](formula2d.rs) and [`formula3d.rs`](formula3d.rs): each
  pair as a point against a shape at the origin, as a game would write it. A turned box works
  in its own frame. A 3D ball against a box is a point against a box rounded at its edges as
  well as its corners: its casts go through the box grown by the radius, and where the point
  gets there beside an edge or a corner, the capsules around the edges there, as in Ericson's
  Real-Time Collision Detection. Two boxes turned different ways have none, as that takes the
  separating axis test.
- **The segments' formula** in [`segments_formula2d.rs`](segments_formula2d.rs) and
  [`segments_formula3d.rs`](segments_formula3d.rs), as auburn takes those pairs: a ray against a
  segment where their lines cross, and a capsule, or a ball against a segment, as a point
  against a rounded box of both cores and both radii, in 3D a capsule where it is one. So a ball
  against a segment, or a box at positions, is the basic pairs' formula, and a 3D capsule
  against a box or a segment a ball's against a box. A box against a turned segment has none,
  nor a capsule against a shape turned another way.
- **The loop** around each query, the wrappers that make the three implementations alike and
  the formulas are `#[inline(always)]`, so that it compiles as a game's own loop would: the
  formula written into it, and auburn's and parry's queries inlined or called as their own
  attributes have it. A formula is passed as a closure, `formula!(f)`, as LLVM left some out
  of line when they were passed as functions.

Before timing anything, each benchmark checks that the formula agrees with parry or with
auburn on every pair, so that they answer the same question: a formula with a wrong sign or the
wrong side agrees with neither. Where auburn's answers differ from the formula's, or from
parry's where there is none, it prints how many and the first one, and so it does where parry's
alone differ from the formula's. Today they do where parry is off, as the first pair of each
kind shows, checked in `f64`:

- In 3D, a ball cast against a turned box hits it on an edge in pair 330, and parry stops 4e-4
  short of it, with its normal off by 0.03.
- parry's `toi_and_exit`, as two casts, has a ball and a capsule leave a 2D segment that they
  move nearly along up to 3e-3 late, on a pair each.
- Its `penetrates` of a 2D capsule is short: against a capsule where their ends meet, on 3 pairs
  at `Vec2`, and against a box, a segment or a capsule turned another way, on 7.
- Its casts of a 3D ball against a segment or a capsule hit up to 5e-4 late, with the normal
  off by up to 0.02, on 9 pairs, of a capsule against a segment at `Vec3` 4e-4 late on 2, and
  against a turned box or segment up to 1.7e-4 early on 4. It has two upright capsules that miss
  by 5.6e-4 touch, in pair 677.
- Its casts of a ball or a capsule against a polyhedron hit up to 5e-4 late or 1.7e-4 early,
  with the normal off by up to 0.05, on 13 pairs, and two ramps at `Vec3`, whose faces are
  parallel, touch 1.2e-3 early, in pair 765.
- Through its queries of two support maps, as for a game's own shapes, its `penetrates` of two
  3D balls that overlap gives no way out, a zero vector or `None`, or one that is off, on 601
  pairs of 1024 at `Vec3` and 594 under `Transform3d`, and of a 2D ball that overlaps a box one
  too short, on 5 pairs at `Vec2` and 2 under `Transform2d`: 0.33 long where the ball is 0.44
  deep, in pair 16, and 0.085 where it is 0.141, in pair 436. Its casts from outside hit up to
  2.1e-3 early or late, with the normal off by up to 0.04, on 3 to 18 pairs of a 3D ball's, and
  by 0.18 on one of two boxes' at `Vec3`, and it takes shapes apart as touching on 1 or 2 pairs
  under a `Transform2d` or a `Transform3d`.

A game's own shapes have the built-in ones' formulas to say who is right. By them, auburn is off
in two places. Its `penetrates` of two of a game's own 3D balls, EPA's answer, is up to 0.3%
longer than the shortest way out and turned from it by up to 0.13 rad, in pair 670 at `Vec3`, and
by 2e-3 at the median. And in pair 817 of the own box's hits on a box under a `Transform3d`, the
boxes reach each other along two axes within 3e-6 of the same time, and it takes the normal of
the earlier one, as parry does.

`move_and_slide`'s checks that each scene goes as a step of running does: it hits only the
floor's top, and runs on along it for the whole step, at its speed.

Times depend on the machine and on what else runs on it, so there are none here: run them.

## Reading a time

What each change that timed something left the next, with the pull request that found it.

- Run them on a quiet machine, `cat /proc/loadavg` first: another busy process inflates every time.
  Compare times taken on one machine, ratios to the formula too, as both move from one machine to
  another (eleventh review). The server is a Zen 2, `llvm-mca -mcpu=znver2`.
- Time a change by [`turns.py`](turns.py), above all where the machine won't go quiet. It times
  `main`'s binary, the same again, and the branch's in turns, id by id, and its second column says how
  much is nothing. It reads each run by its fastest samples, as another process on the core only ever
  slows one: at loads of 34 to 60 the same binary was within 2% of itself, where criterion's own
  estimates, which `--save-baseline` compares, had it 5 to 20% apart (nineteenth review). Time again
  what moved by more than 5%, with more `--rounds`.
- A query that the loop calls hands its answer back through memory, and a load wider than the
  callee's stores, as `black_box` makes for an `Option`, stalls for about 5 ns.
- To time `main` beside a branch by hand, give a worktree of `main` a target dir of its own, as
  `turns.py` does: cargo hashes a workspace's crates by their path within it, and took the build of
  one checkout as fresh for the other's, so that both runs timed `main`. To time a move, replay its
  inputs: in a test that does more, LLVM inlined the rest into the move (#136).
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

## Support points

Before a game's own shapes' times, `own2d` and `own3d` print how many support points each query
takes of a pair in each scene, on average and at most, and how many of the pairs drawn are of that
scene:

```
support points, mean (most)               of pairs    collides  penetrates         toi        cast  toi_and_exit
3d/own_ball-box/Vec3/miss                      58%    2.6 (12)    2.6 (12)    3.9 (21)    3.9 (21)      3.9 (21)
3d/own_ball-box/Vec3/hit                       14%    3.4 (12)    3.4 (12)   16.1 (37)   23.5 (67)     30.1 (79)
3d/own_ball-box/Vec3/overlap                   27%    4.7 (14)   19.1 (68)    5.7 (13)  37.3 (132)     19.2 (52)
```

A support point is one of the pair's Minkowski difference, which asks each shape's support
function once. The machine's load doesn't move the counts, and they show what no time does, as a
step that a change saves in 1 pair of 100, or the few pairs that take 20 times the others'. So
print them first, in a second once it is built, by a filter that no id matches, and `diff` them
with `main`'s:

```sh
cargo bench -p auburn-benches --bench own2d --bench own3d -- none
```

They don't count what a query does between its support points, which grows with them in EPA, as it
looks over all of its faces for each. So time the scene that moved, too:
`--bench own3d -- 'cast/.*/overlap/auburn'`.

## Which loops a change moved

A change to one basic pair's code can move the loops of the others, which never run it, as LLVM
inlines and lays out a query before it folds away the arms that a pair never takes. The other
pairs' code can't: a query takes the basic pairs by a path of their own, which leaves it out
(`Shape::BASIC`). [`diff-loops.py`](diff-loops.py) builds the assembly of the seven benchmarks
of the queries for two versions of the code, and diffs the loop that times each benchmark with
the other version's. It leaves out `slide2d` and `slide3d`, whose loops call `move_and_slide` out
of line, and `own2d` and `own3d`, whose queries take microseconds in GJK, EPA and the ray cast,
which a loop's instructions don't tell: time those.

```sh
python3 benches/diff-loops.py                     # the working tree against main
python3 benches/diff-loops.py HEAD~1 HEAD         # two commits
python3 benches/diff-loops.py --bench 2d --diff   # 2D's only, and print the diffs
python3 benches/diff-loops.py --toolchain stable  # built by rustup's stable
```

It lists the loops that changed, by benchmark id, and how: how many instructions they have,
their conditional jumps and calls where those changed, and which instructions came or went,
or whether the same ones only moved. A loop that is the same but calls a function that
changed, of auburn's or of the benchmark's own, is listed too. Code that differs only by the
numbers LLVM gave its blocks is the same, as it numbers them in the order they come. Each loop
goes into `target/loops/base/<id>.s` and `target/loops/head/<id>.s`, followed by the functions
it calls, for `diff -r`, or for `llvm-mca -mcpu=znver2` on its body. Building a commit takes a
minute or two, once: its assembly is kept. It reads the x86-64 assembly of Linux, and needs `rustfilt`
(`cargo install rustfilt`).

The basic pairs, those of segments and capsules, the basic pairs held in an enum, and a
polyhedron's pairs are separate benchmarks, which share [`pairs2d.rs`](pairs2d.rs) and
[`pairs3d.rs`](pairs3d.rs), so that the basic pairs' has none of the others' code. rustc splits a
crate into units of code generation by their sizes, and what LLVM makes of a loop depends on
which of the functions it calls are in its unit: in one benchmark, a change to a capsule's code
could move the basic pairs' loops. A change to the code the benchmarks share still can:
`compare`'s, which checks the formula against auburn too since #85, moved 22 of the basic pairs'
loops once, by registers and layout, and 3D box–box `cast` under `Transform3d` took 227 ns
instead of 219. `pairs3d.rs`'s `of_shapes`, which makes a pair's shapes by functions of its
bodies, as a polyhedron comes in two kinds, moved none (#120). `slide2d` and `slide3d` share only
`common.rs`, whose `run` times their moves: making it public for them moved none (#130).
