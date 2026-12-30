# Bringing something into auburn

auburn holds the physics that more than one game can use. So when a game needs something of the
kind that auburn lacks, or finds a bug in it, that goes here, by a pull request, and not into a copy,
a fork or a workaround in the game.

## What belongs here

- What a second game could use as it is: a shape, a query, a fix, a joint, a contact.
- Not what only one game means by it: a car's tires, a road's slabs, a hero's dash. Those stay in the
  game, built on auburn. When only a part is general, that part comes here.
- Not a world or a broad phase (`CLAUDE.md`, Decisions). For anything else that is larger than a
  function or two, read there first what was decided, and in `DESIGN.md` what was tried.

Something that is still finding its shape can grow in the game first. Say so in the game's
`BACKLOG.md`, and bring it here once it's right, or once a second game wants it.

## How

1. Branch from auburn's `main`, in a worktree of your own if its checkout is in use.
2. Make the change with its tests and docs, by `CLAUDE.md`. A bug comes with the case that showed it.
   What you leave for later goes under Later in `BACKLOG.md`.
3. Try it in the game before it lands, by a line in the game's workspace `Cargo.toml` that stays on
   your machine or on a branch, and never reaches the game's `main`:

   ```toml
   [patch.crates-io]
   auburn3d = { path = "../auburn/auburn3d" }
   ```

4. Open the pull request, and say which game needs it and for what. A fix lands once its checks
   pass. What adds to the public API is reviewed first, by a session or a subagent that didn't write
   it: does a second game get by with it as it is, is there one way to do the thing, and does it hold
   to `CLAUDE.md`?
5. Release it, by a version bump in a pull request of its own.
6. In the game, take the patch out, `cargo update -p auburn3d`, and run the game's tests.

## How a game depends on auburn

```toml
auburn3d = "0.7"
```

From crates.io, never by a commit, a branch or a path. The game's `Cargo.lock` holds the version it
was last tested with, so nothing changes under it until `cargo update`. A release that breaks the
API has a new minor version, which `"0.7"` doesn't take by itself.
