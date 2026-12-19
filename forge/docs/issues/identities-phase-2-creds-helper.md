---
added: 2026-11-29
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Machine identities"
order: 20
---

# Machine identities phase 2: `chores creds` and `chores forge mr`

- Plan: [2026-11-machine-identities.md](../plans/2026-11-machine-identities.md) sections 3 and 6
- Builds on: [forge-phase-1-forge-client.md](forge-phase-1-forge-client.md)

- `chores creds` is git's credential helper for every host and the token source for API calls. It reads today's env token and, from phase 3, mints from secret management. It never prints a value. `chores creds clone` clones the primary host over HTTPS.
- `chores forge mr create|update|comment|status` replaces the built-in GitHub PR tools, on every host, under the write budgets.
- Tests with a fake host. A conformance-style check proves no token ever appears in a remote URL, argv or log line.
