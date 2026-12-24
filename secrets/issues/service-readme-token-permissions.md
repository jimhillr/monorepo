---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

The Safety section of the [service README](../service/README.md#safety) says the token has Contents, Pull requests and Issues write and no Workflows, "so it can't change settings or CI". Since PR 1977 there are two tokens ([github.rs](../service/src/github.rs)): `session_token_request` is read only, and `relay_token_request`, which never leaves the Worker, has Contents, Workflows, Pull requests and Issues write, so a relay push can change workflow files on a `claude/*` branch. The README's own route table and [threat.toml](../docs/threat.toml) already say so. Rewrite the bullet to name both tokens. [report](../docs/audits/2026-12-23-secrets-decision-drift.md#5-the-service-readme-understates-what-the-relays-token-can-do).
