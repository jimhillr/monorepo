---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 10
added: 2026-12-06
---

Create the shared-plane `sponsor` project ([plan](../docs/plans/2026-12-sponsorship-portal.md#the-portal)): a Rust Worker on Workers Free with prerendered static pages (`/`, `/<app>`, `/<app>/thanks`), the `/go` POST that validates the form against `apps.toml` and `seats.toml` and redirects to Stripe hosted checkout with `app` and `placement` in the metadata, `/version.json` and the health endpoints, `llms.txt`, no JavaScript, no cookies. Analytics Engine counts per app, placement and event with no identifiers. Include its name check record (docs/names/) for the working name sponsor.jimhillr.com, docs/isolation.md (shared Cloudflare account; how a promoted product deploys its own copy), user guide, cost.toml, threat.toml, a load eval for `/go`, the web rules baseline, and cryptography inventory exceptions for the vendor TLS hops. Its route goes in infra with the jimhillr.com zone. $0 fixed, about two sessions.
