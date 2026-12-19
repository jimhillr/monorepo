---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 30
added: 2026-12-19
---

Move `all-security-scans.yml` (weekly gitleaks over history, resource sweep, live threat checks) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). gitleaks needs git and a binary, so this runs as a Cloudflare Container step (Jim chose this 2026-12-20; distroless image per decision 0050); the HTTP parts (sweep, threat-live) can move first as Worker steps. Done when every part runs from the engine and the workflow is deleted.
