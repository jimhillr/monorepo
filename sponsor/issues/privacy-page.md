---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

Add a privacy page on the portal's own origin (PH-304, [threat.md](../docs/threat.md) R9): a `GET /privacy` route in `src/routes.rs` and `src/pages.rs`, linked from every page's footer and from `/llms.txt`, saying in plain words what we keep (funnel counts of app, event and placement; no IP, cookie or name), what Stripe keeps (card, name, email, payment) with a link to Stripe's privacy policy, how long, and how to ask us to delete anything. Add its endpoint to [threat.toml](../docs/threat.toml) and a test that the page carries the security headers. Written for sponsors, not copied from internal docs ("Applications never link to GitHub" in AGENTS.md). $0.
