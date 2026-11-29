# Backlog

## Now

1. `toi` of the basic pairs as fast as the formula: 1.6 to 2 times its time in 2D since the
   benchmarks inline the formula too (#44), and 1.45 to 2.3 times in 3D (#45). In 2D, for
   point–ball and ball–ball, most of it is the check that the square of the speed is a
   normal number, which the formula skips and gets wrong below about 1e-19 and above 1e19.
1. Playground: a bullet-hell demo to play, in the browser too. Thousands of fast bullets cast
   against the player every frame, with the frame time on screen. It's the hot path under load,
   and it shows how little code a game needs.
1. The same cast result in 3D: `a.cast(&b, vel)` and `CastHit`, as 2D has them (#37), with the
   randomized check against the true contact.
1. Review the cast traits before 1.0: whether `toiae`, `tttoi` and `tttoiae` earn their place
   next to `cast` and `toi`.
1. `move_and_slide` helper for kinematic characters. Needs the cast result.
1. Playground: a platformer demo on `move_and_slide`: run, jump, slide along walls and over the
   seams between boxes, with slow motion and the contacts drawn, to check it feels right.

## Later

### Base layer and upkeep

- Capsule shape in 2D and 3D.
- Segment shape and a ray query API.
- More shapes in the enums: `Poly2d` in `Shape2d`; a 3D convex hull/polyhedron shape and a `Shape3d` enum.
- Cleanup: remove `derive_type::Wrapper` (deprecated since 0.1.0), the commented-out code, and duplicated iteration constants.
- American spelling throughout: `centre` is still in identifiers, such as the `centre` fields of
  the casts' `Rect` and `Cuboid`, and in older comments.
- [Performance](backlog/performance.md): GJK, EPA and the casts that have no formula.
- [Docs: README examples and missing docs](backlog/docs.md)
- Playground: step through GJK and EPA, drawing the simplex and the polytope at each
  iteration. Needs hooks in the algorithms.
- Playground in 3D.
- Playground: polygons other than regular ones, with vertices to drag. Only convex ones:
  `Poly2d::new` panics on others in debug builds.
- Save a playground scene as a PNG (egui_kittest snapshots), so an agent can look at a
  failing randomized case.
- glam 0.34, only once bevy depends on it. `forge deps` reports "Cargo.toml would have to change".
- no_std. Tried and reverted in 2024; the CI no-std job exists but is skipped. Low priority.
- `cargo test --no-default-features --features bevy` doesn't compile: `tests/randomized` in both
  crates imports `glam` directly. CI doesn't run that combination.
- `From<Transform2d> for bevy Isometry2d` drops the scale without saying so: document it, or
  convert only when the scale is 1.
- With `--all-features`, cargo warns that the optional `glam` dependency is unused in both crates,
  because bevy's `Vec3` wins (cargo's `unused_dependencies` lint).
- 2D cast hits through support functions alone, with no ball to round by, as for a ball
  under an uneven bevy scale or a custom curved shape: the normal comes from the ray cast's
  last separating line, so at a curved contact it can be off by about the square root of the
  cast's tolerance. The randomized suite samples no such shape.
- [3D `shape_cast` takes near-misses for grazes](backlog/ray-cast-near-miss.md), and at 1000
  times the cases, it gets 1 in 300,000 of two more checks wrong.
- 3D boxes turned different ways: `collides`, `penetrates` and the casts by the separating
  axis test, as 2D has them. They go through GJK and EPA, at 323, 702 and 2,360 ns (`toi`)
  against parry's 114, 993 and 1,220. `toi` took 2,160 before #45, which changed only where
  the code lands.
- 3D `toiae` and the time-traveling casts of a ball against a box through the rounded box, as
  `toi` has it since #45, instead of GJK at about 470 ns: if the review of the cast traits
  keeps them.
- `penetrates` through EPA, for a ball under an uneven scale or a curved shape of the game's
  own, is off on the curve by about the square root of EPA's tolerance: up to 3e-3 rad in 2D.
  A ball could go as its centre and radius, as the casts do.
- `penetrates` of a point or a ball against a turned box takes up to 1.6 times the formula's
  time (2D ball–box under `Transform2d`): the centre goes into the box's frame twice, for the
  overlap test and for the way out, as LLVM doesn't share a value computed behind
  `Rect::local`'s branch on whether the box turns.

### Above the base layer, once it's right

- Projectiles: a range they don't overshoot, and continuous collision for fast ones, at no
  cost in speed.
- Tilemap collision.
- A character controller, in 2D or 3D.

## Done

- 3D `toi` for points, balls and boxes by formula, looking only forward as 2D's does: 1.45 to 2.3 times the formula's time where it took 4 to 250. Two boxes that don't turn take 4.4 ns where GJK took 750, a ball against a box 10.5 ns where GJK took 470 (parry 2,100), and two boxes turned the same way get exact spans too (#45)
- `penetrates` for points, balls and boxes that don't turn takes 0.7 to 1.15 times the formula's time in 2D and 3D, where it took up to 5: the benchmarks' loop is inlined, so it no longer times a stall reading answers back through memory, and 3D's ways out are inlined as 2D's are, with no GJK or EPA left for boxes at `Vec3` (#44)
- 2D `toi` and `cast` for points, balls and boxes are 2 to 7 times faster, at 0.7 to 2.4 times the formula's time where they took 2 to 8.5: forward-only formulas that find only the first touch, inlined whole, and a branchless slab test (#43)
- Exact `collides` and `penetrates` for points, balls, boxes and polygons in 2D, and points, balls and boxes in 3D except two boxes turned different ways; GJK and EPA for the rest. `collides` is as fast as the formula, `penetrates` 1 to 7 times it (it was up to 1300), and exact where EPA was off by up to 3e-3 rad in 2D and 7% in 3D (#42)
- Benchmarks, `cargo bench -p auburn-benches`: `collides`, `penetrates`, `toi` and 2D `cast` between points, balls and boxes, at positions and turned, next to parry and the hand-written formula, which have to agree before anything is timed (#40)
- What auburn is for, under Decisions in `CLAUDE.md`, with a Design section on performance and edge cases; Now starts with benchmarks and exact `collides`/`penetrates`; the descriptions say collision queries for games that do their own movement and physics (#38)
- 2D `a.cast(&b, vel)` gives a `CastHit`: `toi`'s time, the contact's normal and a point where the shapes touch, or the shortest way out if they overlap already; exact for the pairs with formulas. Balls go through 3D's ray cast as a centre and a radius, which settles on the nearest point. The playground draws the hit (#37)
- The root README's CI badge points at `ci.yml`, the workflow that runs, instead of `rust.yml`, whose badge 404'd (#36)
- Playground online at <https://lkurcak.github.io/auburn/>, linked from the READMEs: `pages.yml` builds it for the browser on pull requests and publishes it from main (#35)
- Playground (`cargo run -p auburn-playground`, or `trunk serve` in `playground/`): drag a point, a ball, a box and a polygon, see each query's answers and ghosts, copy a pair as a test, and keep the scene in the page's URL (#34)
