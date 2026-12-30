[← Backlog](../BACKLOG.md)

# The eighteenth review: `Cylinder3d`, and what the pull requests since #282 chose

One of the reviews that `CLAUDE.md` asks for every ten or so merged pull requests. The last was #282, at
0.7.57. It changes no code: its findings go into `BACKLOG.md`, and what it settles into `DESIGN.md`, as rules
in a few lines.

## The public API

- `Cylinder3d` and `Primitive::Cylinder3d` (#291, #292) are most of what is new: `python3 tools/api-diff.py
  v0.7.57`. Whether tarmac's wheels took it, and what it wrote around it: a wheel that leans touches at one
  edge of its tread, so a car's load has to go below the hub, as in the copy of tarmac that #292 was tried
  in. Whether a second game would need the same, and so whether that is auburn's.
- Only a 3D cylinder has it. Whether a cone or a game's own shape with a flat side wants a face's formula too.

## What the pull requests since #282 chose, against what came of it

- Both randomized suites whole at 1000 times the cases. A cylinder's have run at 20 times at most, and two
  cylinders draw a tenth of the cases.
- #283: a corner tested in its own shape's frame, and `touches`' slack of 128 roundings between shapes of
  other sizes, against the library's 16.
- #285: GJK's nearest point in `f64`, in both crates. What a game's own shapes and the moves cost since.
- #287 and #289: `turned` and `product` in place of glam's. Whether anything since takes glam's `*` of a
  `Quat`, which `clippy.toml` can't see. After #292, `tests/same.rs` passes on the web too, with and without
  SIMD and with bevy's vectors, and on x86-64 with `target-cpu=native`, which CI doesn't run: whether it
  should.
- #291: EPA starts again where its polytope breaks, and `Reached::hit` holds a simplex to the contact before
  it keeps it. Whether each still runs, on what else than a cylinder, and what each costs. 2D has neither: a
  scan of a disk with two flat sides had 0 of 114,357 ways out and 0 of 199,941 contacts beside a rim wrong.
- #292: a face's formula decides alone, and EPA only where it is unsure. Whether the 1% of EPA shows as a
  jump where a wheel goes from the one to the other, by an edge of a floor or deeper in it.
- What these cost 3D's suite to build: 6.47 million lines of LLVM IR after #292, 5.80 before #291.

## Beside them

- The city's log, as `CLAUDE.md`'s Reviews says.
- `DESIGN.md` is 31 KB since #290: what in it is a timing or a story, and no rule.
