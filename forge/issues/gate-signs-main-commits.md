---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Make the gate sign every commit it lands on main ([forge decision 0010](../docs/decisions/0010-generated-changes.md) point 8). Today `forge/merger/src/land.rs` builds the landing commit unsigned and `chores land` sets `commit.gpgsign=false`. Each landing asks the broker's `POST /sign-cert` for a 15-minute certificate for principal `gate:main`, adds the Ed25519 SSH `gpgsig` header and the ML-DSA-65 trailer to the commit built by `forge_commit`, and pushes the same bytes to both forges (`chores land` does the same so the fallback makes identical bytes). Then refuse unsigned main commits: the gate before it builds on main, the deploy guard (`chores deploy-ref`) before it deploys, and a weekly audit over main's history since the switch date. Break-glass landings get their certificate the same way. Needs ../../secrets/issues/broker-generator-signing-certs.md first.
