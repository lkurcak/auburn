# Notes for agents

## Backlog

What's next is tracked in `BACKLOG.md` at the repo root. It's shown as it stands on the
default branch, so it has to be true there.

- Sections: a `# Backlog` title, then `## Now` (one ordered list, in order), `## Later`,
  `## Done`. Later may be grouped under `###` headings; Now may not. Every item under Now
  is numbered `1.`, so that adding or removing one doesn't renumber the rest.
- An item is one list item of a line or two, and something that can be finished. If it needs
  more, it links to a details file as a plain Markdown link
  (`1. [Jump and fast fall](backlog/jump.md)`), deleted when the item is done. A details
  file starts with a link back, `[← Backlog](../BACKLOG.md)`, above its title. A standing
  practice (read the feedback first, audit the data) isn't an item: it goes in the repo's
  `CLAUDE.md`.
- An item that can't start before a date starts with it: "From 17 Dec: …". An item only the
  owner can do (a decision, a key, a setting on their account) starts with "Owner:".
- An item for the strongest model, as it's long, hard or read by others (a design, a book),
  starts with "Deep:"; a routine one (a pin bump, a rename), with "Light:". The rest take the
  default. A date goes first: "From 3 Jan: Deep: …". Which model and effort each means is
  agents' to say, in one place: no backlog names a model.
- Keep it current: move what you finished to Done in the same change, and put new ideas
  under Later instead of leaving them in the chat. Don't invent items.
- Done is newest first, a line each. It keeps about the last ten; git has the rest. A line
  needs no number for the pull request it goes in with (`git blame` finds that one), so don't
  guess it; name others that exist already, like another repo's (`(forge#59)`).
- Name an item by its words or its details file, not by its number: numbers shift when an
  item above it is done. Told a number, say the item's title back before you start.
- On "go", read `BACKLOG.md` and continue with the first item under Now that you can do:
  not the owner's, and not one still waiting for its date. Tell the owner which of theirs
  are waiting.
- Finish what you start, a thread in the cloud too: merge your own pull request once its checks
  pass, even if that releases or deploys, then deploy it, see that it works and go on to what's
  next. Don't stop at "ready for review" or wait for my yes, unless this file says so of the
  change. Ask only about what's out of the ordinary: money, deleting data, rewriting a public
  history, or what only I can judge or do. That's an "Owner:" item, and you go on with the rest.

## Tests

- Tests that fail because of a known bug are `#[ignore = "backlog/<slug>.md, ..."]`, naming
  every backlog item that has to land first. When an item lands, grep the tests for its
  details file, run them with `--ignored`, and un-ignore what passes. In the randomized
  suites (`tests/randomized`), move the pairs that pass into the main test instead.
- The randomized suites draw the same cases on every run. Check them at 20 times the cases
  before un-ignoring anything:
  `AUBURN_RANDOMIZED_SCALE=20 cargo test --profile randomized --all-features -- --ignored`.
  The profile is release's with debug assertions on, which turns off the forced inlining
  below and checks auburn's `debug_assert`s. It gives release's answers as fast, and builds
  either suite in under 40 s, where release took 11 minutes and 17 GB for 2D's.
- A case the randomized suites found can pass by rounding alone, as #219's did on x86-64, not on
  macOS. Before it becomes a regression test, run it with one shape's position nudged, 2000 times
  each by 0.01, 1 and 30 for a `huge` case, on the branch and on `main`, and set the test's
  threshold above the worst nudge, as 3D's
  `a_round_deep_in_a_pill_near_its_core_goes_out_the_shortest_way` does.
- auburn forces inlining by `#[cfg_attr(not(debug_assertions), inline(always))]`, never
  `#[inline(always)]` alone: forced in the suites' unoptimized build too, 2D's took 27 GB to
  compile, more than CI's runners have (#76). Built as CI builds them, 2D's takes 3.1 GB now, and
  3D's 2.6.
- In that build, each copy of a generic function is compiled whole, one for each pair under each
  transformation, whether the pair runs it or not, and one for each closure it is handed, as each
  closure is a type of its own. So what few pairs run goes behind a constant of the pair's types, as
  the steps at a curve do, which took 2D's suite from 2.8 GB to 5.0 without one (#207), and callers
  share one closure, as `Sweep::supports` (#211). After a change to the casts through the support
  functions, or to the suites' own checks, `python3 tools/ir-lines.py auburn2d` lists the suite's
  functions by their lines of LLVM IR and their copies: put what grew in the pull request.
- The suites' checks are compiled once, by a `check::Pair` with its types forgotten (#208): a new
  kind of query gets a trait of its own beside `Overlaps` and `Casts`, as every method of a trait is
  compiled for each pair, called or not. A change to the checks has to draw the same cases: print
  each `Outcome`'s counts in `Report::push`, before it and after, at 20 times the cases, and compare.

## Benchmarks

- `cargo bench -p auburn-benches` times the queries next to parry and the hand-written formula, and
  `move_and_slide` alone, in the groups [`benches/README.md`](benches/README.md) lists. For a change
  to a query's speed, or a move's, run the benchmarks it touches before and after it
  (`-- --save-baseline before`, then `-- --baseline before`) and put the numbers in the pull
  request.
- A change to GJK, EPA, the ray cast or the steps at a curve runs `own2d` and `own3d`, whose pairs
  alone take all of them: untimed, the steps at a curve took a game's own ball's `cast` in 3D from
  1.1 to 1.7 times parry's time to 11 to 27 (#185 to #194). Diff the support points they print
  with `main`'s first, by scene and the same at any load
  ([`benches/README.md`](benches/README.md#support-points)), and then time the scenes that moved.
- Before timing, and before keeping code for a time, read
  [Reading a time](benches/README.md#reading-a-time): a quiet machine, `cat /proc/loadavg` first, or
  turns with `main`'s binary where it won't go quiet, a target dir of its own for `main`, what moves a
  time though the code is the same, pairs far apart, counting a loop's jumps, and `python3
  benches/diff-loops.py` after a change to the basic pairs' code, whose list goes in the pull request.
- A rare path kept as a call, `#[cold]` or not, slows the loop though it is never taken (#71), and
  so does one that takes what it needs by value (fourth review). A path that needs the forms in
  memory, as the polygons' test takes them by reference, is the exception: inlined, LLVM builds and
  stores them on every pass of a loop that never takes it, so it is a call that takes the colliders
  (#87).
- Branch where most pairs go one way, and answer there, as a game's formula does: a path from
  outside that misses a ball. Where they split about evenly, as which face of a box a point is
  nearest, whether a path that meets a ball is ahead, or whether two balls overlap, pick by
  `std::hint::select_unpredictable` between 1 and 0, and weigh by it (#71): LLVM makes a select
  between two vectors a branch, splits `all()` and `&&` into a branch for each part, tested in the
  order their inputs are ready, puts alike comparisons into one vector comparison and branches on
  each lane of it, and `f32::min` adds a fixup for NaN. Count the loop's jumps after each change.

## Design

[`DESIGN.md`](DESIGN.md) holds the rules each change leaves the next: what to keep, and what not to
try again. A pull request that chooses something adds a line or two there. Before changing a crate's
code or tests, read its opening and the parts your change touches:

- **Where the time goes**: any change to a query or a move, what LLVM does with them, and the pairs
  by their types or held in an enum.
- **The same on every machine**: any change to what auburn3d answers.
- **The casts**; **Boxes, segments and capsules**; **Polyhedra**; **Bounding boxes and moves**;
  **Rigid bodies**; **Where two shapes touch**: a change to those.
- **The randomized suites and the build**: a change to the suites, what they check, or the features
  a crate builds with.
- **The API**: anything public, a new dependency's version, and what a game asked for that waits.

## Reviews

- Every ten or so merged pull requests, and before a release that breaks the API, review: the
  public API (names, what each query answers, two ways to do one thing, what nothing uses),
  and what the pull requests since the last review chose, against what came of it
  (measurements that no longer hold, workarounds that stayed). Done lines and `git log` show
  when the last one was.
- A review is an item under Now, with a details file of what it is to look at. Its findings
  go into `BACKLOG.md`, and what it settles into `DESIGN.md`, as rules, in a few lines: not the
  timings it checked, which its pull request keeps. Put the next one in when it is due.
- It reads the city's log of what got in its way, `git -C ~/repos/city show origin/main:FRICTION.md`
  once fetched, and doesn't wait to be handed it.
- It cuts this file back under 40 KB, as every session reads it whole (#179), and from `DESIGN.md`
  what its opening says doesn't belong there.
- It runs both randomized suites whole at 1000 times the cases, which a pull request's 20 times
  can't reach: `AUBURN_RANDOMIZED_SCALE=1000 cargo test --profile randomized --all-features -p
  auburn3d --test randomized -- --include-ignored --test-threads=22`, and `-p auburn2d` beside it. On
  the runner's 48 CPUs, 3D's takes 57 minutes since the cylinder's tests, two of which run to its end on
  a thread each, and 2D's 26 beside it. What failed is printed only as a run ends, so start them first,
  and time nothing meanwhile (eighteenth review).
- To try a constant's values, a scratch build reads it from the environment, one build for every
  value. A switch for each step, and a count of the casts that take it, printed as the process ends,
  say which steps still run and what each is for (fifteenth review).
- `python3 tools/api-diff.py v0.7.61`, with the last review's release, says which public items
  came, went or changed since, their docs too, by rustdoc's JSON with every feature and the
  hidden items.

## Decisions

- auburn is the collision code every game would otherwise write itself, from a bullet hell to
  a platformer: overlaps, the shortest way out, casts, and helpers such as `move_and_slide`,
  called from the game's own movement and physics. Performance comes first, and each use has
  the simplest API that does it (owner, 28 Nov 2026).
- It grows from the bottom up. A layer above, such as projectiles with a range and continuous
  collision, tilemap collision, or a 2D or 3D character controller, comes only once the layer
  below is right (owner, 28 Nov 2026).
- No broadphase and no world, for the foreseeable future (owner, 28 Nov 2026).
- auburn is shared: physics that a second game could use is committed here and is auburn's own, and
  games take it from crates.io, not by a fork or a commit (owner, 28 Dec 2026). `CONTRIBUTING.md`
  says how.
- Rigid bodies and joints are part of it, in the crates there are, not one of their own (owner, 28 Dec
  2026). They are `auburn3d::dynamics`, always built, as it is small and shares no code with the
  queries' loops. In 3D alone until a 2D game wants them.
- The agent leads the project's design and maintenance; the owner tests it and answers
  questions (owner, 27 Nov 2026).
- Releases are up to the agent (owner, 27 Nov 2026). Merging a version bump releases it
  (`.github/workflows/release.yml`), so a bump goes in a pull request of its own.
- The two core dumps #216 committed stay in the history: the token they held is changed and
  opens nothing, and a rewrite would break the tags and every clone (owner, 22 Dec 2026).
