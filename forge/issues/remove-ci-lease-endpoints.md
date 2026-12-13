---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

The Gate Land workflow and `chores land` are gone ([forge decision 0007 amendment](../docs/decisions/0007-gate-pushes-to-both-forges.md), PR [#1489](https://github.com/jimhillr/monorepo/pull/1489)), so no CI runner takes leases any more. Remove the coordinator's `POST /v1/lease` and `POST /v1/report` endpoints, the OIDC pins for `gate-land.yml` in [oidc.rs](../merger/src/oidc.rs), the `RUNNERS` hand-out in [coord.rs](../merger/src/coord.rs) (keep the forge-up tracking the Worker's own landing uses) and their README sections, and update [forge/commit/README.md](../commit/README.md) and its Cargo description, which still name `chores land`. Dead code that checks tokens for a job that can't exist is attack surface. $0.
