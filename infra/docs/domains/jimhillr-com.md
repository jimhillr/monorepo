# jimhillr.com

- **Registrar:** AWS Route 53 Domains, moving to Porkbun
  ([human task](../../../issues/human/transfer-jimhillr-com-to-porkbun.md)).
- **DNS:** a free Cloudflare zone since 2026-12-09 (from Netlify DNS)
  ([runbook](../../../standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md)); the four records still point at the Netlify site.
- **Serves:** the apex, `www`, `me` and `app` on the Netlify site; every
  project's `<name>.jimhillr.com` once the zone is on Cloudflare
  ([standards 0031](../../../standards/docs/decisions/0031-jimhillr-com.md)).
- **Why it moves:** Jim, 2026-12-08: "I don't want anything on AWS at this
  time." Plan: [move our domains off AWS](../plans/2026-12-move-domains-off-aws.md).
