---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`AuthError::ParseError` is returned from 11 places (issuer URL, redirect URL, callback URL, authorize URL in `flow.rs` and `native/loopback.rs`) with `map_err(|_| ...)`, so a bad Auth0 setting in cahokia shows only 'parse error', with no hint which URL or why ([audit](../../standards/docs/audits/2026-11-29-quality-pattern-drift.md)). Make it carry what was parsed and the `url::ParseError` as its `#[source]` (or use `ConfigError` with the setting's name). A refused sign-in (`AuthorizationDenied`, `TokenRefused`) and an unreachable tenant (`Unreachable`) already say why. Also: `AuthError::Unknown` is never constructed outside tests, so remove it (QUAL-210); most variants end in `Error` (clippy pedantic `enum_variant_names`, so `TokenExchangeError` becomes `TokenExchange`); and every cause is flattened to `String`. Keep `Clone` by wrapping sources in `Arc` if callers need it.
