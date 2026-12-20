---
added: 2026-12-02
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 10
---

# Zero-trust Phase 0: shared Access verifier crate and Access IaC in infra

- Plan: [2026-12-zero-trust-dev-plane.md](../plans/2026-12-zero-trust-dev-plane.md)

Extract Cloudflare Access JWT parsing, claim validation, CSRF same-origin checks, and WebCrypto RS256 JWKS verification from `secrets/service/src/access.rs`, `secrets/service/src/glue_sessions.rs`, and `pane/cloudflare/src/access.rs` (landed in PR [#1125](https://github.com/jimhillr/monorepo/pull/1125)) into a shared dev-plane Rust library crate at `secrets/access` (package `secrets_access`), adding service-token `common_name` validation alongside human `email` validation and keeping fail-closed `503` behavior when `ACCESS_TEAM` or `ACCESS_AUD` is unset. Switch `secrets/service` and `pane/cloudflare` to depend on `secrets_access` with no behavior regression. In `infra`, generate `terrars` bindings for `cloudflare_zero_trust_access_application` and `cloudflare_zero_trust_access_policy` (unless already added by the companion `pane` Access IaC PR), allowlist them in `infra/src/guard.rs` as `credential-change` resources (decision 0010, IAC-002/IAC-004), and register Cloudflare Zero Trust Free (50 seats, $0 budget) in `standards/radar/radar.json`, `standards/radar/limits.toml`, and `standards/settings.toml`.
