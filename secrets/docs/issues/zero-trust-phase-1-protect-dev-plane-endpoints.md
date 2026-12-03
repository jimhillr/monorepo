---
added: 2026-12-02
kind: todo
priority: backlog
tags: [agent-generated]
epic: "secrets / Zero-trust dev plane"
order: 20
---

# Zero-trust Phase 1: protect all dev-plane endpoints behind Cloudflare Access

- Plan: [2026-12-zero-trust-dev-plane.md](../plans/2026-12-zero-trust-dev-plane.md)

After Phase 0 lands, define and import IaC-managed Cloudflare Access applications and minimal Bypass policies in `infra/src/stacks/cloudflare.rs` for every live dev-plane Worker (`jimhillr-pane`, `jimhillr-secrets`, `jimhillr-forge-merger`, `jimhillr-tofu-state`), covering the exact status/version bypass paths from [status-phase-3-access-bypass.md](../../../deploy/docs/issues/status-phase-3-access-bypass.md), `/device/*` on the broker, and OIDC routes on `forge/merger`. Wire `secrets_access` JWT verification (fail-closed `503` when `ACCESS_TEAM`/`ACCESS_AUD` unset) into `pane/cloudflare` (`/api/*`), `forge/merger` (`/v1/coordinator`, `/v1/parity`), `tofu_state`, and `forge/gate` (`/v1/poll`, `/v1/approved/*` before its first live deploy). Update `pane/docs/threat.toml` to `access = "cloudflare-access"`, add `secrets/docs/threat.toml` and `forge/docs/threat.toml`, and verify `threat live` passes after Jim's `infra-credentials` approval (decision 0010).
