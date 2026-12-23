---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 16
added: 2026-12-23
---

After the [job runner](job-runner-container.md) lands, add `DEPLOY_PRIVATE = "1"` to the `[env]` table of `operate/job_runner/mise.toml`, and the project to `test_a_private_worker_deploys_after_one_landing` in `jimhillr/workflow_tests`. A Worker with no public address and without that line deploys only when a push happens to run everything ([mise.md](../../standards/docs/mise.md), "Deploys"). $0.
