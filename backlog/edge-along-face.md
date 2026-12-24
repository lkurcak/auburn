[← Backlog](../BACKLOG.md)

# A box's edge that lies along another's face

One of the 28 million casts of 3D's `far` tests at 1000 times the cases, which pass at 20
times, and it is wrong from nearby too:

```
a = Box3d { half_size: Vec3(0.15059085, 0.46762118, 1.6479594) } at Transform3d {
    translation: Vec3(11.069076, 1.3078687, -99.61454),
    rotation: Quat(-0.09843549, -0.10668108, -0.37261993, 0.9165609), scale: 0.7986854 }
b = Box3d { half_size: Vec3(1.5850374, 1.7954072, 1.5431733) } at Transform3d {
    translation: Vec3(2.2601733, 1.4306393, -0.0033545494),
    rotation: Quat(-0.2638447, 0.5355053, -0.8020096, -0.020016665), scale: 1.048422 }
vel = Vec3(-0.561097, 0.007820064, 6.3448925)
```

`cast` gives time 15.0885105, normal `(0.122185946, -0.25996286, -0.9578569)` and point
`(2.6078281, 2.1041014, -2.6889067)`, 5.2e-3 outside `a`, where the plane across the normal
cuts 9e-6 into them. With `a` moved along `vel` to 1 from where they touch, the normal is
`(0.12220718, -0.25995305, -0.95785683)`, 2.3e-5 rad from that, and the point
`(2.661787, 1.9873226, -2.6503294)`, on both.

`a`'s long edge lies along `b`'s face, so the slab across the face's normal and the one across
the cross product of that edge and one of `b`'s are entered within a rounding of each other,
and which is the last is a toss-up. Of 2000 starts nudged by 1e-3, the point is 5.6e-3 outside
`a`, at most, on 8% from 1 away, 24% from 3, 49% from 10, and 35 to 37% from 30 and 96, where
the contact is taken from one size short of the entry. Before that, from 30 and 96 away, it was
up to 0.40 outside on 98 to 99%.

## What to look at

- Which of the two normals gives the point outside `a`, and what `contact_point` takes for
  `a`'s facing feature along it: `Facing::of` finds a face or an edge within `TOLERANCE`, 1e-5
  of the box's size, and an edge 2.6 long that runs 2.3e-5 rad from the normal's plane is 6e-5
  out of it at one end.
- Whether the sweep should pick between slabs entered within a rounding of each other by which
  normal has the shapes the further apart, as the sweeps of a capsule's segment do by
  `furthest_apart` (`CLAUDE.md`, Ties), or find the features across the two together.
- A segment against a box's edge beside a face 7e-5 rad from it had the same toss-up from 7
  sizes away, 3.3e-3 off on a quarter of 2000 nudges, and none from 1 size, which is where a
  cast from more than 4 sizes away is taken again since.
