[← Backlog](../BACKLOG.md)

# A normal from an edge or a capsule's side is square to it, in every sweep

A capsule that comes up to a `Segment` or a `Capsule` many times its size, or a box to such a capsule,
can be hit by a normal that leans along the larger one, and the plane across it cuts into the two
(nineteenth review, 1 Jan 2027). It is what #303 mended for a polyhedron's edge, in the two sweeps it
left. The way from a segment's nearest point has a part along the segment, by rounding alone, and it
turns the normal by that over the radius.

By an `f64` scan of 1.2 to 1.8 million hits each, both shapes turned any way, how far the plane cuts in
beyond what the way between their nearest points does, in the mover's skins:

| | over 1/16 | over 1/2 | over 1 | most |
| --- | --- | --- | --- | --- |
| a capsule at a segment 100 times its size | 18% | 2.9% | 0.8% | 4.7 |
| a capsule at a thin capsule 100 times its size | 11% | 0.9% | 0.1% | 2.8 |
| a box at a capsule 100 times its size | 6% | none | none | 0.44 |
| a box at a capsule 1000 times its size | 16% | 2.6% | 0.8% | 3.7, and a tie |

A ball is right against each of them, and so is a capsule against a box: at most 0.4 of a skin, at 100
and 1000 times.

One of them, which should have no part along the segment, and has -4.9e-5, over its 380:

```rust
let end = Vec3::new(0.15027873, 0.43876252, 0.04652564);
let capsule = Capsule::new(-end, end, 1.0);
let at = Transform3d::from_translation(Vec3::new(124.95732, -17.953762, 45.657593))
    .with_rotation(Quat::from_xyzw(-0.33462372, -0.8813829, 0.1257309, -0.30884132));
let end = Vec3::new(154.45058, 89.17218, -65.9197);
let segment = Segment::new(-end, end);
let segment_at = Transform3d::from_translation(Vec3::new(-62.941517, 25.006165, 85.90086))
    .with_rotation(Quat::from_xyzw(-0.6780626, 0.16695741, 0.45257518, -0.5545558));
let vel = Vec3::new(-3.6099749, -7.6437645, 6.8145704);
let hit = capsule.at(&at).cast(&segment.at(&segment_at), vel).unwrap();
hit.normal.dot((segment_at.rotation * end).normalize());
```

## What to do

1. `rounded_segments.rs`, `touching`: each way of the two `EndSide` arms, less its part along the segment
   whose side it is. `turned_capsules.rs`, `first_touch`: by the segment's side and a box's edge, the way
   of `Edge::way_to_side`, which is square to both already; by its side and a corner, less the part along
   the segment; by an end, `out` as it is. Tried in a scratch copy: at 100 times no plane cuts in by over
   0.06 of a skin, and at 1000 times a box's by 0.54 at most, and two segments' by more than a quarter in
   4 of 3.7 million, which are ties by time, too rare to hold them as the other two sweeps do.
2. `held`, in the polyhedron's cast and the box's sweep, at an eighth of the tolerance, not all of it. Of
   15.6 million touches at 1000 times the cases, 1456 are short by more than the tolerance, 1833 by more
   than an eighth, and 1907 by more than a sixteenth: ties, all of them, and rounding begins below that.
   A capsule's move at a polyhedron 100 times its size has a plane more than a skin in 7 times, to 13.
3. The suites' `moves` check allows a hit's plane a rounding of the two shapes' reach over the mover's
   size, `turned` in `hit_error`, which is this very flaw: without it, at 40 times the cases, a capsule at
   a segment 100 times its size fails on 68 of 4000 scenes under `Transform3d` and 24 at `Vec3`, and with
   the change above no built-in pair does, nor a ball or a capsule at a `Poly3d` at 1000 times. So it goes
   for the built-in shapes, and from 2D's suite whole, whose every pair passes without it at 100 times as
   it is. What needs it in 3D is through the support functions: a `Round` at a `Box3d` 100 times its size
   in 2 of 8000, by 4 skins, and a `Pill` in 1.
4. `segments3d`, `polyhedra3d` and `slide3d` before and after, as `CLAUDE.md` says, and a regression test
   for each row of the table, with nudges. Then the line in `DESIGN.md`, The casts, that says which sweeps
   don't do it yet.
