# The front pages

From the API review (#57), and what was the first note of `backlog/docs.md`. Neither crate has
crate-level docs, so docs.rs opens on a bare list of modules, and no README shows a line of
code. 0.5.0 is the first release with `move_and_slide`: it should show it.

After the renames, so that the examples are the API as released:

- Crate-level docs in `auburn2d/src/lib.rs` and `auburn3d/src/lib.rs`: what the crate is for,
  a shape `at` a transformation, and each query in a few lines, with `move_and_slide` in 2D.
  As doctests.
- The same examples in the three READMEs: the workspace's and each crate's.
- The casts and the step. A cast takes a velocity and answers in the unit it is per, as
  `move_and_slide` takes one with the step's `time`: a game passes its velocity and compares
  `toi` with its step (`CLAUDE.md`, Design). The casts' docs don't say so, and the bullet
  hell's `hits`, which the playground shows as the way to do it, passes `(b.vel - vel) * dt`
  and compares with 1. Say it in the `cast` module's docs, and have `hits` pass `b.vel - vel`
  and compare with `dt`.
- 3D's `Collider::collides`, `penetrates` and `toi` have no examples, as 2D's have.
