---
name: Weekly deep project review
runner: claude
schedule: "36 6 * * 1"
timezone: America/New_York
state: off
trigger: trig_01P1HyTru9HGz9tL7LkZf361
---

# Weekly deep project review scheduled task

The prompt of the "Weekly deep project review" scheduled task in the
Claude project: every Monday at 6:36 New York a fresh run (a new project
thread) follows the `deep-project-review` skill and opens one PR with a
Marp deck for Jim. Pane's [Reviews page](https://pane.jimhillr.com/reviews)
lists the decks from the rotation table in
[`docs/reviews/README.md`](../../../docs/reviews/README.md), so a deck
shows there only once its PR lands.

**Off (2026-12-15).** Jim: "Is the weekly review a claude job? I'd like
to rethink that", then "Let's do as much deterministic work as possible
and then only have AI do a check upon request." A deterministic weekly
facts report on the job engine replaces it, and AI reviews run only on
request ([decision 0045](../decisions/0045-deterministic-project-reviews.md)).
The task stays off and is deleted, with this doc, in that decision's
phase 4. The prompt below is what it would have run.

History:

- 2026-11-26: created (`trig_01EKSejBeFtAReES6aGsqf4D`).
- 2026-11-28: disabled; its prompt filed recommendations in the retired
  `ISSUES.md` files. No deck after the 2026-11-28 bogan review, which is
  why pane showed none for the weeks after.
- 2026-12-15: Jim saw no review on pane. Prompt refreshed for issue
  files and `chores pr-body`, and recreated as a fresh-run task
  (`trig_01P1HyTru9HGz9tL7LkZf361`, a run-per-thread task's prompt can't
  be edited in place); the old task was deleted. First run Monday
  2026-12-21.
- 2026-12-15: turned off before its first run, for decision 0045.

## Prompt

```text
Weekly deep project review for the jimhillr/monorepo repository, acting as jimhillr-agt for Jim. The prompt is kept in the repo at standards/docs/scheduled-tasks/deep-project-review.md.

1. Read AGENTS.md and follow it (no Claude artifacts or docs; everything goes in the repo; PRs open as drafts under forge/AGENTS.md; approved vendors and free tiers only). If any session reports overage usage, stop: say so in one line and end.
2. Run the `deep-project-review` skill in `.agents/skills/deep-project-review/SKILL.md` end to end. It picks the next project from the rotation in `docs/reviews/README.md`, writes the Marp deck in `docs/reviews/<YYYY-MM-DD>-<project>/deck.md` with the Scorecard pane reads, records the rotation row, files each recommendation as its own issue file in the project's `issues/` folder (through `chores`, per the `write-issue` skill), and opens one draft PR on a new `claude/deep-review-<project>-<YYYY-MM-DD>` branch with a body from `chores pr-body`.
3. Add jimhillr-agt as the PR's assignee, subscribe to the PR's activity, mark it ready for review once the `Review decks` check and CI are green, and answer Jim's review comments on the deck.

Finish with a short summary: which project was reviewed and why, its state against its goals, the top three blockers, and the PR link. Ask Jim directly to review the deck so the thread shows as waiting on him.
```
