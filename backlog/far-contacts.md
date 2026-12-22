[← Backlog](../BACKLOG.md)

# A cast's contact from far away

`check::far` casts `a` through `b`'s middle from 10 to 1e5 away and holds the times: the depth
at `toi_and_exit`'s entry and exit, by the truth, and `cast`'s time to the entry's. It never
looks at `cast`'s normal or point, and no other check casts from more than a few sizes away:
`Config::FAR` puts the shapes 1e4 from the origin, next to each other. The fifteenth review
held the contact too, in a scratch copy of both suites, at 20 times the cases.

## What it found

Each contact is held to the cast check's tolerance and the `far` tests' slack together,
`cfg.tolerance() + allowed`: 3e-3 from 1000 away, 1.2e-2 from 1e4 and 9.7e-2 from 1e5. The
plane across the normal is within it everywhere, but for one of 2D's from 1e5. The point is
not, where both shapes have corners:

| | contacts | point past the slack | past 3 times it | from 1e3, 1e4, 1e5 |
| --- | --- | --- | --- | --- |
| 3D, from 10 and 100 | 336,340 | 1 | 1 | |
| 3D, from 1e3 to 1e5 | 568,932 | 2028 | 1722 | 197, 863, 968 |
| 2D, from 10 and 100 | 570,631 | 0 | 0 | |
| 2D, from 1e3 to 1e5 | 913,269 | 400 | 216 | 6, 63, 331 |

In 3D, by pair, of about 6000 contacts each, 2000 from each of the three distances: two
polyhedra, 352 under a `Transform3d` and 295 at `Vec3`, the point up to 4.3 outside `a`; a
polyhedron and a segment, either way round, 253 to 340, up to 5.9; a polyhedron and a box, 36
to 46, up to 3.0; a box and a segment, 4 to 15, up to 1.4; two turned boxes, 13, up to 1.0. A
game's own shapes are right but for one `Round` against a polyhedron, 1.5e-2 off, and no pair
with a point, a ball or a capsule is past the slack. In 2D, at both placements together: two
polygons, 56, a polygon and a box, 69, up to 4.65 outside `a`, a polygon and a segment, 49, two
boxes, 11, a box and a segment, 16, and the rest of the 400 the same shapes held in a `Shape2d`
or a game's enum; four pairs with a ball or a capsule have one each, just past the slack.

Two cases, each from 1000 away at positions alone, with the shapes in their own frames:

- 2D, two `Poly2d`s. `a` is `[(1.3359852, 0.8682797), (-1.3451822, -1.1583073), (-0.5869959,
  -1.986068), (1.6763892, -1.0719202)]` at `(-510.39124, -860.4668)`, `b` is `[(-1.0040864,
  -0.09527311), (-0.51817524, -0.626955), (-0.17928486, -0.7793918), (-0.05867344, 0.23177871)]`
  at `(-0.36956072, -0.40415907)`, and `vel` `(3.922586, 6.6279817)`. `a`'s first corner meets
  `b`'s first edge 0.044 from that edge's second end. `cast` gives the time, 129.54163, the
  normal `(-0.7374178, -0.67543685)`, which is that of `a`'s far edge, its second, 1.1e-3 rad
  from `b`'s edge's, `(-0.7381657, -0.67461944)`, and for the point `b`'s corner, `(-0.88773596,
  -1.031114)`, 0.0435 from `a`'s corner and 0.023 outside `a`. Of 2000 starts nudged by 0.01,
  371 give a point more than 3e-3 from `a`'s corner, 0.057 at most, and 1853 a normal more than
  3e-4 rad from `b`'s edge's. On the same path from 300 away or nearer, the normal is `b`'s
  edge's and the point within 3e-5 of the corner. So it reads as two nearly parallel axes whose
  slabs the path enters within a rounding of the time, picked by that rounding, which
  `furthest_apart` is for in the three sweeps (`CLAUDE.md`, Ties): not looked into further.
- 3D, a `Segment` from `(0.92569387, 0.31020087, 1.6668327)` to `(-0.20900393, 0.8025697,
  -0.6403341)` at `(620.2097, 785.31366, -31.2034)`, against the `Poly3d` of `(2.28181,
  0.9046776, 1.6229334)`, `(-1.7514827, -0.7976248, 1.9333353)`, `(-2.7137043, -0.6566498,
  1.3095436)` and `(-0.26550722, 0.21562323, -1.875217)` at `(1.3070402, 1.9912877, 2.626114)`,
  with `vel` `(-5.2874207, -6.687074, 0.2905598)`. `cast` gives the time 117.16328, the normal
  `(-0.30001375, 0.8920739, 0.33792868)`, which is right, and the point `(1.0910931, 2.1153016,
  4.0923524)`, 0.345 off the segment, where from 2 away on the same path it is `(1.4514059,
  2.2279158, 4.1149564)`, 1.7e-7 off it. Of 2000 starts nudged by 0.01, 137 give a point more
  than 3e-3 off the segment, 0.377 at most.

## What to do

- Hold the contact in `check::far`, in both suites, as below, and see what the ordinary cast
  check's `contact_error` would say of the same hits: it asks more, as that a point's or a
  ball's touch is the one point.
- Find why the point is off in each sweep it is off in: 3D's polyhedron's, box's and
  segments', and 2D's polygons'. The 2D case's normal says which axis it took.
- A regression test of each case, held as `CLAUDE.md`'s Tests says, by its nudges.

The scratch check, in 3D's `check::far` after `ok` is known, where `start`, `v`, `truth`,
`allowed` and `hit` are the check's own. 2D's is the same with `a`'s `Geometry` moved by hand:

```rust
if let Some(hit) = hit.filter(|hit| ok && hit.time > 0.0) {
    let n = wide(hit.normal);
    let shift = start + v * f64::from(hit.time);
    let gap = truth.gap(n, shift);
    let p = wide(hit.point);
    let (a, b) = truth.shapes();
    let moved = a.shifted(shift);
    let (in_a, in_b) = (depth_of(p, &moved), depth_of(p, b));
    let off = contact(&moved, b).map_or(0.0, |q| (p - q).length());
    let slack = cfg.tolerance() + allowed;
    let wrong = gap < -slack || in_a < -slack || in_b < -slack || off > slack;
}
```
