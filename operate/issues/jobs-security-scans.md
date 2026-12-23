---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 30
added: 2026-12-19
---

Move `all-security-scans.yml` (weekly gitleaks over history, resource sweep, live threat checks) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). gitleaks needs git and a binary, so this runs as a Cloudflare Container step (Jim chose this 2026-12-20; distroless image per decision 0050); the HTTP parts (sweep, threat-live) can move first as Worker steps. The Linux step is the job runner ([operate/job_runner](../job_runner/README.md)): add a `gitleaks` step to its allow-list (the static gitleaks binary copied into its image by digest; a full-depth checkout; gitleaks' `git` mode runs the `git` binary, which the image leaves out, so this step picks between a static git in the image and feeding gitleaks the history another way) and call `POST /run` from the job engine through a `[[services]]` binding to the runner, added after the runner's first deploy so the bound Worker exists. Done when every part runs from the engine and the workflow is deleted.
