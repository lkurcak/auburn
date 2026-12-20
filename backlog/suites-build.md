[← Backlog](../BACKLOG.md)

# The randomized suites' builds, and the steps at a curve in every pair's cast

The fourteenth review measured the suites' builds, as `CLAUDE.md`'s Tests had them at the seventh
review's sizes. They have about doubled since a game's own curved shapes came in (#183 to #194),
and most of what they grew by is code that the pairs it is compiled for never run.

## What they take

Each is the suite's crate alone, after its dependencies, in a target directory of its own, on the
runner's 16 CPUs at a load of 2 to 4: the time, and rustc's peak memory, sampled twice a second.

As CI builds them, `CARGO_INCREMENTAL=0 cargo test --all-features -p auburn2d --test randomized
--no-run`:

| release | what came in | 2D | 3D |
|---|---|---|---|
| 0.7.9 | about where the seventh review measured them | 18 s, 2.6 GB | 14 s, 2.2 GB |
| 0.7.21 | | 18 s, 2.5 GB | 13 s, 2.2 GB |
| 0.7.28 | | 19 s, 2.8 GB | 14 s, 2.1 GB |
| 0.7.29 | a game's own ball and capsule in the suites (#183) | 22 s, 3.2 GB | 16 s, 2.7 GB |
| 0.7.30 | the contacts at a curve (#185) | 22 s, 3.6 GB | 16 s, 2.6 GB |
| 0.7.31 | (#187) | 22 s, 4.2 GB | 16 s, 3.5 GB |
| 0.7.32 | (#189) | 23 s, 5.0 GB | 19 s, 4.0 GB |
| 0.7.33 | (#192) | 26 s, 5.2 GB | 20 s, 3.9 GB |
| 0.7.35 | (#194) | 26 s, 5.5 GB | 20 s, 4.0 GB |
| 0.7.36 | segments and capsules by their own types (#200) | 26 s, 5.3 GB | 20 s, 4.0 GB |

In the `randomized` profile, which a pull request's check at 20 times the cases builds:

| release | 2D | 3D |
|---|---|---|
| 0.7.9 | 103 s, 1.8 GB | 78 s, 1.6 GB |
| 0.7.32 | 139 s, 2.9 GB | 128 s, 2.4 GB |
| 0.7.36 | 145 s, 2.9 GB | 145 s, 2.6 GB |

CI still has room: its test jobs take 2.4 to 6.0 minutes since 0.7.32, where they took 2.0 to 3.8
on 0.7.28. But GitHub's macOS runners have 7 GB, and `cargo test --workspace` can build both
suites at once, 9.3 GB together.

## Where the growth is

By the lines of LLVM IR of each suite as CI builds it, in millions, every copy of a generic function
under one name (`python3 tools/ir-lines.py auburn2d`):

| | 2D, 0.7.28 | 2D, 0.7.36 | 3D, 0.7.28 | 3D, 0.7.36 |
|---|---:|---:|---:|---:|
| the whole suite | 9.0 | 14.6 | 6.9 | 11.5 |
| the steps at a curve, for pairs of built-in shapes | 0.09 | 3.17 | 0.06 | 2.85 |
| the same, for pairs with one of the suites' own shapes | | 0.45 | | 0.44 |
| the suites' `check::cast`, with its closures | 3.99 | 4.43 | 2.64 | 2.99 |
| the suites' other code | 0.44 | 0.54 | 0.33 | 0.43 |
| the copies out of line for a `Shape2d`'s other pairs (#200) | | 0.60 | | |
| the rest: the queries, GJK, EPA and `core`'s | 4.50 | 5.44 | 3.83 | 4.77 |

#204 added a polygon held in a game's enum to 2D's suite, against every shape both ways, under
`Vec2` and `Transform2d` only, 1.04 million lines, and the polygon's arm in the copies out of line
0.33 more: 15.99 million, with 964 copies of `align`.

The steps at a curve are `Reached::hit`, which was all of them on 0.7.28, `Simplex::align`,
`by_shapes`, `fresh`, `toward`, `face`, `miss` and `refresh`, and `out_along`, with their closures
and the copies of `core`'s adaptors made for those, counted by whether a function's name or its
type arguments name one. The steps and their closures alone are 2.8 of 2D's 3.6 million:
`--grep 'toi::.*(align|by_shapes|fresh|toward|face|miss|refresh|out_along|Reached>::hit)'`. Each
is generic over the pair's support functions, so there is a copy for each pair that can go through
them, under each transformation: 896 of `align` in 2D's suite, and 664 in 3D's.

## Two leads

1. **The steps at a curve, only where a core can curve.** `Reached::hit` takes them behind
   `Radii::curved`, a value, found from the forms by `Form::can_curve`, so every pair's cast through
   the support functions has them, in a game's build too, though only a game's own shape, or a ball
   or a capsule under an uneven scale, runs them. By type, most pairs never can: a shape whose
   type says what it is, as every built-in shape's does (`by_type::can_be_any` is false), under a
   transformation whose scale is one number, as `Vec2`, `Transform2d`, `ScaleTranslate2d` and 3D's
   three are. Only bevy's `Transform`, a game's own transformation and a shape that can be any are
   left. A hidden constant on the transformation, beside `TURNS`, and an `if` on it and the
   shapes', where rustc leaves out the arm, would keep the steps out of those pairs' code: 3.2 of
   2D's 14.6 million lines and 2.9 of 3D's 11.5, less the pairs under bevy's `Transform` and those
   held in `Shape2d`s and `Shape3d`s. A constant can reach `hit` on stable as an associated
   constant of a type parameter, not as a const generic argument computed from the shapes' types.
   The other way is one copy for every pair: the steps out of line, taking the support functions
   as `&dyn Fn`. That costs a game's own shapes' `cast` a call for each support point, which no
   benchmark times: `Round` and `Pill` are only in the tests.
   - Check it by the suites whole at 1000 times the cases, which pass on 0.7.36; by `diff-loops`
     and `polyhedra3d`, as a polytope's cast has kept a curved core's work in its loops before
     (`Radii::rounding`, where `interactions/cast.rs` sets it); and by timing a game's own pair
     through the support functions in a release build.
2. **The suites' own `check::cast`** is 3063 copies of about 1000 lines in 2D's suite, and 2292
   in 3D's, a copy for each pair under each transformation and each cast. Only sampling the scene
   and calling the query need the pair's types: what it does with the answer and the truth could
   be one function that isn't generic.
