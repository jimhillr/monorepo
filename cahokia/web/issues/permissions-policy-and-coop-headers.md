---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`web/public/_headers` sends the five headers security rule 3 requires, but no `Permissions-Policy` and no `Cross-Origin-Opener-Policy`. Cahokia uses no camera, microphone, location, payment or USB, so an injected script or a future third-party one shouldn't be able to ask for them; and COOP `same-origin` stops a page that opened Cahokia from keeping a handle on its window across the Auth0 redirect. Add `Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()` and `Cross-Origin-Opener-Policy: same-origin`, check sign-in still works (it is a full-page redirect, not a popup), extend `pages_headers_send_the_security_headers` in `web/tests/headers.rs`, and consider adding both to rule 3 for every site. Found by the [risk audit 2026-11-29](../../docs/audits/2026-11-29-cahokia-risk.md).
