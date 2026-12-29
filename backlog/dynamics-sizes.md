[← Backlog](../BACKLOG.md)

# Rigid bodies at other sizes, steps and lengths of chain

`BENDS`, `TAKES`, `LOOKS` and the rounds were set by the humanoid's figure alone, 1.7 m at 240 steps a
second (#274, #276). The seventeenth review ran a leg under a load, chains that swing, chains held out by
motors, thrown arms and stacks of crates at a hundredth to a hundred times that size, 24 to 2400 steps a
second and 4 to 64 rounds, in a scratch test (29 Dec 2026). What holds is under Design in `CLAUDE.md`.
What doesn't is here, for the items under Later that link to it.

## How a scene is made another size

`s` times as long, a scene has masses `s³` times as great and motors `s⁴` times as stiff, with `s^4.5`
times the damping. Under the same gravity it then does the same at steps `√s` times as long. By that,
at 16 rounds, the foot of a leg that bears a body crept by 7.6e-5 to 5.3e-3 of its size in 10 s, a chain
of three links gained 1.7 to 5.3% of what it had to swing by in 20 s and one of twelve 1.2% at most, and
ten crates stood for 5 s, 8.3e-4 to 4.8e-3 of their size aside, at every size from 0.01 to 100, 2400
steps a second down to 24.

At 240 steps a second whatever the size, a figure a tenth the size has its leg give way, and one a third
the size creeps by 7e-3 at 16 rounds, where a figure's own creeps by 7.6e-4. At 120, a figure's own needs
16 rounds and creeps by 8.5e-3, and at 60 it falls at any.

## A chain that whips

Chains of 3, 6 and 12 links joined by ball joints, let go straight out to the side, swung for 20 s, by
what they gained of what they had to swing by. By the most that a link turns in one step of the first
swing, over 150 runs at sizes 0.1 to 10, 60 to 960 steps a second, 8 and 16 rounds:

| a link turns by | gained over 10% | the most gained |
| --- | --- | --- |
| under 0.1 rad | none | 3.1% |
| 0.1 to 0.2 rad | 3 of 15 at 16 rounds, none at 8 | 17% |
| over 0.2 rad | 18 of 30 at 16 rounds, 10 of 29 at 8 | 16,700 times |

At a figure's size and 240 steps a second, 3, 6 and 12 links turn by 0.09, 0.13 and 0.20 rad, and gain 3%
at most. Twelve links at 60 steps a second turn by 0.74 rad, and gained 17 times at 8 rounds and 3816 at
16. More rounds gain more: three links at 60 steps a second gained 2.7% at 8 and 66% at 16.

`LOOKS` isn't the way: at 1 and 2 more runs gain without end, six links at 60 steps a second 11,605 times
at 1, at 8 three links gain 41% at a figure's size, and by one look before the rounds they gain 1.2 to
1.7 times. `Hold`'s docs say a third of a radian, where it is a tenth.

## Rods held out by stiff motors, started from the last step's

Rods end to end, held out level by a motor at each joint, at a figure's size and 240 steps a second, by
how fast they move after 20 s:

| rods | motors, N m/rad | started | lies still by |
| --- | --- | --- | --- |
| 3 | any, 1e3 to 1e9 | yes | 16 rounds; at 8, those of 1e6 and 1e9 fly at 8.5 m/s |
| 6 | 1e3, 5e4 | yes | 16 rounds |
| 6 | 1e6, 1e9 | yes | never: 1e4 m/s at 8 rounds, 15 at 16, 8 at 32, 4 at 64 |
| 6 | 1e6 | no | 16 rounds, at 4.5e-5 m/s, drooping by 8.9% of their length, 2.2% at 64 |
| 12 | 1e6 | yes | never: `NaN`, or 1e135 m/s |
| 12 | 1e6 | no | never, at 1 to 9 m/s |

With a `most` of 400 or 4000 N m, none goes to `NaN`, and twelve still fly, at hundreds of m/s. At 60
steps a second, or a tenth the size, more rows fly.

`TAKES` trades a motor's pace for the chain it holds. At 0.02, three rods lie still by 8 rounds at any
stiffness, and six nearly by 32, at 3e-3 to 2e-2 m/s, and by 64. At 0.05, six nearly by 64. At 0.2, three
need 32 and six go to `NaN`, and at 0.5 and 1 more do. A leg that bears a body creeps as much at each,
7.5e-4 to 7.7e-4 at 16 rounds, so it is the chains that set it.

## What is a length

`SLOP`, 2 mm, `RISES`, 0.5 m/s, and `MENDS`, 2 m/s and rad/s, are meters whatever the size. Crates that
ease out of each other and aren't started rest `SLOP` deep at each contact: six of them sink by 1.2 cm at
every size, a quarter of a crate of 5 cm. Started, six sink by 0.13 mm at 16 rounds, and twenty by 2.4.

## Stacks

Crates on each other by `each_touch`, each contact started from the nearest place of the last step's. At
240 steps a second, 6 and 10 stand at every size from 0.1 to 10 by 4, 8 or 16 rounds, and 20 by 4 at a
figure's size and over, by 8 at 0.3, and fall at 0.1. At 60, 6 and 10 need 8 rounds, and 20 fall at 16.
Not started, 6 stand by 16 rounds from a size of 0.3 up, and 10 fall or lean at 1 and under.

## Thrown arms

Arms of two thin parts, thrown 400 times each at sizes 0.1 to 10, 60 to 240 steps a second, 8 and 16
rounds: with `BENDS` at 0.0125, 0.05 and 0.2, none comes apart by more than 0.5% of its size, but 1 to 3
of 400 at a size of 0.1, 60 steps a second and 8 rounds. Without it, 4 to 35 of 400 do in every row, by
0.2 to 3.2 times their size.
