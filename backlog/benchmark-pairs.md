# Pairs the branch predictor can't learn

From the second review. The benchmarks are how Design checks that the basic pairs keep up
with the formula, and on `main` one of them reads 4 times its formula: 3D box–box
`penetrates` at `Vec3` takes 6.5 ns, against the formula's 1.66 (2 Dec 2026, at a load of
2.6). Its loop is the same to the byte as before #67, when it took 1.5. The 1024 pairs come in
the same order on every pass (`run` in `benches/common.rs`), and at some addresses the branch
predictor learns their pattern (`CLAUDE.md`, Benchmarks). So it can't tell which of the two is
what a game sees, where the pairs don't repeat, nor whether the formula's time is.

With 65,536 pairs, it took 12.8 ns to the formula's 6.0 (#67), but so many pairs don't fit in
L2, and the times took in the misses.

- Draw pairs that the predictor can't learn and that stay in L2: more of them, as many as
  fit, or the 1024 in a new order on each pass, through a table of indices, a load that the
  formula and parry pay as well. Check that a query whose loop doesn't branch on the pairs,
  such as the formula's `collides`, keeps its time.
- Then time 3D box–box `penetrates` at `Vec3` again. If it is still slower than the formula,
  auburn branches where the formula doesn't: find where in the loop's assembly.
- Run the rest, and say in `benches/README.md` how the pairs are drawn. The Benchmarks notes in
  `CLAUDE.md` keep how to tell where the code landed from a real change, for times that move
  by a nanosecond.
