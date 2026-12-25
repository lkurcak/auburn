[← Backlog](../BACKLOG.md)

# A capsule or a ball goes through a slanted `Poly3d`

The first entry of the city's `FRICTION.md`, a bug: `move_and_slide` and `move_and_collide` take a
capsule into some slanted hulls with no hit, and `cast` and `toi` miss them or have them late. It
came with the sweep of a rounded core (#134, 0.7.13), and `main` has it at 0.7.45. The city has a
walker that gets through a tent's side, and two moves that show it, in code.

## Why

`Poly3d` keeps a plane once if its normals match to the bit, so a wall whose corners were rounded
far from its middle keeps two, 6e-5 to 9e-5 rad apart in the city's two. The core enters one's slab
last, and `CoreIn::meets` moves it onto that plane and asks each other slab to hold it as it is.
The twin's plane is there too, to a rounding, so it is past that by 1e-8 to 9e-8, and
`touches_across_tied`, which tries the twin, finds it past the first by as little. So it touches
neither, and goes on to the edges and corners, which it doesn't meet in the middle of a wall.

#168 took the tolerance out of the other slabs, as 1e-5 of the size, over the angle at a sliver's
edge, let the core past that edge. A rounding doesn't, and it is only needed on the side of the
other slab that faces the way the crossed face does.

## What a scratch copy says

Widened there by a few roundings of the polyhedron's size, for a point and a segment alike. Of
moves of 1/60 s that end over 1e-3 in the city's tent's side, or in one of 24 slabs of 4 by 0.5 by
7.4 turned at random with their corners rounded 80 away, by an upright or a turned capsule or a
ball:

| | tent's side, of 47,743 | slabs, of 55,085 |
| --- | --- | --- |
| as it is: cast missed or late | 1228 | 778 |
| as it is: moves in | 560 | 760 |
| widened by 0.5, 1, 2, 4, 8 or 16 `f32::EPSILON` of the size | 0 | 0 |

A box's, a point's, a segment's and another polyhedron's casts against the same hulls are right as
they are, and so are 2D's of a point, a ball, a capsule and a box against 200 such polygons.

## What to do

- Widen it so, in both `meets`, and see that no sliver's edge lets the core past, by 3D's suite at
  1000 times the cases.
- The suites' pool of polyhedra has none of these: add walls whose corners were rounded far off.
- The city's two moves as tests, `polyhedra3d` and `slide3d` timed, and a release, as the city
  waits for it.
