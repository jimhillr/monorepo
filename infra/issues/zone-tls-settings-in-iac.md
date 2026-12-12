---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

The `cloudflare` stack sets every zone's TLS settings (`TLS_SETTINGS` in [zones.rs](../src/stacks/zones.rs), jimhillr.com since 2026-12-12): SSL mode Full (strict), minimum TLS 1.2, TLS 1.3 on, Always Use HTTPS on, Automatic HTTPS Rewrites on. Still to do: add zone HSTS (max-age one year, include subdomains) once every host on the zone serves HTTPS (after the [www](../../jimhillr/issues/www-serve-www-jimhillr-com.md) and [me](../../me/issues/serve-jimhillr-com.md) moves), apply the same settings to eel.education when it moves ([move eel.education DNS](../../issues/human/move-eel-education-dns-to-cloudflare.md)), and have the public surfaces run check that each host refuses plain HTTP with a redirect. A custom domain without these settings could answer over plain HTTP or old TLS, which breaks "encrypt everything in transit" (Jim, 2026-12-09; [encryption audit](../../risk/docs/audits/2026-12-09-encryption-at-rest-and-in-transit.md)). Done: HSTS on for every zone, `tofu plan` shows no drift, and the run checks pass.
