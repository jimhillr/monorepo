---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Status endpoints / Phase 1: static sites"
order: 10
added: 2026-12-03
---

Implement Phase 1 of [deploy decision 0002](../docs/decisions/0002-status-endpoints.md) (points 1, 3, 4 and 6). Update the shared static deploy tasks ([`cloudflare-pages.toml`](../../standards/tasks/cloudflare-pages.toml), [`bevy-game.toml`](../../standards/tasks/bevy-game.toml), and static asset generation in [`cloudflare-worker-assets.toml`](../../standards/tasks/cloudflare-worker-assets.toml)) — using a Rust `chores` subcommand rather than growing shell (QUAL-404) — so every Pages site (`bear_down/cloudflare`, `cahokia/cloudflare`, `controlled_chaos`, `cookbook/cloudflare`, `design_system/preview`, `sparkhill/cloudflare`, `sparkhill/blue_eel_cloudflare`) and game web build writes `livez`, `readyz`, `startupz` (each `live`), `healthz` (`{"status": "live"}`, no list of checks and no versions, [the 2026-12-28 amendment](../docs/decisions/0002-status-endpoints.md#amendment-2026-12-28-live-or-degraded-never-why)), `infoz` (`serviceId`, `plane`, `kind`, `version`, `commit`, `deployed_at`, `run`, `dependencies.services` for browser-side upstreams such as Auth0 and telemetry, `links`), and keeps `version.json` as its subset. Generate or merge `_headers` rules setting exact `Content-Type` and `Cache-Control` (`public, max-age=300` for `/infoz`; `no-store` for `/livez`, `/readyz`, `/startupz`, `/healthz`, `/version.json`) for every extensionless status file without clobbering existing site security headers. Update CD post-deploy verification in [`.github/workflows/mise-projects.yml`](../../.github/workflows/mise-projects.yml) to wait for `/startupz` (`200`), verify `/infoz` names the deployed `commit`, require `/readyz` `200` and `/healthz` not `degraded`, and keep `/version.json` passing. Update [`deploy/AGENTS.md`](../AGENTS.md) and add unit tests covering file generation and `_headers` merging.
