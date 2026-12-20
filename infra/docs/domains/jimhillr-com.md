# jimhillr.com

- **Registrar:** AWS Route 53 Domains, moving to Porkbun
  ([human task](../../../issues/human/transfer-jimhillr-com-to-porkbun.md)).
- **DNS:** a free Cloudflare zone since 2026-12-09 (from Netlify DNS)
  ([runbook](../../../standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md)), with every record in
  infra's cloudflare stack ([zones.rs](../../src/stacks/zones.rs)) since
  2026-12-12.
- **Serves:** `www` (the public jimhillr site; the apex answers a 301 to
  it), `me` (Jim's site; `app` answers a 301 to it) and every project's
  `<name>.jimhillr.com`
  ([standards 0031](../../../standards/docs/decisions/0031-jimhillr-com.md)).
  The old Netlify site that served the four names was retired on
  2026-12-19 ([runbook](../../../standards/docs/runbooks/retire-netlify.md)).
- **Why it moves:** Jim, 2026-12-08: "I don't want anything on AWS at this
  time." Plan: [move our domains off AWS](../plans/2026-12-move-domains-off-aws.md).
