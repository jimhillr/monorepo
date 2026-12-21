---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI egress denied by default (forge decision 0020)"
order: 50
added: 2026-12-21
---

Phase 4 of [forge decision 0020](../docs/decisions/0020-ci-egress-denied-by-default.md): a `chores` check, run in PR CI, that fails when a workflow job or GitLab job lacks `forge/egress` as its first step, lacks `DO_NOT_TRACK`, `DISABLE_TELEMETRY` or `WRANGLER_SEND_METRICS=false`, names a set missing from [egress.toml](../ci/egress.toml), or allows a host on its `never` list outside a listed exception. Done when a PR that drops the guard or the variables fails.
