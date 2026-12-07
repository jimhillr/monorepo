---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Generated changes / Phase 2: pane opens generated PRs"
order: 20
added: 2026-12-07
---

Make pane write its repo data through generated PRs ([forge decision 0010](../../forge/docs/decisions/0010-generated-changes.md)): with the token the broker mints for `jimhillr-pane-app`, create commits on a `generated/pane-<feature>/<id>` branch through the GitHub API, open the PR out of draft with a fixed description ending in `Generated-by: pane-<feature>`, batch writes so one PR carries many records, and show the record as saving until the gate lands it. Then add the `[generators.pane-<feature>]` entry to `standards/reviewers.toml` (Jim approves; minting domain) with the narrowest glob and caps. Done when one pane write lands on main with only the reviewer's approval.
