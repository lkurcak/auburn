[← Backlog](../BACKLOG.md)

# A capsule that lies along a polyhedron's face

Found on 25 Dec 2026 by a scan of shapes turned nearly alike, 1e-8 to 1e-1 rad between an edge or
a segment and a box's face, made for the boxes' contact points. The randomized suites hardly draw
such pairs. A game does all the time: a capsule lying on a flat `Poly3d`.

## A point that isn't a number

A capsule whose segment lies 1e-8 rad from a face of a box made a `Poly3d`, from 1 away: 1 cast in
18,000 has `point` NaN, and for `normal` the path reversed, whose plane cuts 2.9 into the shapes.
The time is right.

```text
a = Capsule { a: Vec3(-0.9914769, 0.0, 0.0), b: Vec3(0.9914769, 0.0, 0.0), radius: 0.3728478 } at Transform3d { translation: Vec3(-2.7365475, 1.4824656, -3.2336886), rotation: Quat(-0.8600304, 0.50725037, 0.014465873, 0.053249065), scale: 1.0 }
b = Poly3d of the corners of half size Vec3(1.5813997, 0.40287122, 0.5362488) at Transform3d { translation: Vec3(-1.2880127, 0.16391401, -1.7878218), rotation: Quat(-0.4950333, -0.8542681, 0.112801544, 0.11155281), scale: 1.0 }
vel = Vec3(-0.36050138, 0.52854455, 1.2191715)
got CastHit { time: 0.7262986, normal: Vec3(0.2618317, -0.38388124, -0.8854827), point: Vec3(NaN, NaN, NaN) }
```

Look first at `sides_touch_side` in `interactions/polyhedra.rs`: for an edge parallel to the segment
but for a rounding, `m`, their cross product, is 1e-8 of their lengths, and what is divided by its
square is all rounding, so where they are nearest can come out between both one's ends.

## A point off the capsule at rest

At rest, a capsule in a box made a `Poly3d`, its segment 5e-5 to 5e-4 rad from the face: 4 of
330,000 points are 1e-3 to 3.05 off, once the capsule is out by `penetrates`. The worst:

```text
a = Capsule { a: Vec3(-1.73306, 0.0, 0.0), b: Vec3(1.73306, 0.0, 0.0), radius: 0.4689678 } at Transform3d { translation: Vec3(-0.19409855, -0.6620824, -2.0089412), rotation: Quat(-0.43022233, 0.6445622, -0.06960421, -0.6281749), scale: 1.0 }
b = Poly3d of the corners of half size Vec3(1.5706902, 1.8543879, 0.4417582) at Transform3d { translation: Vec3(0.50056195, 0.809237, -0.8693906), rotation: Quat(-0.33647576, 0.58152485, 0.26705882, -0.6908636), scale: 1.0 }
got CastHit { time: 0.0, normal: Vec3(-0.9832305, -0.15419751, 0.09737032), point: Vec3(0.024794817, 1.9110512, 0.61167526) }
```

There the segment is outside the box, the way out is from GJK's nearest points, and the features
that face each other across it miss. `nearest` then moves them 1e-5 of their size apart, and gives
up where the segment is deeper than that by the rounding of the normal: the point is the middle of
`b`'s face. The boxes' `nearest`, in `interactions/separating_axes.rs`, moves them apart from where
they are instead.
