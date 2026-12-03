---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`web/public/_headers` sends the five headers security rule 3 requires but not `Permissions-Policy` or `Cross-Origin-Opener-Policy`. A recipe site needs no camera, microphone, location, payment or USB, so `Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()` takes those away from any script on the page, PostHog's included. `Cross-Origin-Opener-Policy: same-origin` keeps other sites' windows from scripting this one. Add both, a test next to `pages_headers_send_the_security_headers` in `web/src/main.rs`, and check that sign-in (if it is still there) and PostHog still work. Cahokia has the same issue (`cahokia/web/issues/permissions-policy-and-coop-headers.md`); if more projects need it, it may belong in rule 3 itself. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-risk-risk.md).
