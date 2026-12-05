[← Backlog](../BACKLOG.md)

# A polyhedron's separating axis test

`Poly3d` goes through the support functions, as a game's own shape does (#117): GJK for
`collides`, EPA for `penetrates`, and the ray cast for the casts. 2D's polygons take the
separating axis test, and so do 3D's two boxes turned different ways (#67) and a segment against a
box (#75), whose sweeps are behind a trait of the pair's axes. A polyhedron is a level's ramp or
rock, so what counts is its pairs with what moves against it: a box, a ball and a capsule.

- First, the polyhedron's pairs in the benchmarks, beside parry's `ConvexPolyhedron`, for the
  numbers before.
- The axes are its faces' normals, each plane once, and its edges' directions, each line once.
  `Poly3d` can keep them beside its vertices: the hull knows its triangles, but those in one plane
  have to merge into a face, as a box's corners make 12 triangles and 6 faces.
- Against a point, a box, a segment and another polyhedron, `collides`, `penetrates` and the
  casts can take the sweeps that two turned boxes take, in `b`'s frame. Against a ball or a
  capsule, `collides` and `penetrates` can take the test where the core is inside, and GJK's
  distance where it isn't, as a capsule against a turned box does (#77).
- The randomized suite checks every pair already, at 20 times the cases, by a ground truth that
  takes the separating axis test. Its polyhedra are in general position, so each face is a
  triangle: some with faces of more vertices, as a box's corners have, would check that faces in
  one plane merge. The truth takes those already: the triangles of a face's four corners are all
  faces of it.
