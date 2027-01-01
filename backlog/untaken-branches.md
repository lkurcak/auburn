[← Backlog](../BACKLOG.md)

# Branches of auburn3d that no test takes

The nineteenth review (1 Jan 2027) had a scratch copy print each of the branches that the coverage
report had as never run, once a process, over every hand-written test and the randomized suite at 100
times the cases. No test takes these 26, so none says whether what they give is right, or whether they
are there for anything:

| where | the branch |
| --- | --- |
| `slide.rs`, `first_hit` | a second obstacle that a `move_and_collide` would reach, later than the first, and sooner |
| `slide.rs`, `beside_edges_hit` | two obstacles hit at the same time, the one earlier in the list second |
| `capsules.rs`, `segments_way_out` | two segments that cross at a distance of 0 ([joined capsules](joined-capsules.md)) |
| `segments.rs`, `penetration` | two segments that touch, parallel; and the normal turned against `vel` |
| `separating_axes.rs` | a segment at a corner; faces that miss each other; two edges that meet, parallel, and past their ends |
| `polyhedra.rs` | `entry`'s graze at the start; `meets`, level and off the plane; `nearest_between`, parallel; `contact_point`, the middle of `b`'s corners |
| `cylinders.rs`, a cast at a face | no number says when |
| `touches.rs`, `line_on` | no ball of the line touches |
| `toi.rs` | `exit_along` and `out_along` by the entry, as there is no exit (`exit_distance_along`'s is taken at 100 times, not at 5); `face` with no flat way, and with no way across; `hit`, settled at 0 |
| `epa.rs` | no way out before its polytope broke; `thick_tetrahedron` of a segment |
| `cast.rs`, two cores that touch | no way out; the line out of one misses the other; EPA has none |

**`first_hit` is the one that a game would meet.** It is `move_and_collide`'s own copy of the loop that
`move_and_slide` has, and with its choice taken out, `let sooner = true;`, so that the last obstacle in
reach wins, every test of both crates passes. `stops_at_the_first_of_the_obstacles_in_its_way` has one
wall in reach, at 4, and the other at 10 for a step of 5; the suites' moves have one obstacle.

## What to do

1. In both crates, that test with a wall at 5 as well, before the one at 4 in the list and after it.
2. Each other branch by a scene that takes it, made by hand as `regressions.rs` has them, or without the
   branch where the suites at 20 times the cases and its docs give no reason for it: what can't happen is
   a `debug_assert!`. 2D's weren't looked for: the same there.
3. To see which are taken, a macro in `lib.rs` that prints a name once: a static `AtomicBool` for each
   place, and `eprintln!`. `llvm-cov`'s report alone doesn't say, as it leaves out the copies of generic
   functions that were never built: it had four of these as never run that the hand-written tests take.
