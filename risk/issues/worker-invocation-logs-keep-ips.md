---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

Workers Logs' invocation logs keep every request's headers, the visitor's IP address (`cf-connecting-ip`) included, for days. Sponsor turned them off on 2026-12-12 ([threat.md](../../sponsor/docs/threat.md) R8). Check every other `wrangler.toml` with `[observability]` on, set `[observability.logs] invocation_logs = false` where the threat model promises no IP is kept (or the Worker serves people), fix the threat models that say otherwise, and add a threat-check detector that warns on a public Worker with invocation logs on. $0.
