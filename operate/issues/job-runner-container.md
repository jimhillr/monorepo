---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 15
added: 2026-12-23
---

Confirm the [job runner](../job_runner/README.md) works live, its last open step. It is built, and the Push Main run of 2026-12-24 21:12 UTC ([run](https://github.com/jimhillr/monorepo/actions/runs/51665585407)) deployed it. Nobody has yet seen a step pass on Cloudflare.

Its self-test (`git-log` on `main`) runs daily at 06:15 UTC, first on 2026-12-25, and its workflow audit at 10:35 UTC. The results are in the private R2 bucket `jhr-os-p1-qkefkb4y`, which agents can't read. Ask Jim to open [pane](https://pane.jimhillr.com) after 10:35 UTC: the Threats: workflows light says when the audit last ran, or why it couldn't.

If it didn't run, the usual suspects are the Container image, its binding, or the forge refusing Cloudflare's address (the 429s in [github-git-429-probe](../../forge/issues/github-git-429-probe.md)). Done when that light shows a run; then `jobs-security-scans` and [deploys-1](../../forge/issues/deploys-1-delete-pane-redeploy.md) can go on.
