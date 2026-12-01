# Second review: the API, and what #58 to #67 chose

The second of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The
first was #57. It changes no code: its findings go into `BACKLOG.md`, and what it settles under
Design in `CLAUDE.md`.

## The public API, in both crates

- Names, what each query answers, two ways to do one thing, and what nothing uses, as the
  first review looked at them. #58 to #61 took the query traits, the `Support` trait,
  `algorithm` and `interactions` away and gave a transformation one name, and 0.5.0 (#64)
  released that: what is left after it.
- Whether 2D and 3D still have the same names for the same things.

## What the pull requests since #57 chose, against what came of it

- #62: the front pages' examples, the same in the three READMEs and the crates' docs.
- #65: the benchmarks agree with parry to 1e-2 for vectors, as its 3D ball–box casts iterate;
  every other pair benched agrees to 1e-3.
- #66: `toi_and_exit`'s formulas, and the slab test that takes the sign of the velocity rather
  than its reciprocal's: what the Later item on turned boxes' `penetrates`, `toi` and the
  casts measured.
- #67: 3D boxes turned different ways by the separating axis test, in `b`'s frame, where 2D's
  turned boxes and polygons work in the world from `b`'s anchor. Whether one should do as the
  other, and the measurements in `backlog/performance.md`.
- The Benchmarks notes in `CLAUDE.md`: measurements that no longer hold.
