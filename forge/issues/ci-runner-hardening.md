---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 33
added: 2026-12-20
---

Harden the runners the gate trusts against the code they test ([decision 0017](../docs/decisions/0017-the-gate-starts-the-run-it-trusts.md) point 8, [research](../docs/research/2026-12-guaranteed-ci-runs.md)). Check jobs hold no forge write token, deploy token or results API token; shared build caches are written only by runs on main and read-only elsewhere; on the Containers seat a supervisor starts each check as an unprivileged user with outbound network limited to an allowlist, and the Durable Object that started the Container records the exit status. Add a test change whose build script tries to write the cache and to read a token, and show both fail. Done when that test is part of the conformance suite.
