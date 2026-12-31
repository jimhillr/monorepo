---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 7: flip to private"
order: 70
added: 2026-12-06
---

Prepare the flip for Jim ([plan](../docs/plans/2026-12-private-github.md)). When Jim has turned the Containers CI seat on (he keeps GitHub runners and a public repo until cash flow allows, 2026-12-06), the minutes ledger shows seven days in a row under 60% of the private allowance (projected) and phases 1 to 6 are done: confirm the main guard from phase 6 passed its drill on both forges (no GitHub Pro: Jim, 2026-12-06); write the human task and runbook for flipping GitHub and GitLab to private (steps, what is lost: stars, watchers, public forks; verify; undo); and in the same PR change the free-tier check's repo visibility row so private is expected. Done when Jim has flipped both forges and a normal day uses 0 hosted minutes.

Before the flip (added 2026-12-29): no workflow may still use an environment or its secrets, because GitHub Free gives those to public repositories only. Deploys, Infra Apply and Infra Mint do today, so [phase 5](private-github-phase-5-deploys-off-runners.md) comes first.

Also before the flip (added 2026-12-30): the iPad test (`.github/workflows/pull-request-ipad.yml`) needs a Mac, which costs about $0.062 a minute on a private repository and counts ten times against the free minutes. It switches itself off there, so Blue Eel's iPad app would have no test. Ask Jim whether to run it on a Mac of our own or go without.
