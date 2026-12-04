# 3D `move_and_slide`

As 2D's (#50, #56), for a character in 3D. A game asks for it: the owner's city
(`~/repos/games/city`), whose Downtown walks an upright `Capsule` 1.8 tall, of radius 0.3,
through some 6,200 boxes that don't turn: the ground, a raised sidewalk per block, buildings,
trunks and poles. Without one, it slides on `cast` and `penetrates` itself, in
`concepts/downtown/src/body.rs`, about 260 lines without the tests, and logged what got in the way
in its `FRICTION.md` (4 Dec 2026, against `d3fd704`, #86). It isn't blocked: its sliding works, and
takes auburn3d by a `rev` of `main`, so it can try this from the commit that merges it, before
any release.

## What it is

- `Collider::move_and_slide(obstacles, vel, time)`, giving a `Slide` of `SlideHit`s, in a
  `slide` module: the same names, fields and docs as 2D's, and in the prelude where 2D's are.
- The skin, the step back after a hit, what counts as touching on a step too short to reach the
  skin (#56), and moving out of what it starts in first: as 2D's, by the same fractions.
- Two obstacles: where 2D stops, sliding along one into another it hit before, 3D goes on along
  their crease, the cross product of their normals, and stops if that goes into a third. The
  city's `clip` does that, and stops on a third hit.
- The grown pairs: a point and a ball take the skin as their radius, as in 2D, and a capsule on
  its radius. A box grown by the skin is a box rounded by it, `Form::Rounded`, which 3D has had
  since capsules (#77). Each pair whose grown forms have exact casts takes them; the rest go
  through the support functions with the skin added to the moving shape's rounding, as in 2D.
  The city's capsule against boxes that don't turn has to be one of the exact ones.

## What the city found, for it to settle

- **A rounded bottom on an edge.** A capsule standing on the edge of a curb, its center past it,
  touches it with its rounded bottom, at a slant: a normal of about (0, 0.52, 0.85) on a curb
  0.15 high. Gravity, slid along that, carried the body back off the curb every step, so it never
  got up one. The city moves the fall straight down and stops at the first hit (its `sweep`).
  2D has the same with a ball or a capsule character, as its platformer's is a box. Whatever the
  answer, a game splitting its move, a move that stops rather than slides, or something else, it
  is the same in 2D and 3D. The Decisions say a character controller is a layer above, and a
  parameter comes with a game that needs one: the city is one. If it changes 2D's
  `move_and_slide`, that breaks the API, and only the playground calls it (arena-game is on
  0.3.3, and the platformer doesn't).
- **Steps.** The city walks up a curb by going up, across and down again, and keeps that if it
  got further. It tries a step only when a hit was steep, read from the hits' normals. A
  `Slide::hits` with their normals, as 2D's, lets a game build that on top: a test that does it
  shows it.
- **Hits it is leaving.** A cast from touching gives a hit at 0, moving away or along, as
  documented: touching counts as overlapping. So a loop that casts from where its last hit left
  it has to drop the hits whose normal its move doesn't go into (the city's `goes_into`).
  `move_and_slide` does that inside, as 2D's does. The `cast` docs, in both crates, say so: a
  shape that touches another and moves away, or along it, still hits it at 0, so compare
  `normal` with `vel`, or move by `move_and_slide`.

## Done when

- 2D's `tests/slide.rs`, in 3D, with a crease, a corner of three walls, and the city's curb.
- The city's wanderer passes against it: a body walks 20,000 steps of 1/60 s through a generated
  city, turning at random and jumping now and then, and never ends up more than 1e-3 inside
  anything, by `penetrates`. Its generator is the city's own, so the test takes a grid of boxes
  of its own, with curbs, walls and posts. In the city's release build, its own sliding takes
  about 10 ms for the 20,000 steps, a few casts against some 20 boxes each.
- The owner hears it has landed, with the commit, as the city's backlog has replacing its own
  sliding with this under Later.
