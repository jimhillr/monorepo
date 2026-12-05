---
name: Memory harvest
runner: claude
schedule: "20 0 * * *"
timezone: UTC
state: off
---

# Memory harvest scheduled task

**Off (2026-12-05):** no "Memory harvest" scheduled task exists on the
project, so memory is harvested only when a thread runs the
`memory-harvest` skill by hand. Creating it from the prompt below is
tracked in [an issue](../../../jimhillr/issues/scheduled-tasks-off-or-stale.md).

The prompt of the "Memory harvest" scheduled task in the Claude project.
Every day at 00:20 UTC, just after the forges' daily PR budgets reset, it
starts a fresh run that follows the `memory-harvest` skill: Claude memory
is short-term and is pushed into the repo at least once a day (Jim,
2026-11-29; "Claude memory is short-term" in `AGENTS.md`). When this file
changes, an agent recreates the task with the new prompt once the PR
merges, since a task that starts fresh runs can't be edited in place, and
updates the table in `jimhillr/docs/agent-operations.md`.

History:

- 2026-11-29: created (Jim: "The internal claude memory should be
  considered short term memory to be pushed to the monorepo at least once
  per day").

## Prompt

```text
Memory harvest (daily, 00:20 UTC) for Jim's Claude project on the monorepo (GitLab jim.hill.r/monorepo, mirrored to GitHub jimhillr/monorepo). This prompt is kept in standards/docs/scheduled-tasks/memory-harvest.md on main. Jim, 2026-11-29: "The internal claude memory should be considered short term memory to be pushed to the monorepo at least once per day."

1. Follow the memory-harvest skill (.agents/skills/memory-harvest/SKILL.md) on the latest main, with the project memory folder this session names. Respect the forge write budgets in standards/reviewers.toml and stop on any rate-limit answer.
2. Open at most one PR (or extend today's audit harvest PR or yesterday's open memory harvest PR), docs only, as a draft, through the open-pull-request skill.
3. Prune only covered memories (chores memory prune --apply), then rewrite MEMORY.md to the kept and pending lines plus pointers.
4. Post one line in the thread: what moved, which PR holds it, and the pending, covered and kept counts. If a PR needs Jim's approval, end by asking him to approve it, one card. Otherwise resolve the thread.
```
