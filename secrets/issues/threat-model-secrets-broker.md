---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

The secrets broker, the public Worker that mints forge tokens, has no `docs/threat.toml` (THR-001), so the public surfaces inventory (`threat surfaces`) shows `jimhillr-secrets.jim-hill-r.workers.dev` and its preview URLs as unclaimed (THR-012). Write [docs/threat.toml](../docs/threat.toml) with one surface for the workers.dev host and a `[[surface.endpoint]]` per route in [glue.rs](../broker/src/glue.rs): `GET /health` and `GET /version.json` (public), `POST /device/start`, `/device/poll` and `/device/refresh` (public device flow; say what an unapproved caller can learn or exhaust), `GET`/`POST /admin/approve`, `GET /admin/sessions` and `POST /admin/sessions/revoke` (cloudflare-access, and the Worker verifies `Cf-Access-Jwt-Assertion` itself), `POST /mint` and `POST /stop` (token: `AGENT_KEY` or an approved 24-hour session). Add its secrets with their settings and threats (a leaked agent key, a forged approval, an old version's `/mint` on a preview URL). The surface's `url` should be a path that must refuse an unsigned request, such as `/admin/sessions`. Found by the public surfaces audit ([report](../../risk/docs/audits/2026-12-09-public-surfaces.md)).
