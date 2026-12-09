---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Some public hosts are outside every inventory: `jimhillr.com`, `www`, `me` and `app` on Netlify ([jimhillr-com.md](../docs/domains/jimhillr-com.md)) and `blue.eel.education` on Amazon S3 and CloudFront ([eel-education.md](../docs/domains/eel-education.md)). No threat model claims them, so neither the weekly live check nor the weekly public surfaces run probes their headers or what they serve. When each zone moves to Cloudflare ([move jimhillr.com DNS](../../issues/human/move-jimhillr-com-dns-to-cloudflare.md), [move eel.education DNS](../../issues/human/move-eel-education-dns-to-cloudflare.md)), define every DNS record in the `cloudflare` stack (`cloudflare_dns_record`), so `threat surfaces` lists each host and THR-012 fails until a threat model claims it. Until then, if the hosts stay up for more than a month, claim them in the owning project's threat model (the Netlify site in `me`, the old Blue Eel in `sparkhill`) so the live check probes them. Found by the public surfaces audit ([report](../../risk/docs/audits/2026-12-09-public-surfaces.md)).
