---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "jimhillr.com / Phase 3: DNS as code"
order: 30
added: 2026-11-28
---

The jimhillr.com zone is active on Cloudflare (2026-12-09, Free plan, zone id `45326438cef725f2b5eb0e816b5504a8`; Jim created the four `CNAME` records to `jimhillr.netlify.app` proxied, not DNS only as the runbook said, so decide in code which they should be, keeping in mind Netlify renews its own certificates). Now have infra's cloudflare stack read the zone and own its records (no change on first apply), adding CAA records for only the authorities we use (infra decision 0001, "Free SSL certificates"); add DNS edit on this zone to the deploy token through Infra Mint (credential change, settings.toml and secret-rotation.md); add cloudflare_zones, DNS records per free zone (200) and Pages custom domain limits to standards/radar/limits.toml; register the zone in standards/resources.toml and the isolation standard's shared resource table (owner infra); point the dangling DNS check at it. Plan: [2026-11-jimhillr-com.md](../standards/docs/plans/2026-11-jimhillr-com.md), decision [0031](../standards/docs/decisions/0031-jimhillr-com.md).

Findings when this was started (2026-12-09, paused for credits):

- **Zone state.** `jimhillr.com` is active on the Free plan (zone ID
  `45326438cef725f2b5eb0e816b5504a8`). It holds four `CNAME` records
  (`jimhillr.com`, `www`, `me`, `app`, all to `jimhillr.netlify.app`, TTL
  auto), all **proxied**, unlike the runbook's DNS only. Settings today:
  SSL `full`, minimum TLS `1.0`, TLS 1.3 on, Always Use HTTPS off,
  Automatic HTTPS Rewrites on, HSTS off.
- **Open question for Jim: proxied or DNS only.** Recommended DNS only:
  it matches the runbook, and Netlify's staff say a proxied site can't
  get its certificate renewed and isn't supported. With DNS only the zone
  TLS settings apply only to future proxied hosts; Netlify serves TLS for
  these four.
- **Prerequisite: token zone access, in its own PR first** (opened
  2026-12-12; the read and apply tokens and the credentials-tier ephemeral
  token get zone groups on every zone in the account, plus Pages Read or
  Write for the `www` custom domain). The infra read
  and apply tokens in `infra/scripts/mint.sh` are account-scoped only, so
  importing records or zone settings 403s in the PR plan. Add a second
  policy, resources
  `{"com.cloudflare.api.account.<acct>": {"com.cloudflare.api.account.zone.*": "*"}}`,
  with zone-scoped groups: read token "Zone Read", "DNS Read", "Zone
  Settings Read"; apply token "DNS Write", "Zone Settings Write". It is a
  credential change; after it lands Jim runs Infra Mint (cloudflare, remake
  both tokens). Infra Mint runs only from `main`.
- **Then this PR:** add `dns_record` and `zone_setting` to
  `infra/terrars_cloudflare.json` and regenerate the bindings (in a cloud
  sandbox the OpenTofu registry is blocked: put the provider zip from
  GitHub releases in a filesystem mirror and set `TF_CLI_CONFIG_FILE`),
  allowlist both in `guard.rs`, import each record
  (`<zone_id>/<record_id>`) and setting (`<zone_id>/<setting_id>`) rather
  than recreate, and set the settings from
  [zone TLS settings](../infra/issues/zone-tls-settings-in-iac.md). Add the
  four hosts to the threat public surfaces inventory. Leave CAA records for
  later: Netlify's Let's Encrypt renewals must stay allowed.
- **Jim, 2026-12-09: point the domain at the new site and retire Netlify.**
  "It's okay if it goes down. We should have this done next week.
  Honestly, the new site is so much better we can just point to it now."
  Then (03:58 UTC): "jimhillr.com should permanently redirect to
  www.jimhillr.com". So rather than import the four Netlify records, the
  stack makes `www` a custom domain of the `jimhillr-www` Pages project
  and the apex a proxied record with a 301 Single Redirect rule to
  `https://www.jimhillr.com` (path and query kept; the root-to-www
  template; see [serve www.jimhillr.com](../jimhillr/issues/www-serve-www-jimhillr-com.md))
  and retires Netlify ([runbook](../standards/docs/runbooks/retire-netlify.md)).
  A Netlify outage on the way is acceptable, which also settles the
  proxied-or-DNS-only question. `me` and `app` still need a home or a
  redirect. Target: the week of 2026-12-14.
- **Jim, 2026-12-09 03:59 UTC: all of it as IaC.** "We should do this all
  as IaC. I don't want to do manual steps." No dashboard steps: first the
  token-scope PR above (the apply token also needs "Single Redirect Write"
  or the zone rulesets group, and the Pages custom domain needs "Pages
  Write"), then the `cloudflare` stack owns the records, the apex 301
  rule (`cloudflare_ruleset`, phase `http_request_dynamic_redirect`), the
  `www` custom domain (`cloudflare_pages_domain`) and the zone TLS settings.
