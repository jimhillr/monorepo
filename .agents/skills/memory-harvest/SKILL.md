---
name: memory-harvest
description: Move what agents saved in Claude memory into the monorepo's docs (one pull request a day), record which repo files cover each memory, and prune the memories the repo now holds. Use for the daily "Memory harvest" scheduled task, or when asked to clean up, move or prune Claude memory.
---

# Memory harvest

Claude memory is short-term (Jim, 2026-11-29; "Claude memory is
short-term" in `AGENTS.md`). What agents learn goes into the repo at least
once a day, and a memory is deleted once the repo covers it. `chores
memory` does the bookkeeping; you decide where each fact belongs. Read
`AGENTS.md` first.

```bash
c() { cargo run --quiet --manifest-path chores/Cargo.toml -- "$@"; }
M=<the project's memory folder, as the session's memory section names it>
git fetch origin main
```

## 1. See what is left

```bash
c memory check --dir "$M"
```

Each memory is one of:

- **harvest**: not in the repo yet (overdue once it changed before today).
- **pending**: its `metadata.repo` files aren't on `main` yet, because
  their PR hasn't merged. Leave it, unless that PR was closed: then
  harvest it again.
- **covered**: every file it names is on `main`. Step 4 deletes it.
- **keep**: it stays, for the reason in `metadata.keep`.

## 2. Decide where each harvest memory goes

Read the memory and search the repo for it (`git grep` on `origin/main`).
For each one:

- **Already covered:** the repo says the same thing. Record where:
  `c memory mark --dir "$M" --repo <path>[,<path>#section] <file>.md`.
- **Lasting but missing:** write it into the doc that owns it, then mark
  the memory with that path. Rules Jim gave go in `AGENTS.md` (or the
  project's own `AGENTS.md`) with his words and the date; a decision,
  plan or runbook goes in the owning project's `docs/`; a word's meaning
  goes in `standards/docs/glossary.md`; cloud sandbox workarounds go
  under "Cloud sandboxes" in `standards/docs/git-hooks.md`; how the
  coordinator works with Jim, starts threads and runs scheduled tasks goes
  in `jimhillr/docs/agent-operations.md`. Keep only what a later thread
  needs, not the history of how it was decided.
- **Status of open work** (an MR waiting, a branch, a parked thread): the
  MR or its thread holds it. Mark the memory with the file that MR adds,
  so it turns covered when the MR merges.
- **Must stay in memory:** a pointer the coordinator reads every wake that
  has no repo home yet. `c memory mark --dir "$M" --keep "<why>" <file>.md`.
  Keep these few, and say in the reason when they can go.
- **Wrong or obsolete:** delete the file.

Never write a secret or token value, personal data (such as learners'
names or recordings), or anything Jim said is private into the repo.

## 3. One pull request

Put the day's doc changes in one PR, through the `open-pull-request`
skill, on a branch named `claude/memory-harvest-<YYYY-MM-DD>`. If the
daily audit harvest PR for the same day is open and not yet approved, add
the commit there instead. If yesterday's memory harvest PR is still open,
push onto it rather than opening another. A day with nothing to write
opens no PR. The PR is docs only unless a memory asks for code, which
goes to its own issue file instead (`write-issue` skill).

## 4. Prune

```bash
c memory prune --dir "$M"          # what would go
c memory prune --dir "$M" --apply  # shrink each covered memory to a pointer
```

Only covered memories change, and only once their files are on `main`, so
this is safe to run every day. Each keeps its front matter (with
`metadata.repo`) and one pointer line instead of its text. It isn't
deleted, because a file deleted in a cloud session comes back on the
next memory sync (seen twice on 2026-11-29) while an edit stays; use
`--delete` only where deletes reach the memory store. Then rewrite the index (`MEMORY.md` in the
same folder) so it holds only short lines for the kept and pending
memories and pointers to the repo docs, never a copy of what the repo
says.

## 5. Report

Say in one line what moved, what PR holds it, and how many memories are
pending, covered and kept, for example "Memory harvest: 6 moved into
!91, 12 pending, 9 pruned, 3 kept."
