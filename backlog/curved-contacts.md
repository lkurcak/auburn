[← Backlog](../BACKLOG.md)

# Contacts at a curve: the rest

A game's own ball's or capsule's `cast` finds the normal at a curve by Newton's method on where
the support points are, and the way out where the shapes overlap now by Newton's method on how
the normal where `a` leaves turns from it (`CLAUDE.md`, Contacts at a curve). At 100 times the
cases, 3 contacts of 2.1 million are wrong in 3D, where 187 were, and 9 of 1.9 million in 2D,
where 358 were. The pairs they fall in stay in the ignored `cast::curved_contact` tests: in 3D,
a `Round` against a box and a polyhedron, and in 2D, a `Round` against a polygon, a segment, a
capsule and a `Pill`.

## What the suites find

- **From 1e4 away, at rest**: 3D's `Round` against a box 2, and 2D's `Round` against a polygon 3,
  a segment, a capsule and a `Pill`, put the point 2.9e-2 to 4.6e-2 from where the shapes touch,
  where the check allows about 2e-2. The one traced, a `Round` against a box, is a tie: along the
  box's side the exit lands on the side, a local least of how far `a` goes, and the way out the
  truth takes, 0.018 rad away at the box's corner, is shallower by 1e-4, below the 1e-3 to which
  the support points are rounded there, while the points where the two touch are 3e-2 apart.
- **From 1e4 away, moving**: 2D's `Round` against a capsule, 2.9e-2 off.
- **Nearby, moving**: 2D's `Round` against a capsule, 3e-3 off, as 3D's was beside a capsule's
  end, before `align` took the curve behind it.
- **Tiny, at rest**: 3D's `Round` against a polyhedron, whose way out is 4.8e-7 deeper than the
  shortest, where the check allows about 4e-7.
- **Huge, moving**: 2D's `Round` against a `Pill`, with the point 25 from where they touch, at
  shapes 1e4 across.

## What to try

- The check at rest from far away could call a contact too close to call where two ways out are
  within the slack of each other's depth, as the moving casts' check does a path no deeper than
  twice the slack, or take the point along either. A fix to the cast would have to find the way
  out to better than the support points' rounding.
- Trace 2D's `Round` against a capsule nearby, and the huge `Round` against a `Pill`.
- Un-ignore what passes at 100 times, and move the pairs into `own_contact_pairs`.
