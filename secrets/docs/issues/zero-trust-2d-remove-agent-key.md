---
added: 2026-12-20
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 34
blocked_by: [secrets/docs/issues/zero-trust-2c-access-in-front-of-secrets.md]
---

# Zero-trust 2d: remove the static agent key

- Part of [Phase 2](zero-trust-phase-2-migrate-claude-to-zero-trust.md). After [2c](zero-trust-2c-access-in-front-of-secrets.md) has run a full day of threads and scheduled tasks with no agent-key calls in the log.

Remove `AGENT_KEY` checks from `secrets/service` and `JIMHILLR_AGENT_KEY` from `chores creds`, delete the Worker secret through IaC, and add a human task for Jim to delete the `X-Jimhillr-Agent-Key` network secret (no API for it). Close [service-agent-key-rotation.md](service-agent-key-rotation.md) as superseded, drop its rows from `standards/docs/secret-rotation.md` and `standards/settings.toml`, and update [claude-setup.md](../../../standards/docs/runbooks/claude-setup.md), [jimhillr-environment.md](../../../forge/docs/runbooks/jimhillr-environment.md) and the plan's secret counts.
