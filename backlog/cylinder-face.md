[← Backlog](../BACKLOG.md)

# A cylinder on a flat face, by the face

For tarmac's wheels: a wheel on a road is the pair that matters most, and the one that the support
functions do worst. Tried in tarmac with its wheels swept as a `Cylinder3d`, not a ball, by a local
patch, its curb is cleared, and most of its tests that ask for exactness fail, by three things:

- **How large the face is.** The ray cast through support functions stops within 1e-5 of the size of
  the set, which is the larger shape's. On a floor 40 km wide, as tarmac's test yard, a wheel of radius
  0.33 that leans by 1e-6 rad touched 6 cm early. On one up to 2 km wide it is within 3e-7, for leans
  from 0 to 0.1 rad.
- **The normal.** It is off by about 1e-6 rad, where a ball's on a face is the face's own: a parked car
  crept by 6 mm in 10 s.
- **The point.** It is somewhere along the line that the tread touches along, and not its middle, so a
  car on a flat road was turned by what holds it up. A box on a box touches in the middle of what they
  have in common.

And its time: a wheel's `cast` onto a box took 2.7 µs, where a capsule's took 0.15, and onto a `Poly3d`
of 8 points 3.2 µs, to 0.23.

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
