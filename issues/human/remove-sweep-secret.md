---
id: HUM-33XQ
added: 2026-12-08
unblocks: no unused credential left on the merger and reviewer Workers
runbook: standards/docs/runbooks/gate-webhook.md
---

## Requirement

After the PR that makes the reviewer's sweep an RPC method has deployed, delete the Worker secret `SWEEP_SECRET` from `jimhillr-forge-merger` and `jimhillr-forge-reviewer`. Jim, 2026-12-08: "Secrets are nice, but can't we restrict this more cleanly through infrastructure", so the sweep now needs no secret.

## Why it can't be automated

Worker secrets are set and deleted only by Jim in the dashboard (secrets/AGENTS.md); no agent token can delete them.

## Runbook

[Remove the old sweep secret](../../standards/docs/runbooks/gate-webhook.md#remove-the-old-sweep-secret-one-time-2026-12-08)
