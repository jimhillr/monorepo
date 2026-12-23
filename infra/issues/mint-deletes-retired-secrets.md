---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Let Infra Mint delete a secret whose credential is no longer declared. Today it prunes only copies of credentials still in [docs/secrets.toml](../docs/secrets.toml) (`prune` in [src/mint/mod.rs](../src/mint/mod.rs)), so dropping a declaration leaves its secret behind.

The first one to delete is `SPARKHILL_DATA_OPEN_KEY` in the `production` environment. [PR 1966](https://github.com/jimhillr/monorepo/pull/1966) dropped its declaration ([secrets decision 0005](../../secrets/docs/decisions/0005-own-keys-only-where-needed.md) item 2), but [the Infra Mint run of 2026-12-23 01:45 UTC](https://github.com/jimhillr/monorepo/actions/runs/51221483688) passed while it was still declared, so it was probably made. Nothing was ever sealed to it.

1. Add a `[[retired]]` list to `docs/secrets.toml`: the secret's name, its targets, why, and that nothing sealed to it is kept. A key that seals something kept is refused.
2. Infra Mint deletes each from its targets and passes when it is already gone. Credential change: Jim approves.

Done: `SPARKHILL_DATA_OPEN_KEY` is retired, a mint run has deleted it, and tests cover a delete, a repeat and a refusal.
