[← Backlog](../BACKLOG.md)

# A cylinder on a flat face, by the face

For tarmac's wheels: a wheel on a road is the pair that matters most, and the one that the support
functions do worst. In tarmac, by a local patch, with its wheels swept as a `Cylinder3d` and not a ball,
39 of its 93 car tests fail, most of which ask for exactness. A curb there wasn't tried yet. Three things
are inexact, and which test fails by which isn't sorted out:

- **How large the face is.** The ray cast through support functions stops within 1e-5 of the size of
  the set, which is the larger shape's, before it touches. A wheel of radius 0.3 that comes down with a
  tenth of its speed or half of it sideways hits up to 0.2 mm early on a floor 20 m wide, 1.4 mm on one
  200 m wide, 1.3 cm on 2 km and 18 cm on 40 km, as tarmac's test yard is, by 2000 casts each. It is
  never late by more than 4e-7, and straight down, it is as exact as a ball. A move stops as far off.
- **The normal.** It is off by about 1e-6 rad, where a ball's on a face is the face's own. A parked car
  crept by 6 mm in 10 s.
- **The point.** It is somewhere along the line that the tread touches along, and not its middle, and
  what holds a car up there turns it. With the force put below the middle of the hub instead, 34 tests
  failed. A box on a box touches in the middle of what they have in common.

And its time: a wheel's `cast` onto a box took 2.7 µs, where a capsule's took 0.15, and onto a `Poly3d`
of 8 points 3.2 µs, to 0.23.

`tests/cylinders.rs` holds a slanted cast to 1e-5 of the floor's width: hold it to a rounding then.

## What to do

A cylinder's furthest point against a face's normal is one formula, so when it meets the face's plane is
too. Of the faces that the path goes into, the last one it meets is as early as the two can touch. If the
cylinder touches that plane, then, within the face, that is when they touch, by the face's own normal, and
no search is needed. What touches is the rim's lowest point, or where the cylinder doesn't lean, the line
along its side or its flat side: the middle of the part of it within the face. Only where it is beside the
face, over an edge or a corner, do the support functions have to say.

`toi`, `cast` and `toi_and_exit` have to take the same time, to the bit, and `move_and_slide` the same
with the face moved out by the skin. The way out of a face, for `penetrates` and a cast that starts
inside, is the same formula, kept only where no other way is shorter.
