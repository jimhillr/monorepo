---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 41
added: 2026-12-29
blocked_by: [forge/issues/deploys-5-every-other-deploy.md]
---

Settle the last two "Run on GitHub" links in pane, Weekly CD and Nightly downloads. Neither is a check, so neither gets a Run now button by moving to the [job runner](../job_runner/README.md): [pane decision 0006](../../pane/docs/decisions/0006-start-checks-from-pane.md) allows only checks that change nothing.

1. **Weekly CD** deploys every site again and holds deploy credentials. It becomes a nightly compare of what is live with `main` ([deploys-5](../../forge/issues/deploys-5-every-other-deploy.md), row 4). The compare only reads, so give that a light and Run now.
2. **Nightly downloads** builds the macOS and Android games and publishes them. Cloudflare Containers have no macOS, so it needs a Mac builder Jim picks ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md)). Until then, keep its link.
