---
name: Weekly human issues digest
runner: claude
schedule: "41 5 * * 1"
timezone: America/New_York
state: off
trigger: trig_01JcHcEiwvnwhjQWHKvf4tYd
---

# Weekly human issues digest scheduled task

The prompt of the "Weekly human issues digest" scheduled task in the
Claude project: every Monday at 5:41 New York a fresh run follows the
`human-issues-digest` skill and sends Jim one message listing what waits
on a person (decision 0002, "Tasks only a person can do" in `AGENTS.md`).

**Off (2026-12-05):** disabled since 2026-11-28. Its prompt still names
`HUMAN_ISSUES.md` and setup PR #597, both gone; the skill itself is
current. Refreshing and re-enabling it is tracked in
[an issue](../../../jimhillr/issues/scheduled-tasks-off-or-stale.md).

History:

- 2026-11-26: created (Jim: bring every task waiting on a person to his
  attention once a week).
- 2026-11-28: disabled.

## Prompt

```text
Weekly human issues digest for the jimhillr/monorepo repository, acting as jimhillr-agt for Jim. Jim asked for this on 2026-11-26: bring every task that is waiting on a person to his attention here in Claude, once a week.

1. Attach the repo (add_repo owner=jimhillr repo=monorepo) if it isn't already, and read AGENTS.md on main. Follow it: no Claude artifacts or docs, everything lives in the repo.
2. If `.agents/skills/human-issues-digest/SKILL.md` does not exist on main yet, the setup PR (#597) hasn't merged. Say so to Jim in one line and stop.
3. Run the `human-issues-digest` skill end to end. It is read-only: gather the open `TODO (human)` lines in `HUMAN_ISSUES.md` and the open `needs-human` PRs, note what is new this week, check which look done, and flag any misfiled manual tasks.
4. Send Jim the digest as one short message, written as the skill says. If nothing is open, say so in one line.

Do not change the repo or GitHub in this run. If Jim replies that a task is done, remove its line in a draft PR following the `open-pull-request` skill.
```
