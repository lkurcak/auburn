[← Backlog](../BACKLOG.md)

# A rounded shape's contact from far away

Boxes, segments, polygons and polyhedra take a far cast's contact again from nearby since #227, by
`from_nearby` in 3D and `hit_from_far` in 2D, as its time is good only to a rounding of how far it
came. A pair with a ball, a capsule or a game's own shape doesn't, and `check::far` holds its times
alone.

## What is wrong

With the contact held in every pair, by taking out `check::far`'s test of the radii, 83 rounded
contacts are past the slack at 200 times the cases, three in four of them from 1e5 away and all but
one from 1e4 or more: by up to 5.6 times it, with the plane across the normal up to 0.3 into the
shapes. The one, a capsule on a polyhedron from 100 away, is 1.08 times past it:

| | wrong | after |
| --- | --- | --- |
| a game's own shapes, in 2D and 3D | 48 | 0 |
| 2D's ball and polygon, by their own types or a game's enum | 14 | 0 |
| 2D's ball or capsule against a box or a point, by a formula | 2 | 2 |
| 2D's point and capsule held in `Shape2d`s, by a formula | 1 | 1 |
| 3D's capsule against a box turned another way, or a segment | 17 | 0 |
| 3D's capsule against a polyhedron | 1 | 0 |

## What the sixteenth review tried

"After" is a scratch copy that takes the contact of each again from one size short of where they
touch, once the path there is more than 4 sizes long, as #227 does, and the time from the far cast:

- Through the support functions (`hit_by_forms` and `hit_by_cores`), by `a`'s core measured from
  `origin - shift`, so that nothing is rounded where the cast starts. A game's own shape comes right
  only with [its support points from its own origin](own-shapes-origin.md) too, which goes first:
  at 20 times the cases, 3 of theirs are wrong as it is, 6 from their own origin alone, 2 from
  nearby alone, and none by both.
- 3D's sweeps of a capsule's segment, `Turned` and `Segments` in `capsules.rs`, by the form moved,
  and `rounded_cast` in `polyhedra.rs`, by the core moved, as `Placed` has it.

The three left are by the basic pairs' formula, or the same against a rounded box: at a corner, the
normal is off by the path's rounding over the radius, 8e-3 over 0.22. A second look from nearby
there would be a branch on the hot path, for a contact from 1e4 away or more: leave them.

## What to do

- Take each of those again from nearby, `#[cold]` and out of line, asked only once they touch, as
  Design's casts from far away says. Time the capsules' casts, `segments3d` and `polyhedra3d`, and
  `own2d` and `own3d`.
- Hold every pair's contact in `check::far`: a formula's normal at a corner to its slack over the
  radius too. Count at 20 and at 1000 times the cases.
