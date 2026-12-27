[← Backlog](../BACKLOG.md)

# The randomized suites check queries from where a cast ended

The suites (`tests/randomized`) don't draw a query from where a cast had the shapes touch, which is
where a game's next one starts, if it moves by its own casts. That start alone found a 2D ball's `cast`
with a wall's normal on a flat floor, on 1 in 16, which `tests/regressions.rs` holds now, and the 3D box
that moves into a segment (`BACKLOG.md`).

A review of 26 Dec 2026 wrote the check in a scratch copy, on the suites' own `Sample`, `Place` and
`Truth`: `cast`, go to `hit.time`, and from there `cast` with a velocity mostly into the other shape,
`cast` at rest, and a `move_and_slide`. The first two are judged by `contact_error` with
`Within::tolerance`, but for a miss, or a normal along `vel`, where it hardly goes in, as either answer
is right there, and the last by its depth.

With the 2D normal mended in the scratch copy, what still ended inside was a 2D box against a segment
1000 times its size, which isn't traced. In 20,000 runs of ten `move_and_slide`s of a box from within
1 of such a segment, none did by more than the skin (27 Dec 2026), and the suites' `moves` tests, which
hold every move to the exact truth, have none against a segment up to 100 times.

`check::moves` starts from where a move left the shapes, the skin apart, by `check::approaches`' scenes:
an `a` of the base config, and a `b` that is moved to where the two meet near the origin.

The other item on what the suites draw, shapes turned nearly alike, changes the same modules: the two
could go together.
