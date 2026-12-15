[← Backlog](../BACKLOG.md)

# `CLAUDE.md` down to the rules

`CLAUDE.md` is 137 KB, some 35,000 tokens, and every session in auburn reads it whole before it
starts, the runner's too, paced by the week's use. 125 KB of it is Design: 54 notes, one for each
pull request or review that chose something, each with all it measured. It was 13 KB on 2 Dec, 40
on 4 Dec, 76 on 6 Dec and 134 on 14 Dec, as each pull request adds its note: about 10 KB a day.

Most of a note is the measurement: the times before and after, which loops moved, what else was
tried and how it timed. That is the pull request's, which the note names. What a later change
needs of it is the rule it leaves: what to keep (an `if` in an inline `const` on `Shape::BASIC`,
`vel` as three `f32`s out of line), and what not to try again, and why, in a clause (forced
inline, `collides` moved ten of the basic pairs' loops, #94). A review's note is mostly a check
that the timings before it still hold, and each review checks again that every timing the notes
and the backlog's Later give holds, which grows with them.

What to do: cut each Design note to the rules it leaves a change, a few lines each, with its pull
request's number for the numbers, and each review's to what it settled. Tests, Benchmarks,
Reviews and Decisions stay as they are. Design under about 25 KB.

A `CLAUDE.md` that takes a note from each pull request grows so in any repo agents work in: a
check of its size would be forge's.
