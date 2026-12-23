[← Backlog](../BACKLOG.md)

# A rounded shape's contact from far away

`check::far` holds `cast`'s contact where neither shape is rounded. With a ball, a capsule or a
game's own shape, it holds the times alone, as before: at 20 times the cases, 4 of the 980,000
contacts of such pairs from 1000 away or more are past the slack that the others are held to,
none of them past three times it, and the same 4 before the separating axis tests took their
contact again from nearby.

| pair | from | the point |
| --- | --- | --- |
| 2D `Ball`–`Poly2d` under a `Transform2d` | 1e4 | 1.5e-2 from where they touch |
| 2D `Round`–`Capsule` under a `Transform2d` | 1e5 | 0.13 from where they touch |
| 2D `Round`–`Shape2d`, a capsule, under a `Transform2d` | 1e5 | 1.2e-2 inside the capsule |
| 3D `Round`–`Poly3d` under a `Transform3d` | 1e4 | 1.5e-2 from where they touch |

## Why, for the first

A ball of radius 4.80 lands on a side 0.237 long of a polygon, from 1e4 away, square on. The
normal is 2.8e-3 rad from the side's, which the plane across it doesn't show, as the side is
short, and the point, the ball's center less the radius along the normal, is that times the
radius along the side from where they touch.

The support functions' cast measures both cores from `b`'s anchor, so the set of the moves
that put `a` onto `b` is 1e4 from the origin, and each of its support points, the ball's
center less one of the polygon's corners, is rounded to 1e-3 on its own: a side 0.237 long
turns by up to 4e-3 rad. `Sweep` starts the ray where the path enters the set's slab, but the
set stays where it is.

## What to try

- Cast the offset between the anchors against the set of the cores about their own anchors:
  `Form::core` takes an origin for each shape, and the ray starts at `a`'s anchor less `b`'s,
  moved to where the path enters the slab, so that one rounding of how far it came moves the
  whole set. All three casts take the same entry, so `toi` and `toi_and_exit` change with it:
  time them, `own2d`, `own3d` and a ball against a polygon.
- A game's own shape gives its support points in the world, `transformation.apply` of the
  shape's own, each rounded where the shape is: nothing auburn does after that brings them back.
  `Transformation2d` has no way to turn and scale a point without moving it. Whether a method
  for that is worth a break of the API is the next breaking release's to say.
- Then hold their contact in `check::far`, by taking out its test of the radii, and count at
  20 and at 1000 times the cases.
