---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Both sparkhill sites send the five headers security rule 3 requires but no `Permissions-Policy` and no `Cross-Origin-Opener-Policy` (`webapp_cloudflare/_headers`, `website/_headers`). Blue Eel needs no camera, microphone, location, payment or USB, and is used by children, so no script should be able to ask for them. Add `Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()` and `Cross-Origin-Opener-Policy: same-origin` to both, and extend `release_adds_the_security_headers` and the website's header test. Found by the [risk audit](../docs/audits/2026-12-05-blueeel-risk.md#smaller-notes).
