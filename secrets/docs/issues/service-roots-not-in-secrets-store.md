---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
replaced_by: [secrets/issues/mint-in-pane-4-service-mints-roots.md]
---

Decision 0001 point 2, plan 4.5 and forge decision 0005 point 6 put the GitHub App private keys only in secret management's Cloudflare Secrets Store, never in an env var, and the rotation table says the same. Secret management reads `GITHUB_APP_KEY` and `AGENT_KEY` as plain Worker secrets (`secrets/service/src/glue.rs`), which is the plan's fallback option C. Either bind them from Secrets Store, or record option C as the interim choice in decision 0001 and plan 4.5 and fix the rotation row's "Where". Report: [secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../audits/2026-11-29-secrets-decision-drift.md#3-roots-are-worker-secrets-not-secrets-store).

Now phase 4 of the [mint and approve in pane plan](../plans/2026-12-mint-and-approvals-in-pane.md): [mint-in-pane-4-service-mints-roots.md](../../issues/mint-in-pane-4-service-mints-roots.md).
