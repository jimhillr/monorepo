---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

A change to secret management deploys without the credential second approval. `secrets/service/**` and `chores/src/creds.rs` are in no `credential` or `minting` path in `standards/reviewers.toml` and not in `BLOCK_PATHS` in `standards/scripts/auto-review.sh`, and `push-main.yml` redeploys `secrets/service` with the routine `jimhillr-deploy` token on every merge that touches it. Plan 4.7 (row 1) and decision 0001's downsides say a secrets change is a `minting` change that needs Jim under decision 0010. Add `secrets/**` and `chores/src/creds.rs` to the `minting` paths and to `BLOCK_PATHS`, and until the passkey flow exists deploy secret management only from a job in the `infra-credentials` environment. Report: [secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../audits/2026-11-29-secrets-decision-drift.md#1-broker-changes-skip-the-second-approval).
