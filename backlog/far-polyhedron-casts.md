[← Backlog](../BACKLOG.md)

# A ball's and a capsule's casts against a polyhedron from far away

The eleventh review found these with a probe that #162 had left open. The probe cast each pair of
shapes, in 2D and 3D, straight through the other's middle from 10, 100, 1e3, 1e4 and 1e5 away,
4000 times a pair, turned and not. It compared each cast with the one on the same line from 3
away, that line worked out in `f64`.

- **No cast misses.** #162's misses are gone, in every pair.
- **The formulas and the separating axis tests hold.** Every pair cast by a formula or by
  a separating axis test, #161's and #165's sweeps of a capsule included, comes within 7
  roundings of how far it came (`f32::EPSILON` times the distance), late or early.
- **#134's sweep doesn't.** A ball's and a capsule's casts against a polyhedron, either one
  moving, come late or early by more:

| pair | from | late by | early by |
|---|---|---|---|
| ball against polyhedron | 1e3 | 4.0e-3 (34 roundings) | 4.9e-4 (4.1) |
| | 1e4 | 0.21 (178) | 4.9e-3 (4.1) |
| | 1e5 | 0.20 (17) | 5.5e-2 (4.6) |
| capsule against polyhedron | 1e3 | 2.3e-3 (19) | 3.7e-3 (31) |
| | 1e4 | 7.9e-3 (6.6) | 4.8e-2 (40) |
| | 1e5 | 0.16 (13) | 0.32 (27) |

From 10 and 100 away they are within 5 roundings, but for the capsule's early by up to 36,
4.3e-4 from 100. The shapes are 0.3 to 3 across.

## Late: a ball, past a face nearly in the plane of another

The polyhedron below has two faces 1.2e-3 rad apart, nearly in one plane. From 1e4 away, each
slab's entry is good only to a rounding of 1e4, about 1e-3. So the ball's center enters last
the slab of face 9, which it isn't over, where on every line beside it, 1e-3 to the side, it
enters last the slab of face 11, which it is over. `meets` moves the center back across face 9
by the radius and finds it outside face 11's slab: past their edge, face 9's plane runs outside
face 11, by the distance from the edge times the angle. So the sweep goes on to the edges and
corners, and reaches an edge 0.214 later. It gives 9999.309, where the polyhedron, moved that
far, is 0.17 deep in the ball (`penetrates`), and it first touches at about 9999.10. From 3 to
9997 away on lines within 1e-3 of it, the cast hits face 11 within 1.7e-3 of that.

```rust
let poly = Poly3d::new(vec![
    Vec3::new(-0.021961411, 0.7342115, -0.7646482),
    Vec3::new(0.839857, 0.18181959, 0.5519074),
    Vec3::new(0.547395, 1.3249367, 0.03236945),
    Vec3::new(-0.0029695302, -0.1385497, -0.8216438),
    Vec3::new(-0.5193162, 0.95136595, -0.31434923),
    Vec3::new(0.5225443, 0.39061874, 1.1304575),
    Vec3::new(0.25844112, -1.001353, -0.3641922),
    Vec3::new(-0.3, -0.0, -0.0),
    Vec3::new(0.0, 0.0, 0.3),
]);
let ball = Ball::new(0.33088297);
let ball_at = Vec3::new(0.52339554, -1.8716097, 4.172843);
let from = Vec3::new(-9875.501, -1571.3522, -25.488182);
let vel = Vec3::new(0.9876025, 0.15694806, 0.0029661027);
// 9999.309, as the ball's cast against it along -vel: about 9999.10.
let hit = poly.at(&from).cast(&ball.at(&ball_at), vel);
```

## Early: a capsule, by #162's tolerance

#162 takes the core as touching the face whose slab it enters last where, moved back by the
radius, it is within a tolerance of that face's plane. The tolerance includes 16 roundings of
how far the core starts: 0.18 from 9.4e4 away. Part of a capsule's segment that is tilted to
the face lies within that of the plane and over the face, while the part in the plane is past
the face's edge. So the cast takes the slab's entry as the touch, 0.26 before the capsule first
touches the polyhedron, at an edge. Along the line, `collides` is false until 0.26 later, and
the cast from 3 away has that time. It is the point that #162 expected to be off, by the
tolerance over the segment's slope, but it is the time.

```rust
let capsule = Capsule::new(
    Vec3::new(-0.66467804, -1.173705, 0.3101484),
    Vec3::new(0.66467804, 1.173705, -0.3101484),
    0.11713828,
);
let capsule_at = Transform3d::from_rotation(Quat::from_xyzw(0.036463637, 0.2714384, -0.265838, -0.9242953))
    .with_translation(Vec3::new(41425.18, -67754.92, 60763.664));
let poly = Poly3d::new(vec![
    Vec3::new(0.40729913, -1.1366475, -0.43563965),
    Vec3::new(0.32497782, -1.1500322, 0.7328317),
    Vec3::new(-0.20805469, -0.6027753, 0.109635636),
    Vec3::new(-0.37347046, -0.34807557, 0.49950862),
    Vec3::new(0.7218006, 0.25010145, 0.56646466),
    Vec3::new(0.6382551, -0.034009084, 0.15741235),
    Vec3::new(-0.3, -0.0, -0.0),
    Vec3::new(0.0, 0.3, 0.0),
    Vec3::new(-0.0, -0.0, -0.3),
]);
let poly_at = Transform3d::from_rotation(Quat::from_xyzw(0.9355671, 0.13147952, 0.2237102, 0.23954374))
    .with_translation(Vec3::new(-3.7295735, 2.4390545, -2.9914384));
let vel = Vec3::new(-0.41428912, 0.67757356, -0.60766655);
// 99999.164, where they first touch at about 99999.43.
let hit = capsule.at(&capsule_at).cast(&poly.at(&poly_at), vel);
```

## Where to look first

In both, what decides the touch depends on how far the cast came. #161's and #165's sweeps
start their search where the path enters, and decide there, with a tolerance of how far it came
only in their ties, whose answer it can't make worse. Ties have the normal that has the shapes
the furthest apart, and no other is further apart than the right one. A fix could decide the
face at the entry, without that tolerance:

- move the core onto the face's plane there, and take it as on the face if it is in every other
  slab as it is, as `meets` does now within the tolerance;
- take a face whose slab it enters within a rounding of how far it came of the last as the last,
  too.

That would leave the sweep one tolerance, its ties', as the box's and the segments' sweeps have
(eleventh review).

## A test of far casts

The randomized suites draw shapes within a few sizes of each other, so none of their casts
starts far from what it hits. A test that casts every pair from far away, along the line of a
cast from nearby, as the probe does, would have found #162 and these, in a few seconds. Each
far cast should hit, and its time, less how much further it came, should be within a few
roundings of the near cast's. A cast through the support functions comes early by up to 45
roundings in 3D and 113 in 2D, as Later has it, so those pairs would take a slack of their own
until that changes.
