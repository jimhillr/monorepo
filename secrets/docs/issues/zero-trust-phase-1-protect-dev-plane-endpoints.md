---
added: 2026-12-02
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 20
blocked_by: [secrets/docs/issues/zero-trust-phase-0-shared-verifier-and-iac.md]
---

# Zero-trust Phase 1: protect all dev-plane endpoints behind Cloudflare Access

- Plan: [2026-12-zero-trust-dev-plane.md](../plans/2026-12-zero-trust-dev-plane.md)

After Phase 0 lands, define and import IaC-managed Cloudflare Access applications and minimal Bypass policies in `infra/src/stacks/cloudflare.rs` for every live dev-plane Worker (`jimhillr-pane` if not already imported by the companion `pane` Access IaC PR, `jimhillr-secrets`, `jimhillr-forge-merger`, `jimhillr-forge-reviewer`, and `jimhillr-tofu-state`), covering the exact status/version bypass paths from [status-endpoints-phase-3-access-bypass.md](../../../deploy/issues/status-endpoints-phase-3-access-bypass.md), `/device/*` on secret management, OIDC routes on `forge/merger`, and the HMAC-verified `POST /v1/webhook` route on `forge/reviewer`. Wire `secrets_access` JWT verification (fail-closed `503` when `ACCESS_TEAM`/`ACCESS_AUD` unset) into `forge/merger` (`/v1/coordinator`, `/v1/parity`), `forge/reviewer` (manual `POST /v1/sweep` alongside Service Binding fallback per [reviewer-zero-trust-sweep.md](../../../forge/docs/issues/reviewer-zero-trust-sweep.md)), `tofu_state`, and `forge/gate` (`/v1/poll`, `/v1/approved/*` before its first live deploy); `pane/cloudflare` already enforces fail-closed JWT verification on `/api/*` and declares `access = "cloudflare-access"` in `pane/docs/threat.toml` (PR [#1125](https://github.com/jimhillr/monorepo/pull/1125)) and adds same-origin CSRF checks for Phase 3 writes. Add `secrets/docs/threat.toml` and `forge/docs/threat.toml`, coordinate with planned `operate/obs` ([2026-12-agent-observability-zero-trust.md](../../../operate/docs/plans/2026-12-agent-observability-zero-trust.md)), and verify `threat live` passes after Jim's `infra-credentials` approval (decision 0010).
