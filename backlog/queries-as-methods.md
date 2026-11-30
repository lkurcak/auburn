# The queries are `Collider`'s methods alone

From the API review (#57). Every query is both a trait (`TimeOfImpact::toi`) and a method of
`Collider` that forwards to it, with the traits in the prelude: two ways to call each, and two
copies of its docs to keep true. Each trait has one impl, a collider against a collider, and
only the tests name the traits, as bounds. `move_and_slide` has no trait and misses none.

In both crates:

- `Collides`, `Penetrates`, `TimeOfImpact`, `TimeOfImpactAndExit` and `Cast` go, from the
  prelude too. Their impls' bodies become `Collider::collides`, `penetrates`, `toi`, `cast` and
  `toi_and_exit`, which take `&Collider<'_, S2, T2>` and bound the shapes and transformations,
  as `move_and_slide` does. A shape with no support function then fails to compile on its own
  name, not on `Collider<..>: Collides<Collider<..>>`.
- `relation` goes. `CastHit` and the casts' conventions, which are `relation::cast`'s module
  docs (at rest, points, contact normals), move to a public `cast` module, beside `slide`.
  What `interactions::generic`'s module docs say of touching goes on `collides` and
  `penetrates`.
- `tests/definitions.rs` and `tests/randomized/check.rs` bound on the traits: they bound on
  the shapes and transformations instead.

No query's answer changes. Its speed can: the impls carry `#[inline]`, and `toi`'s
`#[inline(always)]`, which decide whether the basic pairs keep up with the formula
(`CLAUDE.md`, Benchmarks). Keep each on the method that takes its place, and run the
benchmarks before and after.

A trait can come back later without breaking anything, if a query against something other
than a collider needs one: a method of the type wins over a trait's.
