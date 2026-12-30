# Files that merge

How to lay out files so that pull requests open at the same time rarely
touch the same lines. Jim, 2026-12-30: "We should also do everything we can
to design our files to reduce merge conflicts like we have done with issues
and requirements." It builds on "Small files, so parallel PRs don't collide"
in the root [AGENTS.md](../../AGENTS.md) (Jim, 2026-12-01).

Two kinds of collision count:

- **A conflict.** Both changes touch the same lines, so the gate waits until
  an agent merges `main` in, and Jim approves again.
- **A clean merge that breaks `main`.** Each change passes alone, the lines
  merge, and the result doesn't compile. On 2026-12-29 two changes each
  added a job to one list in
  [`job_lights.rs`](../../pane/model/src/job_lights.rs). The list stated its
  own length, both changed 6 to 7, and `main` held 8 entries.

What collides, measured, is in
[the survey](../../forge/docs/research/2026-12-file-collisions.md).

## Rules

| ID | Rule | Enforcer |
| --- | --- | --- |
| FTM-101 | A list that grows never states its own length. In Rust it is a slice (`&[T]`), not an array (`[T; 7]`). Arrays are for lists that can't grow: months, teams, a fixed set of columns. | Review; [a check is planned](../../chores/issues/growing-list-length-check.md) |
| FTM-102 | Text never repeats a count or a total someone must keep right by hand ("all 37 pages"). Leave it out or have code work it out. | Review |
| FTM-103 | One file per item: an issue, a requirement, a risk, a setting, a glossary term. Name the file by the item's own ID, so two changes that pick the same ID meet as a conflict, not as a duplicate. | The audit, where a folder format exists |
| FTM-104 | Something that is true in one place is written in one place. A page's route, title and test words belong together, not in four parallel lists. | Review |
| FTM-105 | A list that must stay in one file is in sorted order, one entry a line, and a new entry goes in its sorted place, not at the end. Where order means something, say so in a comment. | Review |
| FTM-106 | Notes about a group of issues say the goal and the order, never what is done. A closed issue's file is gone, and `git log` has the rest. | Review |
| FTM-107 | An index is generated or links to a folder. Nobody adds a row by hand. | Review |

Fix what the survey shows, in its order. Don't split a file that hasn't
collided just because it is long: a move is itself a change that every open
pull request on that file collides with.
