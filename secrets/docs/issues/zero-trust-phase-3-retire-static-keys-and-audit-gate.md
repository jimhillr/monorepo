---
added: 2026-12-02
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 40
blocked_by: [secrets/docs/issues/zero-trust-phase-2-migrate-claude-to-zero-trust.md]
---

# Zero-trust Phase 3: retire static keys and enforce dev-plane Zero-Trust audit gate

- Plan: [2026-12-zero-trust-dev-plane.md](../plans/2026-12-zero-trust-dev-plane.md)

After Phase 2 has run green for a full scheduled cycle: remove `AGENT_KEY` / `JIMHILLR_AGENT_KEY` authentication from `secrets/service`, `chores creds`, and the Claude cloud environment (closing [service-agent-key-rotation.md](service-agent-key-rotation.md) as superseded). Add pinned GitHub/GitLab CI OIDC JWT (or secrets-minted token) authentication to `tofu_state` and retire `TOFU_STATE_READ_PASSWORD` and `TOFU_STATE_WRITE_PASSWORD` from GitHub secrets, `tofu_state`, and `infra mint` (`infra/src/mint/`, declared in `infra/docs/secrets.toml`). Remove retired rows from [secret-rotation.md](../../../standards/docs/secret-rotation.md) and [`standards/settings.toml`](../../../standards/settings.toml). Add an audit check in `chores threat-check` failing any deployed `[planes.dev]` Worker or Pages project that does not declare `access = "cloudflare-access"` and depend on `secrets_access`.
