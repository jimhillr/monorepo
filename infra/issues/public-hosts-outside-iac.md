---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Some public hosts are outside every threat model: `blue.eel.education` on Amazon S3 and CloudFront ([eel-education.md](../docs/domains/eel-education.md)), and jimhillr.com's four hosts (`jimhillr.com`, `www`, `me`, `app`), whose records are now code in the `cloudflare` stack ([zones.rs](../src/stacks/zones.rs), 2026-12-12) but which no threat model claims yet, so neither the weekly live check nor the weekly public surfaces run probes them and the resource sweep calls their records orphans. The www and me projects claim them as they move onto the zone ([www](../../jimhillr/issues/www-serve-www-jimhillr-com.md), [me](../../me/issues/serve-jimhillr-com.md)). Then teach `threat surfaces` to list every `cloudflare_dns_record` host in `infra/out/cloudflare/main.tf.json`, so THR-012 fails until a threat model claims a new one. When eel.education moves to Cloudflare ([move eel.education DNS](../../issues/human/move-eel-education-dns-to-cloudflare.md)), add it to `zones()`; until then, if `blue.eel.education` stays up for more than a month, claim it in sparkhill's threat model so the live check probes it. Found by the public surfaces audit ([report](../../risk/docs/audits/2026-12-09-public-surfaces.md)).
