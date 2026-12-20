---
added: 2026-12-20
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 31
---

# Zero-trust 2a: accept an Access service token beside the agent key

- Part of [Phase 2](zero-trust-phase-2-migrate-claude-to-zero-trust.md). Supersedes [service-access-service-token.md](service-access-service-token.md); close that one when this lands.

`secrets/service` accepts a verified `Cf-Access-Jwt-Assertion` whose `common_name` is the declared Claude service token's client ID on every route `AGENT_KEY` opens today (`/mint`, `/stop`, the relay's `/git/*` and `/changes`). `AGENT_KEY` keeps working, so nothing changes for running threads. Log which one each call used. Reuse the RS256 JWKS check in `src/access.rs` (or `secrets_access` if [Phase 0](zero-trust-phase-0-shared-verifier-and-iac.md) lands first) and fail closed when `ACCESS_TEAM` or `ACCESS_AUD` is unset.

Declare the service token in `infra/docs/secrets.toml` and have `infra mint` make it by Cloudflare API (never in OpenTofu state, IAC-002), writing the client ID as a Worker var. Add its rotation row to `standards/docs/secret-rotation.md` and `standards/settings.toml`. Credential change: Jim approves the Infra Mint run (decision 0010). Cost $0 now, at 5x and at 100x (service tokens are free and use no seats).
