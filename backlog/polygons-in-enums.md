[← Backlog](../BACKLOG.md)

# A polygon held in a game's enum, by its own type

A game with polygons and other shapes in one enum makes its own, as `Shape2d`'s docs show, with a
`primitive` that hands each one out. Since #200, each query hands a point, a ball, a box, a
segment or a capsule that such an enum holds to its own type's path, by `by_own_type!`. A polygon
it leaves to the forms, in the copy out of line, with every pair's code.

## What that costs

The fourteenth review timed a polygon's pairs by their own types and held in the enum of
`Shape2d`'s second example, `Hitbox`, in a scratch benchmark, on the server's Zen 2 at a load of 1
to 2.5, best of two runs. A ramp is the triangle under its body's diagonal, and a hull has five
corners. ns, own types to held:

| pair | query | `Vec2` | | `Transform2d` | |
|---|---|---:|---:|---:|---:|
| ball–ramp | `collides` | 47.3 → 57.4 | 1.21 | 67.3 → 100.7 | 1.50 |
| | `penetrates` | 92.3 → 101.7 | 1.10 | 112.2 → 148.9 | 1.33 |
| | `toi` | 136.8 → 152.4 | 1.11 | 158.0 → 177.2 | 1.12 |
| box–ramp | `collides` | 39.3 → 49.9 | 1.27 | 63.8 → 107.0 | 1.68 |
| | `penetrates` | 80.2 → 88.9 | 1.11 | 117.8 → 162.0 | 1.38 |
| | `toi` | 97.1 → 108.7 | 1.12 | 144.6 → 174.2 | 1.20 |
| capsule–ramp | `collides` | 74.5 → 84.2 | 1.13 | 99.7 → 162.8 | 1.63 |
| | `penetrates` | 166.3 → 179.3 | 1.08 | 205.3 → 258.5 | 1.26 |
| hull–hull | `collides` | 100.1 → 107.3 | 1.07 | 158.3 → 205.4 | 1.30 |
| | `penetrates` | 242.3 → 233.9 | 0.97 | 274.8 → 350.5 | 1.28 |
| point–hull | `collides` | 37.6 → 46.3 | 1.23 | 52.7 → 80.4 | 1.52 |
| | `penetrates` | 52.8 → 61.2 | 1.16 | 73.0 → 105.9 | 1.45 |

Over all eight pairs, a point, a ball and a box against each, an upright capsule against a ramp,
and two hulls:

| query | `Vec2`, held over own | more, ns | `Transform2d` | more, ns |
|---|---|---|---|---|
| `collides` | 1.07 to 1.30 | 7 to 11 | 1.30 to 1.68 | 27 to 63 |
| `penetrates` | 0.97 to 1.21 | −8 to 13 | 1.21 to 1.69 | 33 to 76 |
| `toi` | 1.04 to 1.16 | 10 to 26 | 1.03 to 1.26 | 9 to 32 |
| `cast` | 1.00 to 1.15 | 2 to 24 | 1.04 to 1.10 | 6 to 26 |
| `toi_and_exit` | 1.04 to 1.12 | 8 to 21 | 1.01 to 1.15 | 4 to 22 |

Held, every answer equals its own types', on all 1024 pairs of each.

## Why

Each query asks `Form::upright_boxes` whether the pair is a box that doesn't turn and a segment
along an axis: `collides` and `penetrates` in the copy out of line (`collides_of_types`), and
the casts inline, before theirs. For a type that can be a box, as a game's enum is, it finds the
shape's form to see: `if S1::BOX.0 && let Form::Rect(r) = &Form::of(a)`, and the same for `b`.
Then `collides_by_forms`, `penetrates_by_forms` and the casts' own find both forms again. A
polygon's form under a transformation that turns collects its vertices into a `Vec`, so each held
polygon is collected twice, where its own type, which can't be a box, is collected once. At
`Vec2`, the form borrows the vertices, and what is left is the `match` on `primitive` and the
call.

Two scratch changes, timed in turn with `main`, best of two runs at a load of 1.2 to 1.9, ns:

| pair | query | under | own | held | A, held | B, held |
|---|---|---|---:|---:|---:|---:|
| ball–ramp | `collides` | `Vec2` | 47.3 | 56.7 | 60.3 | 52.6 |
| | | `Transform2d` | 66.4 | 100.1 | 76.5 | 73.8 |
| | `penetrates` | `Vec2` | 91.8 | 101.7 | 106.6 | 98.4 |
| | | `Transform2d` | 109.5 | 147.7 | 122.9 | 116.3 |
| | `toi` | `Vec2` | 137.7 | 152.2 | 147.7 | 138.5 |
| | | `Transform2d` | 156.1 | 176.2 | 173.7 | 170.4 |
| hull–hull | `collides` | `Vec2` | 101.0 | 108.0 | 106.4 | 103.1 |
| | | `Transform2d` | 155.4 | 203.4 | 159.8 | 163.7 |
| | `penetrates` | `Vec2` | 241.5 | 234.4 | 234.3 | 230.5 |
| | | `Transform2d` | 269.0 | 344.5 | 313.7 | 278.8 |
| | `toi` | `Vec2` | 231.2 | 242.1 | 237.3 | 232.1 |
| | | `Transform2d` | 299.4 | 311.7 | 283.1 | 323.5 |

- **A** has `upright_boxes` ask `matches!(a.shape.primitive(), Primitive::Box2d(_))` before it
  finds the form, two lines in `interactions/cast.rs`. Held, these loops take 0.95 to 1.27 times
  their own types' time.
- **B** adds a polygon to `by_own_type!`, `Primitive::Poly2d(poly)`, as the other five are, four
  lines in `interactions/by_type.rs`. Held, they take 0.95 to 1.11 times their own types' time,
  where on `main` they take 0.97 to 1.51.

Both take most of the difference under `Transform2d`, so the forms found twice are the cause. The
own types' loops, which neither change reaches, differ between the three builds by up to 1.16,
where the code landed: read no less than that into one loop.

## What to do

1. Have `enums2d` hold a pair with a polygon first, a ball against a ramp and two hulls, held in
   an enum of the game's own as `Shape2d`'s second example is, beside the same pair by its own
   types: `Shape2d` has no polygon, so the benchmark's `Shape2d`s can't. Time `main`.
2. Take B, a polygon by its own type, and A with it where a pair still finds a form twice: with
   B, a held polygon no longer reaches `upright_boxes` in `collides`' and `penetrates`' copies,
   but each cast asks it inline, before its copy (`toi`, `hit` and `toi_and_exit` in
   `interactions/cast.rs`), of the held shapes: hull–hull `toi` under `Transform2d` is the loop
   that A's build has faster and B's doesn't.
3. `python3 benches/diff-loops.py` for the basic pairs' loops, which the copies out of line
   shouldn't reach, and the `enums2d` loops before and after.
4. `python3 tools/ir-lines.py auburn2d --grep _others` before and after: a sixth arm in
   `by_own_type!` is a sixth of every pair's code in each copy out of line, which are 0.60 of 2D's
   suite's 14.6 million lines of LLVM IR now.
5. No test holds a polygon in a game's enum but the doctest of `Shape2d`'s second example, one
   cast: 2D's randomized suite draws `Shape2d`s, and the tests' own shapes hand out no
   `primitive`. Add an enum of a `Shape2d` and a `Poly2d` to the pairs the suite draws, as `a` and
   as `b`, so that a held polygon's answers are checked against the truth before its path changes.
