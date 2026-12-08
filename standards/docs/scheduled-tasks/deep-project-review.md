---
name: Weekly deep project review
runner: claude
schedule: "36 6 * * 1"
timezone: America/New_York
state: off
trigger: trig_01EKSejBeFtAReES6aGsqf4D
---

# Weekly deep project review scheduled task

The prompt of the "Weekly deep project review" scheduled task in the
Claude project: every Monday at 6:36 New York a fresh run follows the
`deep-project-review` skill and opens one PR with a Marp deck for Jim.

**Off (2026-12-05):** disabled since 2026-11-28. Its prompt still files
recommendations in `ISSUES.md` files, which are retired (issue files
since decision 0006). Refreshing
and re-enabling it is tracked in
[an issue](../../../jimhillr/issues/scheduled-tasks-off-or-stale.md).

History:

- 2026-11-26: created.
- 2026-11-28: disabled.

## Prompt

```text
Weekly deep project review for the jimhillr/monorepo repository, acting as jimhillr-agt for Jim.

1. Read AGENTS.md and follow it (no Claude artifacts or docs; everything goes in the repo; PRs open as drafts; approved vendors and free tiers only).
2. If `.agents/skills/deep-project-review/SKILL.md` does not exist on main yet, stop: the setup PR (#585) hasn't merged. Say so in one line and end.
3. Run the `deep-project-review` skill end to end: pick the next project from the rotation in `docs/reviews/README.md`, study it in depth (purpose, long-term goals, progress against them and what is holding it up, features, user experience, architecture, security, performance, quality and testing, operations and cost), write the Marp deck in `docs/reviews/<YYYY-MM-DD>-<project>/deck.md`, record the rotation row, file the recommendations as TODOs in the project's ISSUES.md, and open the PR on a new `claude/deep-review-<project>-<YYYY-MM-DD>` branch.
4. Add jimhillr-agt as the PR's assignee, subscribe to the PR's activity, mark it ready for review once the `Review decks` check is green, and answer Jim's review comments on the deck.

Finish with a short summary: which project was reviewed and why, its state against its goals, the top three blockers, and the PR link.
```
