# Backlog

## Now

1. [The queries are `Collider`'s methods alone](backlog/queries-as-methods.md): the five
   traits of each crate go, and `CastHit` moves to a `cast` module.
1. [One trait for a shape](backlog/shape-trait.md): `Shape` takes `support` and loses `area`
   and `volume`, and `Poly2d::new` takes any list of points.
1. [One name for a transformation](backlog/transformations.md): `Collider`'s `isometry` is
   `transformation`, `Transform2d`'s `pos` and `rot` are `translation` and `rotation`, and the
   trait asks only for what the queries call.
1. Only what a game calls is public: `algorithm` (GJK, EPA, `shape_cast`) and `interactions`
   become private, and `derive_type::Wrapper`, deprecated since 0.1.0, goes. 3D's
   `shape_cast_near_miss` test, which calls `shape_cast` itself, moves into the crate.
1. [The front pages](backlog/front-pages.md): crate-level docs and README examples of each
   query, and the casts' docs and the bullet hell pass a velocity and compare `toi` with the
   step.
1. Release 0.5.0, in a pull request of its own: `toi_and_exit` and the casts that are gone
   (#49), 2D `move_and_slide` (#50), and what the review renamed and took away (#57).

## Later

### Base layer and upkeep

- Capsule shape in 2D and 3D.
- Segment shape and a ray query API.
- More shapes in the enums: `Poly2d` in `Shape2d`; a 3D convex hull/polyhedron shape and a `Shape3d` enum.
- Cleanup: remove the commented-out code and the duplicated iteration constants.
- American spelling throughout: `centre` is still in identifiers, such as the `centre` fields of
  the casts' `Rect` and `Cuboid`, and in older comments.
- [Performance](backlog/performance.md): GJK, EPA and the casts that have no formula.
- [Docs: missing docs, and older ones in another voice](backlog/docs.md)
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
- 3D `move_and_slide`, as 2D's (#50, #56): against two obstacles it slides along their crease,
  the cross product of their normals, where 2D stops, and it stops against three.
- On steps shorter than about 1/1000 s, `move_and_slide` finds what a character touches where
  `vel` would take it into the skin, well ahead along a floor: at 10,000 steps a second, a
  character of size 0.5 running at 5 under gravity 30 stops hitting a floor 0.2 before its end,
  and on and off up to it, and the hit can name the next tile, with a point below the character.
  A query of what it touches now gives seams' rounded corners as contacts instead (#56).
- At a seam of a tiled floor, a ball's hit on a shallow path can come from the next tile's
  rounded corner instead, by rounding, with its normal turned by up to 3e-4 rad, and its point
  as far below the floor: on 1 step in 10,000 at 10,000 steps a second. Boxes don't show it.
- `move_and_slide` in the benchmarks: a character running on a floor of tiles, with gravity.
  Measured by hand on a busy machine, a box or a ball standing on the floor and running takes
  about 70 ns a call on one tile and 330 ns on 16, about 7 ns a tile each time it goes through
  them: three times, once to move out of what it starts in, and once for each hit and the
  move after it. Every candidate hit works out its contact point, though only the first
  one's is kept.
- Cast hits through support functions alone, with no ball to round by, as for a ball under an
  uneven bevy scale or a custom curved shape, in 2D and 3D: the normal comes from the ray
  cast's last separating line or plane, so at a curved contact it can be off by about the
  square root of the cast's tolerance. The randomized suites sample no such shape.
- 3D `cast` in the benchmarks, next to parry and the formula, as 2D's is: points, balls and
  boxes, at `Vec3` positions and turned. And `toi_and_exit`, which is in none, in 2D or 3D,
  though Design has the benchmarks check that the basic pairs keep up with the formula.
- [3D `shape_cast` stalls short of the set](backlog/ray-cast-near-miss.md): at 1000 times the
  cases, two boxes turned different ways get 1 in 300,000 of two checks wrong.
- 3D boxes turned different ways: `collides`, `penetrates` and the casts by the separating
  axis test, as 2D has them. They go through GJK and EPA, at 323, 702 and 2,360 ns (`toi`)
  against parry's 114, 993 and 1,220. `toi` took 2,160 before #45, which changed only where
  the code lands.
- 3D `toi_and_exit` of a ball against a box through the rounded box, as `toi` has it since
  #45, instead of the ray cast, at about 470 ns: what `toi` took through it before #45, as
  `toi_and_exit` has no benchmark.
- `penetrates` through EPA, for a ball under an uneven scale or a curved shape of the game's
  own, is off on the curve by about the square root of EPA's tolerance: up to 3e-3 rad in 2D.
  A ball could go as its centre and radius, as the casts do.
- `penetrates` of a point or a ball against a turned box takes up to 1.6 times the formula's
  time (2D ball–box under `Transform2d`): the centre goes into the box's frame twice, for the
  overlap test and for the way out, as LLVM doesn't share a value computed behind
  `Rect::local`'s branch on whether the box turns. `toi` takes up to 1.35 times (3D point–box
  under `Transform3d`), where it also checks whether the box turns and whether the velocity
  is at rest.

### Above the base layer, once it's right

- Projectiles: a range they don't overshoot, and continuous collision for fast ones, at no
  cost in speed.
- Tilemap collision.
- A character controller, in 2D or 3D.

## Done

- The first review of the public API, and of what #37 to #56 chose. Before 0.5.0, the queries become `Collider`'s methods alone, a shape one trait and a transformation one name, and GJK and EPA private. The casts keep `vel` alone, `toi_and_exit` its tuple, `penetrates` its name and `move_and_slide` its fixed skin. Through the ray cast, `toi` still looks for the exit, and `toi_and_exit` is in no benchmark: both under Later (#57)
- 2D `move_and_slide` hits the floor that a character stands on on every step that pulls it down, however short: what `vel` would take it into the skin of counts as touching if it is within 1/8 of the skin beyond it, along the contact's normal, and the character moves no nearer. Steps shorter than about 1/700 s, where gravity pulled it in by less than the step back after a hit, missed it: 97% of them at 10,000 steps a second (#56)
- Playground: a jump off a wall needs the wall beside the character's lower half, from its bottom to its center, within 0.175 tiles, where it was 0.15. The box casts its lower half; the ball casts whole and counts only what it touches below its center. Pushing against a wall with only the upper half no longer wall-jumps (#55)
- Playground: the platformer's side panel picks 30, 60, 120 or 240 steps a second, and a jump is as high at each, from 3.73 tiles at 30 to 3.46 at 240. A jump off a wall takes the nearer of two, cast for with `toi` within 0.15 tiles, where it was the left one within 0.2 (#54)
- Playground: the platformer plays in fixed steps of 1/240 s, so a jump is as high, 3.5 tiles, at any frame rate and in slow motion, where it was 2.9 to 3.03 by the frame's length, and its floor contacts no longer flicker in slow motion. A jump next to a wall jumps off it without pushing against it, through `collides`, and the shaft's left wall no longer blocks the way to the right of the level (#53)
- Playground: a platformer to play, at <https://lkurcak.github.io/auburn/#platformer>, on 2D `move_and_slide`. A box or a ball runs and jumps over a level of tiles, each a box of its own: over the seams, down walls and off them, and under a low ceiling. The canvas draws the tiles it was cast against, the contacts' points and normals, and a trail; slow motion, single frames and dragging the character anywhere show them a step at a time. Its collision code is a dozen lines, which the side panel shows (#52)
- 2D `a.move_and_slide(obstacles, vel, time)` moves a character up to what is in its way and on along it, and gives how far it moved, the velocity it is left with, and what it hit, with normals and points, so a game can tell when it is on the floor. It keeps a skin 1/256 of its size away from the obstacles, as if it were that much bigger with rounded corners, so that it runs over the seams of tiled floors and walls and stays on the floor from step to step. Against the basic shapes the casts of the grown shape are the exact formulas of a ball against a box (#50)
- The casts are `toi`, `cast` and `toi_and_exit`, which `toiae` was, all looking forward from now on. `tttoi` and `tttoiae`, which looked back as if the shape had always moved at `vel`, are gone: a game casts from where the shape was instead. The playground opens older links on the nearest query left (#49)
- 3D `a.cast(&b, vel)` gives a `CastHit`, as 2D's does: `toi`'s time, the contact's normal and a point where the shapes touch, or the shortest way out if they overlap already. Exact for points, balls and boxes but two turned different ways, which go through the ray cast, now with normals and points. The randomized suite checks it against the true contact at 200 times the cases. The ray cast, in both crates, no longer stops at a step that rounding leaves no nearer, which took a near miss for a graze; `toi` is as fast as before (#48)
- Playground: a bullet hell to play, at <https://lkurcak.github.io/auburn/#bullet-hell>. Every bullet is cast against the ship every frame, and the canvas shows what that costs: in Firefox, 2,000 bullets take 5 µs a frame and 45,000 take 106 µs, about 2.5 ns a bullet, of a frame's 1 to 7 ms of CPU at 60 fps. Its collision code is a dozen lines, which the side panel shows (#47)
