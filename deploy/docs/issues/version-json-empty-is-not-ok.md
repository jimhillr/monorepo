---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The live secret management service answers `GET https://jimhillr-secrets.jim-hill-r.workers.dev/version.json` with `200` and `{"commit":"","deployed_at":"","project":"","run":""}` (probed 2026-11-29 16:57 UTC). Secret management and forge/merger serve the route already, but the shared `cloudflare-worker.toml` deploy on main passes no `DEPLOY_*` vars (that is MR !54, still open), so every field is empty. A `200` with an empty commit reads as healthy to an agent debugging it, and both READMEs and doc comments point to `deploy/AGENTS.md`, which doesn't exist on main. Make `version_json` answer `404` with a short reason when `DEPLOY_COMMIT` is empty (decision 0002's "404 only if the deploy didn't write it"), in one shared function rather than the four copies (secret management, merger, and telemetry and tofu_state in !54), and land !54 so the vars are set. Found by the [services audit](../../../standards/docs/audits/2026-11-29-services-pattern-drift.md#2-the-live-broker-says-it-is-nothing), finding 2.
