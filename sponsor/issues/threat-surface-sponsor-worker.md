---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

The sponsor Worker deploys to jimhillr-sponsor.jim-hill-r.workers.dev ([mise.toml](../mise.toml)), but no surface in [threat.toml](../docs/threat.toml) has a url on that host (THR-004), and the `pages` and `go` surfaces have no `headers` (THR-007). The weekly live threat check (Security scans in pane) reports a deployed Worker with no surface as unclaimed and fails, so give the surfaces their live URLs and headers before the next Monday run.
