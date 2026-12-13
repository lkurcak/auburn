[← Backlog](../BACKLOG.md)

# A 3D capsule's casts against a segment or a capsule turned another way

A capsule against a shape turned another way had no formula of its own (#77): `collides` and
`penetrates` took GJK's distance where its segment is outside a box, and the casts went through
support functions. Since #161, its casts against a box sweep its segment across the box's
faces, edges and corners, and since #163 `collides` and `penetrates` against a box take their
distance, the least of an end's, a corner's and an edge's (`interactions/turned_capsules.rs`, and
`CLAUDE.md` under Design).

What is left are its casts against a segment or a capsule turned another way, which go through
support functions still: `toi` takes 783 ns against a segment and 1040 against a capsule, and
`cast` 930 and 1538, to parry's 1778 and 6354, and 1778 and 6367, under `Transform3d`. Two
segments rounded by their radii touch first at an end of one against the other, a point against
a capsule, by `ball_capsule_touch` in the other's frame, or side on side, where their lines are
nearest between the ends of both, as `side_touches_edges` has a box's edge. `segments_way_out`
has the start. Time it in `segments3d` under `Transform3d`, and check it by 3D's randomized suite
at 1000 times the cases, as the sweep against a box was.
