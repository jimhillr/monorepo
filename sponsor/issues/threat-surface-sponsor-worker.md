---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

The sponsor Worker deploys to jimhillr-sponsor.jim-hill-r.workers.dev ([mise.toml](../mise.toml)), but the `pages` and `go` surfaces in [threat.toml](../docs/threat.toml) have no `headers` (THR-007). The public surfaces audit (2026-12-09) gave the `pages` surface its workers.dev URL and listed both surfaces' endpoints, which cleared THR-004; point `headers` at the Worker source that sets `SECURITY_HEADERS` ([routes.rs](../src/routes.rs)) before the next Monday live check, which probes the URL for every header in security rule 3.
