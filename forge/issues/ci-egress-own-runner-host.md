---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "CI egress denied by default (forge decision 0020)"
order: 70
added: 2026-12-21
---

Phase 6 of [forge decision 0020](../docs/decisions/0020-ci-egress-denied-by-default.md): when our own runner seat exists ([private GitHub phase 4](private-github-phase-4-own-runner.md)), enforce [egress.toml](../ci/egress.toml) at the host, outside the job (firewall plus resolver on the host or container network), so a job with root can't undo it. Done when the seat refuses an off-list host from a job that runs as root.
