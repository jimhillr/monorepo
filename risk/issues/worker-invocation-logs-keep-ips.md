---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

Workers Logs' invocation logs keep every request's headers, the visitor's IP address (`cf-connecting-ip`) included, for days. Every Worker that serves people now turns them off with `[observability.logs] invocation_logs = false`: sponsor (2026-12-12, [threat.md](../../sponsor/docs/threat.md) R8), the jimhillr www Worker, and since 2026-12-23 telemetry (TEL-T6), Blue Eel's API (SPK-T16) and Cookbook's management Worker (COOK-T6); Bear Down live has Workers Logs off altogether. What is left: add a threat-check detector that warns on a Worker with a public surface in its `threat.toml` whose `wrangler.toml` has `[observability]` on without `invocation_logs = false`, and decide for the dev-plane Workers (forge merger, reviewer and probe, secrets, pane, tofu_state, the job engine), which serve agents and Jim rather than end users, whether to turn them off too or record why not. $0.
