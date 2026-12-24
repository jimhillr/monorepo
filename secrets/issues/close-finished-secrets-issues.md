---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Two issue files look finished in code. [agent-github-token-read-only](agent-github-token-read-only.md): `session_token_request` is read only and has a test (PR 1977); what is left is its live check, that a minted token is refused a push. [admin-access-app-in-infra](admin-access-app-in-infra.md): the `secrets_admin` `AccessApp` is in [infra/src/stacks/mod.rs](../../infra/src/stacks/mod.rs) with its import; what is left is the short session (it has the 24-hour default) and the two outputs. Finish or delete each. Then correct three that are partly stale: [rotation-table-missing-live-secrets](../docs/issues/rotation-table-missing-live-secrets.md) (its settings checks now exist), [service-evals-threat-cost](../docs/issues/service-evals-threat-cost.md) (`threat.toml` exists) and [service-changes-are-minting-changes](../docs/issues/service-changes-are-minting-changes.md) (it names `auto-review.sh`, which is gone; the gap itself is still open). [report](../docs/audits/2026-12-23-secrets-decision-drift.md#8-finished-and-stale-issue-files).
