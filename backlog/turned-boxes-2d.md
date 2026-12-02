# 2D boxes turned different ways, by a test of their own

From the second review. Two 2D boxes turned different ways go through the separating axis test
that polygons go through: `separating_axes` in `auburn2d/src/interactions/cast.rs`, and
`separating_axes_overlap` and `separating_axes_penetration` in `generic.rs`. A closure is
handed each of the four axes, and each axis matches on both shapes' `Form` for their spans.
3D's test of two turned boxes (#67, `auburn3d/src/interactions/separating_axes.rs`) works in
`b`'s frame, three axes at a time, and takes 1.3 to 1.6 times 2D's time for fifteen axes to
2D's four.

ns, with the pairs in an order the branch predictor can't learn (#70, 2 Dec 2026, at a load of
1.2 to 3):

| two turned boxes | 2D, 4 axes | parry, 2D | 3D, 15 axes |
|---|---:|---:|---:|
| `collides` | 28.0 | 35.8 | 36.2 |
| `penetrates` | 55.6 | 237 | 84.6 |
| `toi` | 85.4 | 327 | 139 |
| `cast` | 140 | 330 | 221 |
| `toi_and_exit` | 83.3 | 475 | 141 |

With the pairs in turn, `toi` took 44 ns before #43 and #46, and 39 since. In #32, it took 1.35
times as long as the casts written for two boxes that it replaced, which are gone.

- A test of their own, as 3D's: in `b`'s frame, where `b`'s axes are X and Y and its span along
  each is its half size, and `a`'s two axes are `a`'s rotation after the inverse of `b`'s, both
  worked out at once. A box turned as the other is keeps its formula.
- Out of line, as 3D's, and reached where they go now, so that the basic pairs' code is as
  it was: diff their loops' assembly with `main`'s, as #67 did.
- `cast` takes 1.6 times `toi`'s time, in 2D as in 3D, as its point works out the boxes again:
  look at it once the test is in.
- Polygons keep the polygons' test, in the world from `b`'s anchor. 2D has no cross products of
  edges, so that frame is as exact as `b`'s would be (`CLAUDE.md`, Design), and in `b`'s frame
  a polygon's vertices would turn on every call.
