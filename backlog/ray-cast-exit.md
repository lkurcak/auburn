[← Backlog](../BACKLOG.md)

# `toi` and `cast` through the ray cast look for the exit

Design has a query compute only what it answers, but through the ray cast, `toi` and `cast` still
look for the exit: `sweep` casts from both sides, over all of time, as the casts before #49
needed, and `toi` drops the exit. A hit from outside needs the entry alone. The exit, or an overlap
test, is needed only when the entry is in the past, to tell shapes that overlap now from shapes
left behind. That is a 2D ball against a polygon, a 2D capsule against a shape turned another way
or a polygon, two 3D polyhedra of more than about 7 vertices each, and any shape without a formula,
as a ball under an uneven scale or a shape of the game's own (API review, #57). In `polyhedra3d`
(#120), two rocks' `toi` takes as long as their `toi_and_exit`, 1.48 µs at `Vec3` (#154), 3.0
times parry's 0.50: since #121, the other flat shapes' pairs with a polyhedron take the separating
axis test, but for two of more than about 7 vertices each.

What to do: have `toi` and `cast` through the support functions, `cores_hit` and the spans behind
`toi`, take the entry first, and the exit, or an overlap test, only where the entry is before now,
so that a hit from outside casts from one side. Then time `polyhedra3d`'s two rocks and
`segments2d`'s capsules turned another way before and after.
