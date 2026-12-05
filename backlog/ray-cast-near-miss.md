[← Backlog](../BACKLOG.md)

# 3D ray cast stalls short of the set

The GJK ray cast (`algorithm/toi.rs`, the same in both crates) can stop short of the
Minkowski difference and take what it reached for the set, or for a miss. At
`AUBURN_RANDOMIZED_SCALE=1000` that was about one case in 300,000 of two checks, both two boxes
turned different ways, the last basic pair that went through it. They have the separating axis
test since #67, so no basic pair goes through it now: only shapes without a formula, as a ball
under an uneven scale, which the randomized suites sample, or a shape of the game's own, which
they don't.

## Fixed in #48

It gave up on the first step that got no nearer. Rounding can make such a step of one that
gets nearer by a little, and the next step would have got on. So it took a near-miss for a
graze (`point_box_near_miss` in `auburn3d/src/algorithm/toi.rs`: a point whose path misses a
box about 3 across by 0.0029, and 6 of 11 million Point–Box3d cases through the ray cast at
200×), and lost the exit of two turned boxes about 1e4 across. Now a step without progress ends
the cast only if it added a point the simplex had, or left the simplex as it was.

## Left at 1000 times the cases

`AUBURN_RANDOMIZED_SCALE=1000` (29 Nov 2026, after #48) found these, which were ignored tests
in `auburn3d/tests/regressions.rs`. Since `toiae` became `toi_and_exit` (#49), that suite draws
other cases, and finds none at 1000×. Both pass for `Box3d` since #67. Through the ray cast,
the second fails still, as `ray_cast_parts_turned_boxes_where_they_do`, ignored: the same boxes
with only a support function, each a `Crate`.

- `turned_boxes_that_overlap_part` (bevy `Transform`), Box3d–Box3d: boxes that overlap now gave
  `None`, where the truth is (0, 0.66). The exit's ray cast reaches the plane through a support
  point 4 units from the ray, still 0.0125 from the set, which is 11.7 across. With that point,
  the simplex would be only about 6e-8 nearer, below f32's resolution, so it drops the point,
  and the next step finds it again. The cast stops 7% past its stall tolerance, 1e-3 of the
  set's size. With the supports in world space, as before #48 and as a `Crate`'s are, this case
  passes.
- `turned_boxes_part_where_they_do` (`Transform3d`), Box3d–Box3d: the exit was 0.4796 where the
  truth is 0.4700, 0.06 further along the path, at a speed of 6.1. It was so before #48 too, and
  is so for two `Crate`s.

Where to look: GJK converges slowly where the nearest point of the set is far from the support
point it keeps finding. A step that adds a point and gets no nearer could try the support
point along a direction between `near` and the ray's.
