---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Set every zone's TLS settings in the `cloudflare` stack, never by hand, as each zone moves to Cloudflare ([jimhillr.com, active since 2026-12-09](../../standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md), [move eel.education DNS](../../issues/human/move-eel-education-dns-to-cloudflare.md)): SSL mode Full (strict), minimum TLS 1.2, TLS 1.3 on, Always Use HTTPS on, Automatic HTTPS Rewrites on, and zone HSTS (max-age one year, include subdomains) once every host on the zone serves HTTPS. The jimhillr.com zone is now live with Cloudflare's defaults (2026-12-09: SSL mode Full, not strict; Always Use HTTPS off), so start there; every app we deploy is otherwise on `pages.dev` or `workers.dev`, which are HSTS-preloaded and HTTPS only; a custom domain without these settings could answer over plain HTTP or old TLS, which breaks "encrypt everything in transit" (Jim, 2026-12-09; [encryption audit](../../risk/docs/audits/2026-12-09-encryption-at-rest-and-in-transit.md)). Done: the stack sets them for every zone it defines, `tofu plan` shows no drift, and the public surfaces run checks that each host refuses plain HTTP with a redirect.
