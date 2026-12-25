[← Backlog](../BACKLOG.md)

# A game's own shape, measured from its own origin

A cast measures every built-in shape from its own anchor, so that it is as precise far from the
origin as near it. A game's own shape, or a ball or a capsule under an uneven scale, it asks for
its support points in the world (`Form::Other`, in both crates' `cast.rs`), each rounded where the
shape is: by 1e-3 at 1e4 from the origin. So far from the origin EPA's way out is turned, and
Newton's method on the turn, the last step of `out_along`, is there to turn it back.

`Transformation2d` and `Transformation3d` give what it takes already, with no break of the API:
where `rotation_and_scale` gives a rotation and a scale, a support point is
`rotation * (scale * shape.support(support_direction(dir)))` from where the transformation puts the
shape's origin. Only a transformation of the game's own that keeps the default, `None`, is left to
the world.

## What the sixteenth review measured

A scratch copy, in which `Form::core` does so, and `Form::reach`, the rounding it leaves, is then 0.
At 200 times the cases of `cast::own_transform2d_far` and `own_transform3d_far`, 1e4 from the
origin, the ways out more than 1e-2 rad from the shortest:

| | 2D, of 515,606 | 3D, of 310,012 |
| --- | --- | --- |
| as it is | 223, by up to 0.51 rad | 160, by up to 0.19 |
| as it is, with no Newton steps (20 times the cases) | 2882 of 51,547 | 2590 of 30,878 |
| from its own origin | 7, by up to 0.03 | 1, by 0.02 |
| from its own origin, with no Newton steps | the same 7 | the same 1 |

With no steps, no case of a game's own shapes' `cast`, `far` and `deep` tests is wrong at 200 times
either. By support points, `own2d`'s and `own3d`'s overlaps take 0 to 17% more without the steps,
as `quick` takes a normal to a rounding that is now 0.

## What to do

1. `Form::core`, `origin` and `reach` as above, in both crates. `collides` and `penetrates` ask for
   the same shapes in the world too (`support_collides` and `support_penetrates`, and 3D's
   `capsules.rs`): from the same place, so that they agree with a cast at rest.
2. Newton's method on the turn goes, with `OUT_STEPS`, `OUT_HALVINGS` and what only they need, if
   both suites say at 1000 times the cases what they said here at 200. A game's own transformation
   that gives `None` then has its ways out far from the origin as turned as without the steps, up
   to 9% of them by more than 1e-2 rad: `rotation_and_scale`'s docs should say what it is worth.
3. `MOST_TURNED`, 0.2% of a test's ways out, can come down with it: at 1000 times the cases, the
   most of any other test is 0.008%, the built-in shapes' `cast::vec2_far`.
4. Count which other steps at a curve were for that rounding: `Radii::rounding`, and `refresh`'s
   second tilt, which only 4 `deep` cases 1e4 from the origin needed (fifteenth review).
5. Time `own2d` and `own3d`, and see that no other pair's loop moved.
