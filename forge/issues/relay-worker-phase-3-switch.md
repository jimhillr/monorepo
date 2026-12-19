---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Phase 3 of [forge decision 0015](../docs/decisions/0015-relay-in-forge.md), after [phase 2](relay-worker-phase-2-build.md) is deployed and the relay host is allowed. Point `chores creds push|delete|pr|change` and the clone URL at the relay host with a relay token from secret management, push a `claude/*` branch and open a PR through it, and check a push to main is refused. Then delete the relay routes, `git_relay.rs`, `routing.rs`, `changes.rs`, `glue_relay.rs` and the branch-route and write-budget state from [secrets/service](../../secrets/service/README.md), take the relay exception out of [secrets/AGENTS.md](../../secrets/AGENTS.md), and update [session-clone.md](../docs/runbooks/session-clone.md). $0.
