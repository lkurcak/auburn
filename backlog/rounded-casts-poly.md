[← Backlog](../BACKLOG.md)

# A ball's and a capsule's casts against a polyhedron

The eighth review found where a game of the owner's spends its time in auburn: the city's walker,
an upright capsule, walks its Highlands on a `Poly3d` prism under each triangle of the land's
heights (city #43, its `FRICTION.md`, "Slopes"). Its casts against them go through support
functions, the ray cast of `algorithm/toi.rs`, as #123 left them, where its `collides` and
`penetrates` take the separating axis test of the capsule's segment, and GJK's distance where that
is outside.

## What it costs

- In the city, at 0.7.9: a capsule's cast against a prism takes 1,264 ns, to 39 against a box,
  its `penetrates` 549, and `move_and_slide` against one prism 4.4 µs. A step of the walker on
  the land takes some 18 µs, to 0.5 among Downtown's boxes: 30,000 steps of the Highlands'
  wanderer take 532 ms, on 0.7.11 as on 0.7.9, as #131 left these casts out of line.
- In `polyhedra3d` (#123), at `Vec3`: an upright capsule's `toi` against a ramp takes 1137 ns,
  `cast` 1594 and `toi_and_exit` 1154, and against a rock 1263, 1809 and 1286, 0.31 to 0.78 times
  parry's time. A ball's `toi` takes 797 ns against a ramp and 756 against a rock, and `cast`
  1040 and 966. A point's `toi` against a ramp takes 53 ns and a box's 252, by the separating axis
  test, and in `segments3d` an upright capsule's against a box 26.9, by the formula.

## What to do

- Find where the time goes first: how many iterations the ray cast takes against a prism of six
  vertices, and what each costs, in `target/loops` and by `perf`.
- A test of their own, as #123's for `collides` and `penetrates`: the separating axis test of the
  core, swept, by the sweeps two turned boxes and a polyhedron's other pairs take, with each
  span widened by the radius, gives the moment the core reaches the polyhedron grown along each
  axis. Where they meet on a face, as a walker comes down onto a slope, that is when they touch.
  At an edge or a corner, the grown polyhedron is rounded, so it is too early: from there, the
  distance between the core and the polyhedron, GJK's, as #123's way out takes outside, says how
  much further, as a ball's formula against a box meets its rounded edges.
- `slide3d` could take a floor of prisms beside its tiles, so that `move_and_slide` on a slope
  has a benchmark of its own.
- The randomized suite's truth already sweeps a ball and a capsule against a polyhedron (#126).
