[← Backlog](../BACKLOG.md)

# Contacts at a curve, by where the support points are

Where a shape that goes through its support function alone is curved, as a game's own ball or
capsule is, or a ball under an uneven bevy scale, `cast` finds the normal by distances: GJK's
nearest point from 1e-2 of the set's size outside where the ray reached it, and where the shapes
overlap now, EPA's way out, taken on to the normal where `a` leaves along it. At a curve, a
distance changes by the radius times half the square of how far the normal is off, so a rounding
of the support points leaves the normal off by the square root of twice that over the radius,
and the point along the curve by that times the radius (`CLAUDE.md`, Contacts at a curve).

## What the suites find

At 100 times the cases, 30,000 casts of each pair under each transformation:

- **From 1e4 away** (`far`), where the support points are rounded to 1e-3: the point is 3e-2 to
  5e-2 along the curve from where the shapes touch, where the check allows about 1.6e-2. 3D: a
  `Round` against a polyhedron 54, a box 13, a capsule 12, a segment 4, a `Pill` 1, and a `Pill`
  against a `Round` 5. 2D: 32 to 85 of each `Round` pair, and 46 of a `Pill` against a `Round`.
- **Nearby**: up to 3e-3 off where the check allows 2e-3, 1 to 10 of each 3D pair in the ignored
  `cast::curved_contact` tests, the most for a `Pill` against a ball, 17, and a `Round` against a
  capsule, 17, and 2 of a 2D `Round` against a capsule. A `Pill` against a ball has a radius to
  settle by, from the ray's point, and its side stalls GJK, whose points come from both ends.
- **Huge**, where the shapes are 1e3 across and overlap deep: a few with the point 5e-2 of their
  size from where they touch, and the plane across the normal cutting 2e-4 into them.

## What to try

- Newton's method on where the support points are, which a rounding leaves off by itself over
  the radius rather than its square root: a step turns the normal by how far the face along it
  misses the point over how fast the face moves across the normal, less the depth, which two
  support points tilted either way measure. Tried and worse: the face, found again by each point
  of the simplex along the normal tilted toward its own support direction or toward where it
  lies, collapsed to one end of a capsule's side or one corner of a polyhedron's face wherever the
  tilt was less than how far the normal was off along the flat way. The face has to come from
  GJK's points along the flat ways, and Newton's step only across them.
- The support point of each shape apart: where one of them is strictly convex, its point is its
  support point along the normal, with no combination of stale ones.
- Un-ignore what passes at 100 times, and move the pairs into `own_contact_pairs`.
