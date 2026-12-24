---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Add the post-quantum half of the gate's signature on main ([forge decision 0010](../docs/decisions/0010-generated-changes.md) point 8). The `gpgsig` header is a long-lived Ed25519 key's ([decision 0022](../docs/decisions/0022-gate-signs-with-one-ssh-key.md), turned on by [gate-signing-turn-on.md](gate-signing-turn-on.md)), because the forges verify only keys on an account. Each landing asks secret management's `POST /sign-cert` for a 15-minute ML-DSA certificate for principal `gate:main` and adds the ML-DSA-65 trailer before the SSH signature, which then covers it. Then refuse unsigned main commits: the gate before it builds on main, the deploy guard (`chores deploy-ref`) before it deploys, and a weekly audit over main's history since the switch date. Break-glass landings get their certificate the same way. Needs ../../secrets/issues/generator-signing-certs.md first.
