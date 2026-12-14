[← Backlog](../BACKLOG.md)

# Casts through the support functions from far away

Casts through the support functions come early from far away, by up to 16 roundings of how far they
came over the cosine of the angle the path meets the shape at: the GJK ray cast stops once it is
within `Simplex::rounding` of the set, a rounding of its points' and the ray's point's distance from
where the cast starts. In 2D a segment's cast against a capsule came 113 roundings early, 1.35 from
1e5 away and 7.1e-3 from 1e3, and in 3D two polyhedra's 45, where the formulas and the separating
axis tests come within 7 (eleventh review). Starting the ray where the path enters a ball around
`b`, as #165's sweep does, would leave a rounding of the shapes' sizes. The randomized suites' `far`
tests hold those pairs to `Slack::SUPPORT`, 24 roundings and 2e-5 of how far the shapes reach
together, by the truth's depth, where at 1000 times the cases they come within 18 roundings, 27 from
100 away and 81 from 10, and the others to `Slack::EXACT`, 8: a fix moves them there.

What to do: start the ray cast where the path enters a ball around `b`, as #165's sweep starts its
search where the path enters a bound of its own, and take its times from there, as #168's sweep
against a polyhedron starts again from nearby. Then move the pairs that pass from
`far_support_pairs!` to `far_exact_pairs!` in both randomized suites, check them at 1000 times the
cases, and time the casts through the support functions before and after (`polyhedra3d`'s two
rocks, `segments2d`'s and `segments3d`'s capsules turned another way).
