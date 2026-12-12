[← Backlog](../BACKLOG.md)

# A 3D capsule against a box, a segment or a capsule turned another way

A capsule against a shape turned another way had no formula of its own (#77): `collides` and
`penetrates` take GJK's distance where its segment is outside a box, and the casts went through
support functions. Since #PRNUM, its casts against a box sweep its segment across the box's
faces, edges and corners (`interactions/turned_capsules.rs`, and `CLAUDE.md` under Design), and a
face of the box that has the segment more than the radius beyond it answers `collides` and
`penetrates` at once. What is left, in order, each timed in `segments3d` under `Transform3d` and
checked by 3D's randomized suite at 1000 times the cases, as the sweep was:

- `collides` and `penetrates` against a box, by the distance's formula, in
  `capsules::segment_cuboid_way_out`. Where no face of the box parts them at once and the segment
  doesn't cross the box, they take GJK's distance: 259 and 257 ns, to parry's 383 and 3078. That
  distance is the least of two kinds, each of which the sweep already has at a moment: each
  end's from the box (`outside_aabb`), and the segment's from each of the box's twelve edges, as
  two segments' nearest points, each kept to its own, the four edges along an axis at a time,
  which takes in the corners. `cast` gains most: 43% of `segments3d`'s pairs overlap at the
  start, where it takes that way out and then the box's point nearest the segment
  (`segment_cuboid_point`, #157), by GJK twice, so it takes 468 ns, to `toi`'s 128. The formula
  gives both points at once. `move_and_slide`'s start takes the way out of each obstacle too,
  and on `slide3d`'s ramp of 16 turned boxes the capsule's move takes 2.41 µs, to the ball's
  0.77.
- Its casts against a segment or a capsule turned another way, which go through support
  functions still: `toi` takes 783 ns against a segment and 1040 against a capsule, and `cast`
  930 and 1538, to parry's 1778 and 6354, and 1778 and 6367. Two segments rounded by
  their radii touch first at an end of one against the other, a point against a capsule, by
  `ball_capsule_touch` in the other's frame, or side on side, where their lines are nearest
  between the ends of both, as `side_touches_edges` has a box's edge. `segments_way_out` has
  the start.
