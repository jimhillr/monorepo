---
id: HUM-WZTM
added: 2026-11-28
unblocks: issues/jimhillr-com-phase-3-dns-as-code.md
runbook: standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md
---

## Requirement

Add jimhillr.com to the Cloudflare account on the Free plan, recreate its four Netlify DNS records (apex, www, me, app, all pointing at jimhillr.netlify.app; no email records) as DNS-only CNAMEs, and change the nameservers at AWS (the registrar) from Netlify DNS to Cloudflare's. Unblocks phase 3 and every site's move to <name>.jimhillr.com (plan standards/docs/plans/2026-11-jimhillr-com.md, decision 0031). Do it only after Jim accepts 0031.

## Why it can't be automated

Adding a zone and changing a domain's nameservers are account-level actions on a domain Jim pays for; the registrar has no API agents may use, and agents never hold a credential that can move a domain.

## Runbook

[Move jimhillr.com's DNS from Netlify to a free Cloudflare zone](../../standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md)
