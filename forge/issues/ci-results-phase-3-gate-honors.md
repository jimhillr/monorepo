---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 30
added: 2026-12-20
---

Wait for Jim's choice on [decision 0017](../docs/decisions/0017-the-gate-starts-the-run-it-trusts.md) before starting. If he accepts it, delete this file: [gate-started runs](ci-results-gate-started-runs.md) replaces it. If he keeps decision 0016 as written, let the gate honor results ([plan](../docs/plans/2026-12-run-ci-once.md) phase 3) after phase 1 data: add `forge/ci-protected-paths.toml` (itself protected), re-check draws with the results API's own randomness (start at 10%, toward 5% after two clean weeks), top-up runs of only the missing checks on a tier A runner, mismatch handling and revocation, and one `jimhillr/checks` status posted to both forges, required by the `CI` ruleset in `infra`. Done when an ordinary change lands on its author's result and a protected-path change can't.
