---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-13
---

The merger and reviewer Workers answer without the security headers of rule 3 in [security.md](../../standards/docs/security.md#rules) (CSP `default-src 'none'; frame-ancestors 'none'`, `X-Content-Type-Options`, `Referrer-Policy`, `X-Frame-Options`, HSTS). The live check doesn't ask for them today because neither surface in [threat.toml](../docs/threat.toml) is `public`, but `/health` and `/version.json` are public routes and should still send them. Add a shared `SECURITY_HEADERS` constant to `ci_gate` (as `telemetry/src/lib.rs` does), wrap each Worker's `fetch` so every response gets it, and test the constant. A tested version is commit [4ebc2a7](https://github.com/jimhillr/monorepo/commit/4ebc2a79dc727a556d3a9619cb60520452b9010b) of [#1456](https://github.com/jimhillr/monorepo/pull/1456) (`forge/ci/gate/src/headers.rs` and the `fetch` wrappers in `forge/merger/src/lib.rs` and `forge/reviewer/src/glue.rs`); the rest of that PR landed differently in [#1458](https://github.com/jimhillr/monorepo/pull/1458).
