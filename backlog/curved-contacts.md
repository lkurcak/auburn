[← Backlog](../BACKLOG.md)

# Contacts at a curve, through the support functions

Where a shape that goes through its support function alone is curved, as a game's own ball or
capsule is, or a ball under an uneven bevy scale, `cast` puts the point where the shapes touch
along the curve from where it is, and turns the normal by as much over the curve's radius. Both
randomized suites sample a game's own ball and capsule, `Round` and `Pill`, by their support
functions and nothing else, since 3D's ray cast takes a sliver's normal from its short edge:
their `toi`, `toi_and_exit`, `collides`, `penetrates` and `far` tests pass at 20 times the cases,
and 3D's at 100, but `cast` passes at 100 times only for a `Pill` against a point, a segment or a
polyhedron, in 3D, and a `Round` against a point or a `Round`, or a `Pill` against anything but a
ball or a `Round`, in 2D. The rest are in the ignored `cast::curved_contact` tests.

## What the suites find

At 20 times the cases, 6000 casts each:

- **3D**: a `Round` against a box, 800 wrong under `Transform3d` and 346 at `Vec3`, a polyhedron
  664 and 314, a `Pill` 253 and 95, and a segment 149 and 22, and a `Pill` against a `Round` 275
  and 107; a `Round` against a capsule up to 12, and against a ball, a `Round`, and a `Pill`
  against a ball, a capsule or a `Pill`, 1 or 2. At rest, a `Round` against a box 219 to 232,
  against a polyhedron 209 to 235.
- **2D**: a `Round` against a box 741 under `Transform2d` and 436 at `Vec2`, a polygon 584 and
  298, a `Pill` 380 and 194, a segment 324 and 136, and a `Shape2d` 222 and 120, and a `Pill`
  against a `Round` 423 and 184; at rest, 81 to 291 of each.

At 100 times, 30,000 casts each, 3D's `Round` against a point fails 1 or 2, and a `Pill` against a
box 1, where the shapes overlap now: a point 2.3 deep in a `Round` of radius 2.6 goes out along a
normal whose plane cuts 2.3e-3 into them. 2D's `Round` and `Pill` against a ball fail 1 or 2,
moving, 1e4 from the origin, with the point 2.9e-2 to 3.4e-2 along the curve from where they
touch, where the check allows 2.9e-2.

At sizes about 1, where the check allows 2e-3, the point is on both shapes to 1e-5, and the plane
across the normal cuts into them by no more, but the point is 2.1e-3 to 7.5e-3 from where they
touch. A ball meets a face within 1e-5 over a patch of about √(2 · 1e-5 · R) across, 4.5e-3 for a
radius of 1. The truth checks the point only where a point or a ball touches, so a `Pill`'s end
against a box passes the check by that, not by being right.

## Why

- **Moving**: with no radius to round the set by, `Reached::hit` takes the normal of the ray cast's
  last separating plane, and the point from its simplex where the ray stopped, within the ray
  cast's tolerance of the set, 1e-5 of its size. At a curve, a plane that close is off by about
  the square root of that over the radius. A set with a radius settles on the core's nearest point
  first, which is exact where the core is a polytope, and as good as the plane where it is curved:
  a `Pill`'s point against a capsule came 7e-3 outside the `Pill` and as far inside the capsule.
- **Overlapping now**: `cast` takes EPA's way out, which stops once the penetration it has found is
  within 1e-5 of the polytope's size of the closest face: on a curve, the face's normal is off by
  the square root of that, as `penetrates`' is, up to 3e-3 rad in 2D, within its check's slack.

## What to do

- Stop where the support point along the normal is within the tolerance of the point found, in
  position, not where the distance is: on a curve, a normal off by θ moves the support point by
  the radius times θ. For `cast` alone, as `toi` and `toi_and_exit` answer only the time, which is
  good already; and for EPA's way out in `cast` and `penetrates`.
- `penetrates` of a pair without a formula takes the whole support functions to GJK and EPA, a
  built-in ball's curve too, where `cast`'s way out takes its center and its radius: it could go
  so too.
- Time `cast` of the two rocks in `polyhedra3d`, and of a 2D capsule against a turned box in
  `segments2d`, whose cores are polytopes, where the test should stop at once.
- Un-ignore what passes, and move the pairs into `own_contact_pairs`.
