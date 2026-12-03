# The pairs by their shapes' types

From the third review (#78). The review asked whether a structure that keeps the basic pairs' code
as it is by construction would serve better than diffing their loops after each change. It would.

## Why

Each query builds the pair's forms at run time, from `Shape::primitive` and
`Transformation2d::rotation_and_scale`, and matches on them. For the basic pairs, LLVM folds
the forms and drops the arms they never take. But it does so only after it has inlined them,
laid them out and allocated their registers, so those arms still move the basic pairs' code:

- #72: inlining the turned boxes' span for `toi_and_exit`, or their contact point, changed
  the loops of pairs that never run them.
- #76: the capsules' cases, inlined into the matches of `collides` and `penetrates`, changed
  twelve loops. A ball against a segment in one match with the capsules' pairs laid out 2D
  ball–box `cast` under `Transform2d` otherwise, 0.4 ns slower. So did a function of the
  capsules' pairs named `capsule_pair` instead of `pair_with_capsule`.
- #77: the capsule test, made first in every query, changed sixteen loops. The inline
  attributes of `capsules::toi`, `span_by_cores` and `hit_by_cores`, which the basic pairs
  never call, changed five `toi_and_exit` loops and six `cast` loops.

Each of those took runs and diffs to find. Comments in the code now say where each test goes,
and why (`pair_with_capsule`, `rounded_penetrates`, `turned_boxes`). `Poly2d` in `Shape2d`, a 3D
hull and `Shape3d`, all under Later, would add arms again.

## How

Once a function is monomorphized, rustc leaves out the arm of an `if` whose condition is a
constant, before LLVM sees it, even at opt-level 0: `if S1::BASIC && S2::BASIC`, or
`if const { .. }` on the shapes' associated constants. Tried in a scratch crate, at opt-level 0:
the instance for two basic shapes had only its own arm's call in its IR, on stable 1.100.1 and
on nightly 1.102. A `match` on an enum constant, or on a `const { .. }` block that gives one,
kept every arm on stable, and only nightly left them out. So the queries pick by `if`, on
booleans.

1. **The constant.** `Shape` gets one, `#[doc(hidden)]`. Its default means "ask `primitive`",
   for a game's own shape and for `Shape2d`. The built-in shapes say what they are.
2. **The split.** Each query picks its path by an `if` on the constant. A pair of points, balls
   and boxes goes to a function that matches only their forms, turned boxes included. Any
   other pair goes to today's code, which hands those pairs to the same function.
3. **The result.** The basic pairs' instances never contain the other pairs' code, whatever
   its inline attributes or names. Only their own code moves their loops.

An unoptimized build would no longer carry every arm into each basic pair's use either. That
is why auburn forces inlining only without debug assertions (Tests, in `CLAUDE.md`).

A transformation could say likewise whether it turns: `Vec2` and `ScaleTranslate2d` never do.
Then two boxes at positions would never contain the turned boxes' test. 3D's test could then
be inlined as 2D's is, which `backlog/performance.md` asks for, without moving the loops of
boxes at positions.

## Steps

1. 2D's `collides` first.
2. Undo, on top of it, what #76 had to take out of the shared match. Inline a capsule's arms
   into `overlaps`, which changed twelve loops then. The basic pairs' loops should stay
   `main`'s: diff them with the script from the item before this one. Build them with stable
   too, as `cargo bench` here takes the default toolchain, nightly, and only stable keeps a
   `match` on a constant whole.
3. If they do, the other queries, and 3D. Then the notes in the code and in `CLAUDE.md`'s
   Design on where a test goes come down to the rule, and the workarounds they describe can
   go.
4. If they don't, record what moved them, and keep diffing.
