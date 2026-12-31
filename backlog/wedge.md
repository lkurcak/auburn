[← Backlog](../BACKLOG.md)

# A mover pressed into a narrow wedge sinks into a wall

Found by the eighteenth review, from the city's log: its walker, in a pocket between a wall and a
planter 0.6 apart, as wide as itself, ended 1 mm inside the wall (`WANDER_SEED=7` in the tower's
`a_wanderer_goes_about_its_floor`, at the city's `c6433f9`, with auburn3d 0.7.53). 0.7.61 does the
same. It is not the gap, and not how far from the origin the floor is: two obstacles whose faces
are nearly opposed, by 0.1 rad or less, take a mover that is pressed between them further in on
every step.

## What happens

`move_and_slide`, in both crates, with a capsule of radius 0.3 between two walls that meet at an
angle, pressed along the first for a minute at 60 steps a second:

| Walls apart | Past where a skin off both stops it | In a wall |
| --- | --- | --- |
| 0.3 rad | 0 | 0 |
| 0.15 rad | 0 | 0 |
| 0.08 rad | 0.13 | 9.6 mm, 8 skins |
| 0.04 rad | 1.05 | 4.1 cm, 35 skins |
| 0.02 rad | 5.97 | 11.8 cm, 101 skins, and still going |

- It sinks into the obstacle that comes first among `obstacles`, on every walk whose `vel` leads
  away from that one and into the other: 92 of 92, 98 of 98 and 100 of 100 walks at 0.08, 0.04 and
  0.02 rad, at 1 to 6 a second and 60 or 144 steps, and none of those that lead into the first.
  With the two the other way round, the other half sinks.
- The depth levels off a little under a 16th of a skin over the square of the angle: at 144 steps a
  second, 8.5 skins at 0.08 rad, 35 at 0.04, and 128 after a minute at 0.02, where that is 156.
- A ball between two boxes in 2D does the same: 4.1 cm at 0.04 rad, 15 cm at 0.02.
- At 0.15 rad, 1 of 200 walks ends a skin in a wall where it stops at the origin, and 50 of 200 at
  the city's floor, 200 up, where places round more coarsely.
- A box's upright edge next to a wall is such a wedge, as the skin rounds it. So in the city's
  pocket a walker got into a gap as wide as itself in 57 of 2000 walks from a skin clear of
  everything, and into one a skin narrower in 10, 2.06 skins in the wall. With the same boxes at
  the origin, none got into a gap less than 1.9 skins wider than itself.

## The step

Stopped in the crease, the mover is a 16th of a skin beyond the first wall's skin, and beyond the
second's by a 16th of a skin times one less the cosine of the angle: 2e-7 at 0.08 rad for a radius
of 0.3, under a rounding of where a wall 40 long is. So some step starts within the second's skin,
and from then on each step, as traced in the city's pocket:

1. The way out goes through the obstacles once, in their order: out of the first wall's skin, if it
   is in it, then out of the second's along that wall's normal, which takes it back into the
   first's. It ends a 16th of a skin beyond the second's skin, and out of the wedge by only the sine
   of the angle of what it moved: 0.1 mm in the city.
2. The first leg takes it to the second wall's skin along `vel`, which the first wall doesn't stop,
   as `vel` leads away from it: a 16th of a skin over the sine of the angle between `vel` and the
   second wall, further into the wedge, 0.4 mm in the city.
3. The step back from that hit is along the second wall's normal, towards the first. The slide
   along the second wall goes into the first, which it touches, so it stops there, and moves out of
   the first by the step back alone, however deep in its skin it is.

So each step goes in by the leg and comes out by less, until the way out's share, which grows with
the depth, is as much. `out_of` never holds the way out of one obstacle against another, and
neither does a step back.

## To reproduce

```rust
use auburn3d::prelude::*;
use glam::Quat;

fn main() {
    let walker = Capsule::new(Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.0, 0.6, 0.0), 0.3);
    let skin = 0.3 / 256.0;
    for angle in [0.3f32, 0.15, 0.08, 0.04, 0.02] {
        // One wall's face is z = 0, the other's leans over it by `angle` from the line x = 0, z = 0.
        let along = Vec3::new(angle.cos(), 0.0, angle.sin());
        let into = Vec3::new(-angle.sin(), 0.0, angle.cos());
        let wall = Box3d::new(Vec3::new(40.0, 1.75, 0.25));
        let walls = [
            Transform3d::from_translation(Vec3::new(30.0, 0.0, -0.25)),
            Transform3d::from_translation(along * 40.0 + into * 0.25)
                .with_rotation(Quat::from_rotation_y(-angle)),
        ];
        // From 0.3 short of where a skin off both walls stops it, along the first wall and a little
        // away from it, into the second.
        let stop = (0.3 + skin) / (angle / 2.0).tan();
        let mut pos = Vec3::new(stop + 0.3, 0.0, (stop + 0.3) * (angle / 2.0).tan());
        let vel = Vec3::new(-3.0, 0.0, 0.01);
        for _ in 0..60 * 60 {
            let obstacles = walls.iter().map(|at| wall.at(at));
            pos += walker.at(&pos).move_and_slide(obstacles, vel, 1.0 / 60.0).moved;
        }
        let depth = walls
            .iter()
            .filter_map(|at| walker.at(&pos).penetrates(&wall.at(at)))
            .map(Vec3::length)
            .fold(0.0, f32::max);
        println!("{angle} rad: {:.4} past, {depth:.5} in a wall, {:.1} skins", stop - pos.x, depth / skin);
    }
}
```

The city's pocket, for the gap, as boxes by their half sizes and middles, in the order its walker
has them: the wall, (5, 1.75, 0.1) at (26.6, 201.75, 19.1), the planter, (0.6, 0.25, 0.6) at
(30.5, 200.25, 20.4), the floor, (32, 0.125, 14) at (0, 199.875, 18), and a wall across, (0.2, 2, 32)
at (31.8, 201.75, 0). The same capsule at (31.1287, 200.90125, 19.5001), with a `vel` of
(-3.989, 0, 0.2955), makes a slide of 1/60 s and then a `move_and_collide` down by 0.6, each step. It
is 1 mm in the wall after 60 steps, 1.06 skins after 80, and past the planter after 100.

## Ways to mend it, untried

- A step back in a crease by what takes it a 16th of a skin beyond both, along the two normals'
  sum, a 16th of a skin over the sine of half the angle: then the mover rests clear of both skins by
  more than a rounding, and the way out has nothing to do.
- What a hit left a 16th of a skin beyond the skin touches already, and goes no nearer, whether the
  step would reach the skin or not: no first leg from where it rests. `TOUCHING` is for the steps too
  short to reach.
- A way out that holds against the obstacles before: out of the second only as far as leaves it out
  of the first, or out of both at once where there is such a place, and out of the walls themselves
  before their skins where there is none.

## What to check

- The table above, in both crates, with the walls either way round, and the city's pocket.
- A test of several moves in a row: the suites' `moves` have one obstacle and one move, and the
  scratch tests of several obstacles made one move each, so neither could find this
  (`BACKLOG.md`, "The randomized suites' `moves` have one obstacle").
- `slide2d` and `slide3d`, as [`benches/README.md`](../benches/README.md) has them, and the gaps a
  mover gets through: one 2.25 skins wider than itself, always, and at the origin none less than
  1.9 wider.
- `move_and_collide` has the same way out and one leg: not tried here.
