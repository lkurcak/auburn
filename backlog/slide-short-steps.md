# `move_and_slide` misses the floor on short steps

`Slide::hits` is how a game tells that its character is on the floor, and
[the module's docs](../auburn2d/src/slide.rs) say a character standing on a floor "hits it on
every step that pulls it down". On a short step, it doesn't.

After each hit, `move_and_slide` steps back 1/16 of the skin, so a character at rest stands
that far outside the skin. A step that pulls it down less than that doesn't reach the skin, so
it hits nothing. From rest, gravity `g` pulls it `g·dt²` in a step of `dt`, and the step back
is 1/4096 of the shape's size: it misses the floor whenever `g·dt²` is less than that.

Measured, a box with half size (0.4, 0.75) under gravity 50, standing on one floor box, over
1,000 steps once it had settled:

| Step              | Steps that missed the floor |
| ----------------- | --------------------------- |
| 1/480 s or longer | none                        |
| 1/960 s           | 500                         |
| 1/1920 s          | 750                         |
| 1/3840 s          | 875                         |

For that box, steps shorter than about 1/700 s miss. A game meets it if it steps by its frames
and runs fast, or slows time by shrinking its steps. The playground's platformer did both
before #53, and its floor contacts flickered in slow motion. It steps at a fixed 1/240 s now,
so it no longer shows the bug.

## To do

- A regression test in `auburn2d/tests/slide.rs`: a character standing on the floor hits it on
  every step, down to steps of 1/10,000 s.
- Ways to fix it, to weigh:
  - Detect hits with the shape grown by the skin and the step back, and rest at that same
    distance. A shape at rest then touches what `vel` goes into on the next step, however
    short, at time 0. The overlapping branch would have to move it out to the rest distance,
    not a step back further each time, and the seams must still not catch.
  - After the move, also count as hits what the shape ends within the rest distance of, if
    `vel` went into it. It costs a pass over the obstacles.
- The 3D `move_and_slide` under Later should do the same.
