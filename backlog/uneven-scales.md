[← Backlog](../BACKLOG.md)

# No check casts a ball or a capsule under an uneven scale

The steps at a curve are for two kinds of core: a game's own shape, and a ball or a capsule
under a transformation that stretches it (`CLAUDE.md`, Contacts at a curve). The suites draw
the first, `Round` and `Pill`, against every shape. They never draw the second: `sample.rs`
gives bevy's `Transform` one number for its scale, `Vec3::splat(scale)`, so the `cast::bevy_*`
tests run none of the steps, by a count in a scratch copy, and only hand-written tests stretch a
ball (`uneven_scale_*` in `tests/regressions.rs`, `bevy_transform_stretches_a_ball` in
`tests/casts.rs`). A stretched ball is not a `Round`: its curve's radius changes along it, up
to its longer half axis squared over the shorter.

## What the fifteenth review measured

A scratch test in 3D, with no truth of the suites': a `Ball` under a `Transform` with a scale
for each axis, each 1 three times in ten and otherwise up to `most` or down to its reciprocal,
cast at a box, a stretched box, a stretched ball and a stretched capsule, 20,000 of each, with
radii and positions as the `base` tests draw them. Against a box there is a truth: in the frame
where the ball is round, the box is a parallelepiped, and its point nearest the ball's center is
the least of a quadratic over a box, found by trying every set of its faces.

| `most` | contacts with a truth | point more than 2e-3 off | worst point | worst normal, rad |
| --- | --- | --- | --- | --- |
| 1.5 | 39,183 | 0 | 3.5e-4 | 1.1e-3 |
| 3 | 39,506 | 0 | 1.8e-3 | 7.8e-4 |
| 10 | 39,848 | 404 | 1.8e-2 | 3.8e-2 |

Up to 3, the suites' own range of scales, nothing is past their slack of 2e-3, though the
worst point is within a tenth of it. Up to 10, shapes up to 20 across, 1.0% of the points are
past it. Every cast's time was `toi`'s, and no way out was longer than the least reach found by
trying 3000 directions, by more than the slack and 1% of it.

The ways out have a truth with no `Geometry`: the least reach near one, by a search from it on how
far both shapes reach along a direction, exact in `f64`. By that, of a stretched ball against a box,
a stretched ball and a stretched capsule, 50,000 ways out at each `most`, 5 of 150,000 are more than
1e-2 rad off, up to 1.7e-2, since Newton's method on the turn went, where none was, and none reaches
more than 2.3e-4 past the least, as before. At 1e4 from the origin, none of 49,000 is, where 261
were: such a shape is measured from its own origin too.

## What to do

- Draw bevy's `Transform` with a scale for each axis in both suites, for a ball and a capsule
  at least, with a truth for them: a stretched ball is an ellipsoid, and a stretched capsule
  the hull of two, which the truth's `Geometry` has no kind for. A box or a polyhedron is
  still one under such a scale.
- Then how far the stretch may go before the contact is past the slack, and whether the docs
  should say.
