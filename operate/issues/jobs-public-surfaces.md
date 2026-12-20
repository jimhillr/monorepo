---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 21
added: 2026-12-19
---

Move `all-public-surfaces.yml` (weekly inventory and audit of every public surface) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). Port `standards/scripts/threat-live.sh surfaces` to Rust; keep the inventory files where the risk pages read them. The push trigger is a check on changed wrangler files, so move that part into PR CI or drop it if the weekly run is enough. Done when the job runs live and the workflow is deleted.
