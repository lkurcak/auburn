# auburn benchmarks

How fast auburn's basic queries are, next to [parry](https://parry.rs) and the formula a game
would write by hand: `collides`, `penetrates`, `toi`, `cast` and `toi_and_exit`, between
points, balls and boxes, at `Vec2`/`Vec3` positions and turned by a
`Transform2d`/`Transform3d`.
These pairs are auburn's hot path, and they should be as fast as the formula.

```sh
cargo bench -p auburn-benches                     # all of them, about nine minutes
cargo bench -p auburn-benches -- 2d/collides      # those whose id starts so
cargo bench -p auburn-benches -- --save-baseline before   # then, after a change:
cargo bench -p auburn-benches -- --baseline before        # each one's change since
```

Each benchmark's id is `<2d|3d>/<query>/<moving shape>-<other shape>/<transformation>/<who>`,
with `auburn`, `parry` or `formula` last. The time criterion gives is for one query.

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
- **auburn** through its public API, as a game calls it: `a.at(&pos).collides(&b.at(&pos))`.
- **parry** 0.31 through its public query functions: `intersection_test`, `contact`, and
  `cast_shapes` for `toi` and `cast`, or a point query and a ray cast for a point, as parry
  has no point shape. It has no exit, so its `toi_and_exit` is two casts: the second one back
  from where the moving shape is past the other one. They choose the algorithm at run time
  from the shapes, as they would in a game. Every answer is turned into auburn's terms, which
  costs a move or two.
- **The formula** in [`formula2d.rs`](formula2d.rs) and [`formula3d.rs`](formula3d.rs): each
  pair as a point against a shape at the origin, as a game would write it. A turned box works
  in its own frame. Two boxes turned different ways have none, as that takes the separating
  axis test, and nor do a 3D ball's casts against a box, whose edges are rounded as well as
  its corners.
- **The loop** around each query, the wrappers that make the three implementations alike and
  the formulas are `#[inline(always)]`, so that it compiles as a game's own loop would: the
  formula written into it, and auburn's and parry's queries inlined or called as their own
  attributes have it. A formula is passed as a closure, `formula!(f)`, as LLVM left some out
  of line when they were passed as functions.

Before timing anything, each benchmark checks that the formula and parry agree on every
pair, so that they answer the same question. Where auburn's answers differ from theirs, it
prints how many and the first one. Today one does, where parry is off: in 3D, a ball cast
against a turned box hits it on an edge in pair 330, and parry stops 4e-4 short of it, with
its normal off by 0.03.

Times depend on the machine and on what else runs on it, so there are none here: run them.

## Which loops a change moved

A change to one basic pair's code can move the loops of the others, which never run it, as LLVM
inlines and lays out a query before it folds away the arms that a pair never takes. The other
pairs' code can't: a query takes the basic pairs by a path of their own, which leaves it out
(`Shape::BASIC`). [`diff-loops.py`](diff-loops.py) builds the benchmarks' assembly for two
versions of the code, and diffs the loop that times each benchmark with the other version's:

```sh
python3 benches/diff-loops.py                     # the working tree against main
python3 benches/diff-loops.py HEAD~1 HEAD         # two commits
python3 benches/diff-loops.py --bench 2d --diff   # 2D only, and print the diffs
python3 benches/diff-loops.py --toolchain stable  # built by rustup's stable
```

It lists the loops that changed, by benchmark id, and how: how many instructions they have,
their conditional jumps and calls where those changed, and which instructions came or went,
or whether the same ones only moved. A loop that is the same but calls a function that
changed, of auburn's or of the benchmark's own, is listed too. Each loop goes into
`target/loops/base/<id>.s` and `target/loops/head/<id>.s`, followed by the functions it calls,
for `diff -r`, or for `llvm-mca -mcpu=znver4` on its body. Building a commit takes a minute or
two, once: its assembly is kept. It reads the x86-64 assembly of Linux, and needs `rustfilt`
(`cargo install rustfilt`).
