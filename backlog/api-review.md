# Review the public API, and the choices since #37

A look back over the public API of both crates, and over what the pull requests since the
2D cast hits (#37) chose, against what came of it. The first of the reviews `CLAUDE.md` asks
for. Its findings go into `BACKLOG.md` as items, and what it settles under Design.

It comes after `move_and_slide` and the platformer demo, so that it can judge the first helper
above the queries too, and before the 0.5.0 release, so that what it renames goes out with
#49's renames in one breaking release.

## Noticed so far

Noticed while reviewing the casts (#49), not yet weighed:

- `Collider`'s transformation is a field named `isometry`, though `ScaleTranslate2d`,
  `Transform2d` and bevy's `Transform` scale. The docs call it "a transformation (isometry)".
- Every query is both a trait (`TimeOfImpact::toi`) and an inherent method of `Collider`
  (`collider.toi`), with the traits in the prelude: two ways to call each, and two docs to keep
  true. Do the traits need to be public, and in the prelude?
- What is public that a game doesn't need: `algorithm` (GJK, EPA, `shape_cast`), `interactions`,
  `property`, and `derive_type::Wrapper`, deprecated since 0.1.0 (its removal is a Later item).
  `algorithm::shape_cast` returns a span over all of time, the one query left that looks back.
- `toi_and_exit` returns a tuple, `(entry, exit)`. A struct with named fields reads better at a
  use far from the call; a tuple destructures in one line.
- The workspace README still calls `auburn2d` and `auburn3d` "collision detection and physics",
  where the crates' own descriptions say queries for games that do their own physics.
- Older doc comments on `Collider` (`new`, the type's own) are in a different voice from the
  queries' docs.

Noticed while adding `move_and_slide` (#50):

- `move_and_slide` takes `vel` and `time`, so that a game passes its own velocity and step and
  keeps `slide.vel`, where the casts take only `vel` and answer in units of time, so that the
  bullet hell passes `vel * dt`. Do the two read as one API? The owner isn't against splitting
  `vel` and `time`, and the casts may change to match if that is worth it (30 Nov 2026): weigh
  both ways for the casts, from what the bullet hell and the platformer write.
- It is an inherent method of `Collider` only, with no trait, unlike every query.
- Its skin, 1/256 of the shape's size, is fixed. A point gets none, so it can catch on a seam.
