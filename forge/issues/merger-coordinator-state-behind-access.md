---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

The merger's `/v1/coordinator` and `/v1/parity` are now behind the `forge_merger` Cloudflare Access application in infra and answer only `GET` (the public surfaces fix, 2026-12-12; [forge/docs/threat.toml](../docs/threat.toml)). What is left: the merger should verify `Cf-Access-Jwt-Assertion` itself and fail closed with 503 when `ACCESS_TEAM` or `ACCESS_AUD` is unset, like secret management and pane ([zero trust plan](../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md), SECR-002), with `ACCESS_AUD` taken from infra's `forge_merger_access_aud` output; and the outside watchdog in [operate-page-gate-broken-30-min](../../operate/docs/issues/operate-page-gate-broken-30-min.md) needs an Access service token (a second policy on the app) to read it. Found by the public surfaces audit ([report](../../risk/docs/audits/2026-12-09-public-surfaces.md)).
