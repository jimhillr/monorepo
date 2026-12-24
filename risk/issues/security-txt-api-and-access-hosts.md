---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 6: public dependencies cleared"
added: 2026-12-23
---

Serve `/.well-known/security.txt` on the origins the deploy copy doesn't reach. Every site that deploys static files already serves [security.txt](../docs/security.txt) (THR-014, [standards/docs/security.md](../../standards/docs/security.md#securitytxt)), and the live check probes each public site. Still without it: public API-only Workers (`api.bear-down.jimhillr.com`, `telemetry.jimhillr.com`, the forge probe and the privacy inbox on workers.dev), token hosts (`forge-reviewer`, `tofu-state`) and hosts behind Cloudflare Access (`pane`, `secrets`, `forge-merger`), where Access answers before the Worker. Pick one way and record it: a `security.txt` route in each Worker (`include_str!` of the one source, listed as a `[[surface.endpoint]]`) plus an Access bypass application for that path, or one zone-level Single Redirect rule in `infra` sending `*.jimhillr.com/.well-known/security.txt` to `https://www.jimhillr.com/.well-known/security.txt` (check that it runs before Access and Workers custom domains, and counts against the free plan's redirect rules in `infra/src/guard.rs`). Then widen the live check's targets beyond whole-site surfaces. Done when every public host in `risk surfaces` answers it and the live check is green.
