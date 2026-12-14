---
kind: todo
priority: priority
tags: [agent-generated]
epic: Job engine
order: 20
added: 2026-12-14
---

Make the weekly push-only `forge conformance` run (cases 1, 2 and 12 on `gitlab-monorepo`) the job engine's first job ([operate decision 0003](../../operate/docs/decisions/0003-job-engine.md), phase 3), after [the engine](../../operate/issues/job-engine-worker.md) exists. Port its one write, the direct push to `main` that must be refused, to git's smart HTTP protocol in Rust so it runs without a git binary in a Workflow step, keep the reads on the GitLab REST API, and give it a job file for Mondays 14:47 New York. Then delete the switched-off agent task in [git-host-conformance.md](../../standards/docs/scheduled-tasks/git-host-conformance.md) and remove that doc.
