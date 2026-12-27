[← Backlog](../BACKLOG.md)

# The randomized suites check moves, and queries from where a cast ended

`move_and_slide` and `move_and_collide` are what a game calls most, and nothing holds them to the
exact truth:

- The suites (`tests/randomized`) have no module for them.
- `tests/slide.rs`' random scenes judge whether a move ended inside by auburn's own `collides`, which
  was itself wrong for capsules that lie along each other until #254.
- 3D's scenes have no segment, no `Poly3d` and no shape of a game's own, and 2D's have balls and boxes
  alone. In both, the obstacles are about the size of what moves.

Nor do they draw a query from where a cast had the shapes touch, which is where a game's next one
starts. That start alone found a 2D ball's `cast` with a wall's normal on a flat floor, on 1 in 16,
which `tests/regressions.rs` holds now, and the 3D box that moves into a segment (`BACKLOG.md`).

## What a scan of them found

A review of 26 Dec 2026 wrote both checks in a scratch copy, on the suites' own `Sample`, `Place` and
`Truth`, in under 300 lines a crate.

1. **Moves.** A ball, a box and a capsule, each against every shape with a width or a length, and a
   game's own: an obstacle 1, 10, 100 or 1000 times larger, the mover set back from where its path
   meets it by up to three times its own half width, by the truth's `sweep`, and moved along that
   path. A `move_and_collide`, and then ten `move_and_slide`s on from there, by the truth's `depth`
   where each ends:
   - it isn't inside, by more than 1e-7 of its own size;
   - it has a hit wherever the truth has the path meet the obstacle within the step;
   - it stops within the skin and the step back of the obstacle, and the casts' tolerance, 1e-5 of
     the larger shape's size: that is up to 5 skins at 100 times, and 42 at 1000;
   - its normal cuts no more than half a skin and that tolerance into the two.

   On 0.7.45, 5,000 a pair found the capsule that went through a `Poly3d`, which the city had to find
   (#241): 1 went through, and 15 slides ended inside. On 0.7.49, no `move_and_collide` ends inside or
   goes through, in 2D or 3D, at 20,000 a pair, nor with the two turned alike, to within 1e-8 to
   1e-1 rad. Scenes of eight `Poly3d`s found nothing, 400,000 moves on 0.7.49, and none on 0.7.45
   either: single approaches near a surface are what finds these.
2. **From touching.** `cast`, go to `hit.time`, and from there `cast` with a velocity mostly into the
   other shape, `cast` at rest, and a `move_and_slide`. The first two by `contact_error` with
   `Within::tolerance`, but for a miss, or a normal along `vel`, where it hardly goes in, as either
   answer is right there, and the last by its depth.

With the 2D normal mended in the scratch copy, what still ended inside was a 2D box against a segment
1000 times its size, which isn't traced. In 20,000 runs of ten `move_and_slide`s of a box from within
1 of such a segment, none did by more than the skin (27 Dec 2026).

A `Poly2d`'s skin goes by the box around it as it is turned: the scan had it unturned, and counted
stops as wrong that aren't.

The other item on what the suites draw, shapes turned nearly alike, changes the same modules: the two
could go together.
