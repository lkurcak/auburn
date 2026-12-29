[← Backlog](../BACKLOG.md)

# What the suite shows of `each_touch`'s steps and constants

The seventeenth review ran 3D's `each_touch` tests in a scratch copy with a switch for each step of
`touches.rs` and its constants read from the environment (29 Dec 2026), as `CLAUDE.md`'s Reviews says.
As it is, 3 scenes of 2.03 million are wrong at 50 times the cases, 7 of 8.13 million at 200 and 44 of
40.7 million at 1000. The items under Later that link here are from this.

## The steps

By how many scenes take each at 50 times the cases, and how many are wrong with it turned off, where 3
and 7 are with all of them on:

| step | take it | wrong without, at 50 | at 200 |
| --- | --- | --- | --- |
| `parting`: EPA from shapes that only touch, where the way is within 4 tolerances | 22,054 | 65 | |
| `parting`: `by_a_face`, where it changes the way | 53,863 | 3 | 7 |
| `solids`: `nearest`'s way, where they are apart and no place is as near | 7,109 | 22 | |
| `solids`: none, where `nearest` has them further than `near` | 16 | 4 | 10 |
| `solids`: the deepest place by `beside` | 1, and 1 at 200 | 3 | 7 |
| `places`: no place on a far side of `b` | 78,136 | 3 | 7 |
| `places`: none on a far side of `a` | 69,039 | 3 | 7 |
| `Lines::through`: a quarter of the tolerance before the whole | | 9 | |
| `Lines::through`: the whole tolerance after the quarter | 216 | 0 | 2 |
| `line_on`: straight over the highest of `b` | 762,401 | 0 | 5 |
| `line_on`: a ball's own way out | 300,626, and 36,555 refused | 15,722 | |
| `line_on`: no deeper than the whole | 97,125 | 3 | 7 |
| `line_on`: `b`'s corners along the segment | 753,363 | 4 | 6 |
| `line_on`: only its corners near the top | 888,151 refused | 3 | 8 |
| `line_on`: where `b`'s edges cross the segment | 824,684 | 63,067 | |
| `line_on`: an end, where no ball touches | none, and none at 200 | 3 | 7 |
| `along`: a deeper place between two | 109,519 | 18,854 | |

Two make it wrong less often turned off. `Lines::through`'s second try was run at 1000 times the cases
too: without it, 37 scenes of 40.7 million are wrong where 44 are, 12 with a `Poly3d` where all 44 are,
and 25 of the 300,000 of a `Box3d` and a `Segment` at `Vec3`, where none is. Those 25 are a segment along
a box's side, 2e-6 to 3e-6 from it, of which the one place is given at a wrong end, or 1.7 off. So the
whole tolerance is what a side that the line goes along needs, and what puts a place across an edge of
a sliver. And without the place straight over the highest of `b`, each ball asks for its own way out,
which is the slower.

What the suite can't show of those that change nothing:

- It holds each place given to the surface of both shapes, and those that bear to be among them: not
  that each one given is on the sides that face each other. So a corner on the far side of a plate
  thinner than `near`, which `places`' two tests leave out, passes.
- It holds the way out by how deep the deepest place is along it, to 4e-5 of the shapes' sizes: EPA's
  way onto a rock's flat face is within that without `by_a_face`, which asks each shape for a support
  point for every face nearly square on to it.
- The search in `along` finds the deepest place between any two, so `b`'s corners add none that it
  holds: without them one more scene is wrong at 50 times, and one fewer at 200.
- `line_on`'s limit by the whole's depth is taken by 97,125 scenes and changes no count. By how much
  it moves a place in those wasn't measured: under the slack, 4e-5 of both sizes, or the check would
  have counted it.
- The deepest place by `beside` and the end where no ball touches are taken once and never: no scene of
  the suite's needs either.

## The constants

Wrong scenes of 2.03 million, at 50 times the cases:

| `SAME` | 1e-4 | 3e-4 | 1e-3, as set | 3e-3 |
| --- | --- | --- | --- | --- |
| | 12 | 4 | 3 | 44 |

| `PARALLEL` | 1e-6 | 1e-4 | 3e-4 | 1e-3, as set | 3e-3 | 1e-2 | 3e-2 | 0.1 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| | 3 | 3 | 3 | 3 | 3 | 5 | 32 | 1134 |

| `SAME_WAY` | -1, always its own | 0 | 0.3 | 0.5, as set | 0.7 | 0.87 |
| --- | --- | --- | --- | --- | --- | --- |
| | 386 | 3 | 3 | 3 | 150 | 1051 |

`SAME` is where the fewest are wrong. The suite's own check leaves out a crossing of two edges within
3e-3 rad of parallel, so it shows nothing of `PARALLEL` under that. A ball of a capsule has to give up
its own way out somewhere, but 90° does as well as the 60° it is set to.

## Against a shape many times larger

The suite draws both shapes of like size, and holds a place to 4e-5 of both sizes together. Held to a
quarter of that, none of 786,000 scenes at 20 times the cases is wrong, and to a tenth, 89: between
shapes of like size, a place is good to 1e-5 of their size.

The suite draws one of the two 10 and 100 times the other's size too, either one, since 29 Dec 2026, and
holds a place to 8e-5 of the smaller's size and 128 roundings of how far the two reach from each other,
which is their middles apart and how far each reaches from its own. `touches.rs` takes 16 roundings of no
less than that for its tolerance, up to three times it for a polyhedron, and has places within twice its
tolerance as one. Wrong scenes of 462,000 at 20 times the cases, by how many roundings a place is held
to:

| 16 | 64 | 128 | 256 | 1024 |
| --- | --- | --- | --- | --- |
| 718 | 16 | 7 | 2 | none |

At 128, 58 of 4.62 million are wrong at 200 times the cases, each with a `Poly3d`, and those at 20 times
are the five pairs of the tests that are ignored for this file:

| pair, at `Transform3d` but where it says | 20 times | 200 times |
| --- | --- | --- |
| `Segment`-`Poly3d`, 100 times | 1 | 17, and 1 at `Vec3` |
| `Segment`-`Poly3d`, 10 times | 3 | 2 |
| `Capsule`-`Poly3d`, 100 times | 1 | 19 |
| `Capsule`-`Poly3d`, 10 times | | 3 |
| `Poly3d`-`Poly3d`, 100 times | | 2 at `Vec3` |
| `Poly3d`-`Poly3d`, 10 times | 1 | 1, and 1 at `Vec3` |
| `Poly3d`-`Rock`, 100 times | 1 | 3 |
| `Rock`-`Capsule`, 100 times | | 9 |

Two things were wrong beside the roundings, and are no more:

- A corner on a body's outline, over a side of it that is nearly upright, was left out where the body was
  deeper in a large floor than that corner is high: for a wedge 3 across with a side 0.012 rad from
  upright, in a floor of 512 or more. 215 more of the 4.62 million were wrong for it, 161 of them with a
  rock.
- The check took a place on a capsule's segment as past the touches by a margin of the smaller one's
  size. On a capsule 100 times a box's size the segment is that far from the box, and a way out turned by
  1e-3 rad moves the place by 0.3 of the box: the margin is by the radius over that size now.

## At 1000 times the cases

44 of 40.7 million scenes are wrong, all with a `Poly3d`, by up to 2.7e-3 at sizes of 1 to 9. Of the 38
that the tests print, 33 have a polyhedron thinner than a tenth of its length, and 30 one thinner than a
twentieth. The other five:

- A point 7e-6 from a prism of seven points, one of them within 6e-7 of a face of the other six, is said
  to be 3.3e-4 from it, and one 1.8e-5 from another such prism 1.9e-4.
- A polyhedron 3.0e-3 from a capsule is said to be 3.4e-3 from it.
- A place of two polyhedra 6 and 9 across is 7.0e-4 off them.
- Of a rock of 24 points and a box 2 deep in each other, a corner of the box is missing.
