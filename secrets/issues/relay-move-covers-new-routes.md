---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

[relay-worker-phase-2-build](../../forge/issues/relay-worker-phase-2-build.md) lists what moves from secret management to `forge/relay` so that secret management only issues tokens ([forge decision 0015](../../forge/docs/decisions/0015-relay-in-forge.md)). It was written 2026-12-19, and the [service](../service/README.md) has since gained `/lfs` with its own R2 bucket, `/gate`, `/runs`, the GitLab copy (`/git/copy`) and the GitHub push path. Name each in that issue as moving, with its bindings, or say why it stays, so phase 2 doesn't leave them behind. `/probe` stops 2026-12-28 and goes with [github-git-429-probe](../../forge/issues/github-git-429-probe.md). [report](../docs/audits/2026-12-23-secrets-decision-drift.md#6-the-relays-move-out-doesnt-name-the-routes-added-since).
