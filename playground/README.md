# auburn playground

Try auburn2d's queries by hand: a point, a ball, a box, a polygon, a segment and a capsule, one
of them moving. Pick a query and drag the shapes around. Shapes that hit are filled, and the side
panel shows each query's exact answer, bugs included: it's a debugger first.

Or play the **bullet hell**: thousands of fast bullets, every one cast against the ship every
frame, so that none goes through it between two frames. The canvas shows how long the casts
take, a frame and a bullet, next to the frame's CPU time and rate. Its collision code is
[`step` and `hits`](src/bullet_hell.rs), a dozen lines, and the side panel shows them.

Or play the **platformer**: run and jump over a level of tiles, each one a box of its own, where
`move_and_slide` moves the character in fixed steps, 240 a second or as few as 30, however long
the frames are, so that a jump is as high every time. It runs over the seams between the tiles, slides down walls,
jumps off them, bumps its head on a low ceiling, and jumps up through one-way platforms and lands on them. The canvas draws the tiles it was cast
against, the contacts' points and normals, and a trail of where it stood. Slow motion (T),
which plays fewer steps, and single steps (N) show the contacts a step at a time, and dragging
puts the character anywhere, into the tiles too, to see it move out. Its collision code is
[`step`, `obstacles`, `on_floor`, `on_wall` and `wall_near`](src/platformer.rs), and the side
panel shows them.

- **Online:** <https://lkurcak.github.io/auburn/>, built from main, the bullet hell at
  <https://lkurcak.github.io/auburn/#bullet-hell>, and the platformer at
  <https://lkurcak.github.io/auburn/#platformer>.
- **On the desktop:** `cargo run -p auburn-playground`. A playground link, or the part after
  its `#`, opens that scene: `cargo run -p auburn-playground -- 'q=collides&m=box'`. For the
  bullet hell's times, build it optimized: `cargo run --release -p auburn-playground --
  bullet-hell`. The platformer is `-- platformer`.
- **In the browser, from source:** `trunk serve` in this directory, then open
  <http://127.0.0.1:8080>. Install [trunk](https://trunkrs.dev) and the `wasm32-unknown-unknown`
  target first. The page's URL keeps the scene, so a link brings it back.

**Copy as test** copies the moving shape and another one as a Rust test that asserts what
auburn2d answers now. A bug found by hand goes into `auburn2d/tests/regressions.rs`, with the
right answer in place of the wrong one.

It isn't published to crates.io. It's a member of the workspace, so CI builds, lints and tests
it with every change to auburn2d. `.github/workflows/pages.yml` builds it for the browser on
pull requests that touch it or auburn2d, and publishes it on GitHub Pages when they're merged.
