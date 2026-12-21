[← Backlog](../BACKLOG.md)

# almanac's token, after two core dumps in #216

On 21 Dec 2026, #216 (82431c5) committed `core.1487981` and `core.1487996` at the repo's root:
the core dumps of two runs of the `own2d` benchmark that panicked in its session's worktree,
which `git add` took with the rest. A core dump holds its process's environment, and a session
the runner starts has `ALMANAC_TOKEN` in its own. The one in the files is the one sessions
still get: its hash is that of the session's that found them, on 21 Dec. The repo is public, so
the token is to be taken as read by others, and only the owner can change it: the server isn't
reachable from a session.

What is done: the two files are out of the tree, and `.gitignore` has `/core.[0-9]*`.

What is left of them: 82431c5 and the four commits after it on `main`, so the tags `v0.7.40`
and `v0.7.41`, and #216's own branch on GitHub. The crates on crates.io don't have them, by
`cargo package --list` of both.

What else they hold: that session's id and its messaging token, which is a local socket's, of
a session that has ended; its paths and the container's hostname. No GitHub or Anthropic token,
by a search for their prefixes.

So that it doesn't happen again, in any project: the runner's container writes a core dump
into the working directory of whatever crashes. `ulimit -c 0` where the runner starts a session
would stop that, which is agents' to do.

## Options

Choose one.

1. **Rotate it, and leave the history.** A new token on almanac and in the runner's environment.
   Whoever has the files then has a token that opens nothing. Nothing changes in this repo.
2. **Rotate it, and rewrite the history.** The same, and `main` rewritten from before #216
   without the two files, force-pushed, with `v0.7.40` and `v0.7.41` moved to the new commits,
   and GitHub asked to drop the old ones, as #216's branch and its caches keep them. Every clone
   and worktree then has to be reset, and it can't be undone. What was fetched before it stays
   fetched.

## Pick

1: once the token is changed, the copies are worth nothing, and a rewrite can't call back what
was read in the hours they were up, while it breaks the tags and every clone.
