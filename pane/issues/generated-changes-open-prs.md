---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Generated changes / Phase 2: pane opens generated PRs"
order: 20
added: 2026-12-07
---

Make pane write its repo data through generated PRs ([forge decision 0010](../../forge/docs/decisions/0010-generated-changes.md)): get a 15-minute signing certificate from secret management (`POST /sign-cert`, principal `generator:pane-<feature>`) for fresh in-memory keys, build each commit with `forge_commit` and sign it (Ed25519 SSH `gpgsig` plus the ML-DSA-65 trailer), push it to a `generated/pane-<feature>/<id>` branch with the gate's git wire code using the token secret management mints for `jimhillr-pane-app`, then open the PR out of draft with a fixed description ending in `Generated-by: pane-<feature>`, batch writes so one PR carries many records, and show the record as saving until the gate lands it. Then add the `[generators.pane-<feature>]` entry to `standards/reviewers.toml` (Jim approves; minting domain) with the narrowest glob and caps. Done when one pane write lands on main with only the reviewer's approval.
