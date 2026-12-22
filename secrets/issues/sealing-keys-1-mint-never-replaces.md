---
kind: fix
priority: priority
tags: [agent-generated]
epic: "secrets / Keys that seal things / Phase 1: Infra Mint never replaces one"
order: 10
added: 2026-12-22
---

Close the trap in [secrets decision 0005](../docs/decisions/0005-own-keys-only-where-needed.md) ("A trap in Infra Mint", item 5): today `infra mint` makes a credential whenever its secret is missing from a target and writes the new value to every target ([infra/src/mint/mod.rs](../../infra/src/mint/mod.rs) `wanted`/`put`), so a deleted `production` secret or a changed `targets` silently replaces a key that seals something. Add `seals = true` to every `authz-key` and `data-key` credential and to `state-passphrase` in [infra/docs/secrets.toml](../../infra/docs/secrets.toml) ([infra/src/declared.rs](../../infra/src/declared.rs) requires it for those kinds). For such a credential, refuse to make it when its public recipient is committed (`<project>/authz/recipient.pub`, `<project>/authz/data.pub`) or, for the state passphrase, when any stack has state; refuse any change to its `targets` until the sealed hand-off exists; and fail the run naming its rebuild steps (reseal grants from Auth0, or `tofu import`) instead. Unit tests for each refusal in `infra/src/mint/tests.rs`. Credential-adjacent: Jim approves.
