---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

[web/public/_headers](../web/public/_headers) sends the five headers security rule 3 requires but not `Permissions-Policy` or `Cross-Origin-Opener-Policy`, which Blue Eel already sends ([sparkhill/blue_eel_cloudflare/_headers](../../sparkhill/blue_eel_cloudflare/_headers)). Bear Down runs two third-party scripts with full page access, Cloudflare Turnstile and the Web Analytics beacon, and needs no camera, microphone, location, payment or USB. Add `Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()` (check Cloudflare's Turnstile docs for any feature its iframe needs and allow only that to challenges.cloudflare.com) and `Cross-Origin-Opener-Policy: same-origin`, extend the headers test, and run the live-scores Playwright test to prove Turnstile still mints a pass. Also name Turnstile (script-src and frame-src challenges.cloudflare.com) in BEAR-T2 of [docs/threat.toml](../docs/threat.toml), which names only the beacon. Cookbook has the same to-do ([cookbook/issues/permissions-policy-and-coop-headers.md](../../cookbook/issues/permissions-policy-and-coop-headers.md)). Found by the [risk audit 2026-12-23](../docs/audits/2026-12-23-bear_down-risk.md).
