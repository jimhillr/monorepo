---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-28
---

Rename the names that code still checks so "risk" means only risk to end users (AGENTS.md, Jim 2026-11-28). The docs sweep (GitLab MR, 2026-11-28) reworded prose; these need code, so they wait for GitHub or GitLab unblock level 2:

- The eval verdict `at-risk` / "at risk" (evals engine, pane, `standards/docs/evals.md`, `eval-<id>-eval-at-risk.md` issue names): it means "might not be met", not user risk. Suggest `wobbly` or `amber`, Jim to pick.
- The attention tags `threat-risk-changed` and `threat-risk-unchanged` (`chores badges`, PR-001, pull-requests.md). Keep "risk" only if the tag tracks end-user risk; otherwise `threat-changed`.
- `## Risk changes` and `chores pr-body --risk`: narrow the section to risk to end users (privacy, data, security), and move reliability notes to Details. Update the PR template, the open-pull-request skill and PR-001.
- Code comments that say "low-risk PRs" (pane/model/src/acks.rs, pane/web/src/acknowledge.rs): say "low-impact".

Done when `git grep -i risk` outside quotes of Jim finds only end-user risk.
