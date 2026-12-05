# deploy issues

## Status endpoints

Goal: every deployed Pages site, game web build, and Cloudflare Worker answers `/livez`, `/readyz`, `/startupz`, `/healthz`, `/infoz`, and `/version.json` per [deploy decision 0002](../docs/decisions/0002-status-endpoints.md) (accepted by Jim on 2026-12-03).

- **Phase 1** (`order: 10`, ready now): static files + `_headers` for all 7 Pages sites and game builds, plus updated CD post-deploy checks.
- **Phase 2** (`order: 20`, after Phase 1): shared `jimhillr_status` library crate wired into all 6 deployed Workers (`telemetry`, `tofu_state`, `forge/merger`, `forge/reviewer`, `secrets/broker`, `pane`, plus local-only `forge/gate` before deploy) and audit rule `DEP-001`.
- **Phase 3** (`order: 30`, after Phase 2): Cloudflare Access bypass for `pane`'s status paths (`infra-credentials` approval by Jim, decision 0010).
- **Phase 4** (`order: 40`, after Phase 2 + observability project): watchdog probing and incident paging (standards decision 0023).
