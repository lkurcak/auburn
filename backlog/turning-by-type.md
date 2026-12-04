# Transformations that never turn, by type

From the pairs by their shapes' types (#82), whose details file proposed it.

## Why

A basic pair's code still has every basic pair's arms until LLVM folds them away, the turned
boxes' test among them. 2D's test is inlined (#72), but what of it moved the other basic pairs'
loops stays a call: `toi_and_exit`'s span and the contact point (`turned_boxes.rs`). 3D's is out
of line (#67), and the boxes reach it through memory: in 2D, so, `collides` took 16.8 ns, and
3.9 inlined (#72). Two turned 3D boxes under `Transform3d` take 35.4 ns in `collides`, 79 in
`penetrates`, 140 in `toi`, 141 in `toi_and_exit` and 222 in `cast` (#82, at a load of 2).
`backlog/performance.md` asks to inline what leaves the other pairs' loops as they are.

## How

`Vec2`, `Vec3` and the `ScaleTranslate`s never turn. A hidden constant on the transformation
traits, as `Shape::BASIC` is on the shapes, can say so, and an `if` on it leaves the turned
boxes' test out of boxes at positions before LLVM sees it, as #82 leaves the other pairs out.
Then only the loops under `Transform2d` and `Transform3d` carry the test, until LLVM folds it
away for point–box and ball–box there.

## Steps

1. The constant, and the `if` where the boxes' arms pick the turned boxes' test. Diff the loops
   (`benches/diff-loops.py`): those at positions should lose the test and nothing else.
2. Inline 3D's test, and time two turned boxes before and after. Diff the other loops under
   `Transform3d`. If the test moves them, a constant for which basic shape it is would give each
   pair its own arm alone.
3. Then 2D's span and contact point, which stayed calls for the same reason.
