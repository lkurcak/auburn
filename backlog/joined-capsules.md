[← Backlog](../BACKLOG.md)

# Two 3D capsules whose segments meet: a way out that leaves them in each other

`penetrates` of two capsules whose segments meet, at an end of one or both, as two links of a chain or a
figure's arm and forearm do, can go along one of them, and so can the normal of a `cast` from there and the
way out that a move begins with:

```rust
// Two links 1 long that hang from the origin, one of them leaning by 10 degrees.
let link = Capsule::new(Vec3::new(0.0, -0.5, 0.0), Vec3::new(0.0, 0.5, 0.0), 0.2);
let lean = Quat::from_rotation_z(10.0_f32.to_radians());
let at = Transform3d::from_translation(Vec3::new(0.0, -0.5, 0.0));
let leaning = Transform3d::from_translation(lean * Vec3::new(0.0, -0.5, 0.0)).with_rotation(lean);
// Vec3(0.0, -0.39999995, 0.0), straight down the other, and 0.33 in it still once moved. 0.4 along z,
// square on to both, parts them.
link.at(&at).penetrates(&link.at(&leaning));
```

Of such links at whole tens of degrees, 317 of 1836 are left more than a quarter of their radii in each
other. At random (nineteenth review, 1 Jan 2027), each capsule centered in its own frame and its end put
at the other's in `f32`, 200,000 of each:

| | in by over 1% of the radii once moved | over 10% |
| --- | --- | --- |
| bent by any angle, joined at the origin | 10% | 4.7% |
| bent by any angle, up to 5 from the origin | 8.4% | 3.1% |
| bent by under 0.1 rad, at the origin | 14% | 8.1% |
| bent by any angle, up to 100 from the origin | 0.1% | 0.03% |
| in one line | none | none |

With an end at the other's side it is half as many. A capsule at a `Segment` has it too. Where the two
segments are 1e-6 apart, it is 1 in 2000, 1e-5 apart a few of 200,000, and 1e-4 none: so it takes two that
a game joins, not a shape that comes by. Of points, balls, boxes, segments, capsules, cylinders and
polyhedra put at the very same place, or with their ends or middles there, in 4536 scenes, no other pair
has it. Nor has 2D, which parts two capsules by the separating axis test.

`segments_way_out`, in `capsules.rs`, goes from one's nearest point to the other's, and along their cross
product where that is zero. But a capsule is held as its middle and half its length, so its end comes back
a rounding off, and the way between two ends that meet is that rounding, which points anywhere. It is the
rule in `DESIGN.md` about two cores that touch but for a rounding, which this one path doesn't keep.
`each_touch`'s `lines` does: nearer than 16 roundings, two lines part square on to both.

## What to do

1. In `segments_way_out`, where the nearest points are within 1e-5 of the segments' lengths of each other,
   part them as where they are at 0: square on to both, by the radius, or square on to the one where they
   are parallel. Whether they touch stays by the distance. Tried in a scratch copy, none of the scenes above
   is left in by 1%.
2. `each_touch`'s own tolerance is 16 roundings of how far the two reach, and 100 from the origin, where a
   game's own positions round by more, its deepest place has such a normal in 0.5% of the links: the same
   1e-5 there, if the suite's `each_touch` tests keep their counts.
3. Regression tests of the snippet and of each row, with nudges. The randomized suites never draw it: `deep`
   puts two shapes' middles near each other, and no ends. A scene of it there, an end or a side of each
   core at the other's, in both crates.
4. `segments3d` before and after: two turned capsules' `collides` has taken up to 1.12 times as long for
   what this function had around it, as its docs say.
