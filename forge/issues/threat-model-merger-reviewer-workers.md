---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

The weekly live threat check (All Security Scans, the Security scans badge in pane and the README) fails because the Workers `jimhillr-forge-merger` and `jimhillr-forge-reviewer` are deployed but no `docs/threat.toml` has a surface on their workers.dev addresses. Add `forge/docs/threat.toml` (format in [security.md](../../standards/docs/security.md)) with a surface for each Worker's workers.dev URL, pointed at a path that must refuse an unsigned request (for the reviewer, POST-only `/v1/webhooks/github` and `/v1/sweep`; a GET of `/health` answers 200, so give the surface the access it really has), a `[[surface.endpoint]]` for every route each answers (THR-010; the merger: `/health`, `/version.json`, `/v1/coordinator`, `/v1/parity`, `POST /v1/lease`, `POST /v1/report`, `POST /v1/webhooks/github`; the reviewer: `/health`, `/version.json`, `POST /v1/webhooks/github`, `POST /v1/sweep` until [#1353](https://github.com/jimhillr/monorepo/pull/1353) moves it to a service binding), its secrets (the gate and reviewer App keys, webhook secrets) and threats (gate takeover, forged webhook, token leak). This is item 4 of [forge phase 1](../docs/issues/forge-phase-1-risk-domain.md), narrowed to what the live check needs.
