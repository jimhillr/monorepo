---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

CHAOS-008 promises the `controlled_chaos-nightly` release is "rebuilt each night from the latest main that passed CI", but its two `cd` evals only check that each asset exists (HEAD answers 302). A nightly job that stopped publishing for a month would stay green. Add a check that each asset's `updated_at` (GitHub releases API, read-only) is under 48 hours old, as an `http` eval with a body check if the engine can express it, or as a step in `nightly-downloads.yml` that fails the run. On 2026-12-05 both assets were from 2026-12-04 19:49 UTC, so this passes today. See the [audit report](../docs/audits/2026-12-05-controlled_chaos-requirements-reality.md).
