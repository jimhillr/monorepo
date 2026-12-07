# infra 0001. Register jimhillr.com at Cloudflare Registrar

- Status: Proposed (waiting on Jim)
- Date: 2026-12-07
- Asked by: Jim
- Builds on: [standards 0031](../../../standards/docs/decisions/0031-jimhillr-com.md)
  (DNS on a free Cloudflare zone, records as code in `infra`),
  [standards 0007](../../../standards/docs/decisions/0007-infrastructure-as-code.md)
  (Rust synth to Terraform JSON, applied by OpenTofu)
- Runbook: [Transfer jimhillr.com to Cloudflare Registrar](../../../standards/docs/runbooks/transfer-jimhillr-com-to-cloudflare-registrar.md)

## Context

Jim (2026-12-07): "The domain is currently on AWS, but I don't really
want to deal with it there. I think I want my domain vendor to be
squarespace, but at the same time I want one in which IaC is possible.
Can you do a tech selection to find the least expensive domain host that
allows for easy IaC?"

`jimhillr.com` is registered at AWS (Route 53 Domains), and its DNS is on
Netlify DNS: four names (the apex, `www`, `me` and `app`) all point at the
Netlify site `jimhillr.netlify.app`, with no `MX` or `TXT` records, so no
email (Jim's export, 2026-12-07). Neither AWS nor Netlify is a vendor we
use, so both have to go. Standards 0031 moves the DNS to a free Cloudflare
zone but leaves the registration where it is.
The Cloudflare account has no `jimhillr.com` zone yet (checked through the
Cloudflare API on 2026-12-07).

A domain involves two separate jobs, often sold together:

- **The registrar** holds the name: who owns it, when it renews, whether
  it is locked against transfer, and which nameservers it points at. You
  touch it about once a year.
- **DNS hosting** answers queries for the name: every `A`, `CNAME`, `MX`
  and `TXT` record. That's where `<name>.jimhillr.com` for each site lives,
  and where the IaC work really is.

So "easy IaC" mostly means DNS hosting, and 0031 already puts that on
Cloudflare, in `infra`'s cloudflare stack. What a registrar adds to IaC is
small: nameservers, auto-renew, the transfer lock and DNSSEC.

## Decision (proposed)

1. **Transfer the registration from AWS to Cloudflare Registrar**, in the
   same Cloudflare account that holds the `jimhillr-*` Pages projects and
   Workers, after the zone from 0031 is active. Jim does the transfer
   ([runbook](../../../standards/docs/runbooks/transfer-jimhillr-com-to-cloudflare-registrar.md)).
2. **Auto-renew and the transfer lock stay on**, and WHOIS redaction stays
   on (Cloudflare's default).
3. **DNS records are code** in `infra`, as 0031 decides. Nameservers need
   no code: a domain registered at Cloudflare always uses Cloudflare's.
4. **Registrar settings are checked, not applied, by code.** The Cloudflare
   OpenTofu provider dropped `cloudflare_registrar_domain` in 5.28 (we pin
   5.29.0), and its replacement Registrar API (beta) only changes
   `auto_renew`. So the setting goes in `standards/settings.toml`
   (decision 0007: "only what no provider can express stays by hand"),
   and a read-only check of the Registrar API in the weekly domain check
   fails when auto-renew is off or the name expires within 60 days
   ([issue](../../issues/registrar-check.md)).
5. **Porkbun is the named fallback registrar** (row 6 of the
   [vendor register](../../../reliability/docs/vendors.md)), not approved:
   the place to transfer to if Cloudflare Registrar stops fitting.

## Options

Prices for a `.com`, a year, in US dollars, checked 2026-12-07. Each is
the whole yearly price of keeping the name: there is no separate domain
fee. A registrar charges the registry's wholesale price, the $0.20 ICANN
fee and its own markup; Cloudflare adds no markup. WHOIS privacy is free
at all five except as noted. DNS hosting is separate and costs $0 on
Cloudflare's free zone whichever registrar holds the name. Sources are
under the table.

| Registrar | Renewal | API for the registrar | OpenTofu provider | Fits our rules | Money a year | Claude Code effort |
| --- | --- | --- | --- | --- | --- | --- |
| **A. Cloudflare Registrar (recommended)** | $11.17, at cost, no markup, same at renewal | Yes, beta: register, transfer in, read status, set `auto_renew` | Official provider dropped its registrar resource in 5.28; DNS is fully covered | Approved vendor; same account as the zone | $11.17 (saves $4.83 on AWS) | This PR, then about 2 small PRs (the check, the cost entry) |
| B. Porkbun | About $11.08 flat (third-party trackers; porkbun.com not reachable from our sandbox) | Yes, public REST: register, transfer, nameservers, DNS, DNSSEC | Two community providers on the OpenTofu registry; `jianyuan/porkbun` covers nameservers, auto-renew, DNSSEC and registration | New vendor, needs Jim's sign-off; an API secret per domain | About $11.08 | This PR, then about 4 PRs (terrars bindings, a registrar stack, a secret, the check) |
| C. Squarespace Domains | About $20 (third-party; Squarespace shows no public price) | Reseller API only (nameservers, DNS, contacts); none for a domain owner | None | Approved vendor | About $20 | This PR, then 1 settings check; no registrar code possible |
| D. Namecheap | $19.98 plus the $0.20 ICANN fee since 2026-11-01 | Yes, but only with 20 domains, a $50 balance or $50 spent, and a fixed IPv4 allowlist (CI runners have none) | `namecheap/namecheap` (official) | New vendor | About $20.18 | About 4 PRs, plus a fixed-IP runner we don't have |
| E. Stay at AWS (Route 53) | $16 since 2026-07-01, plus $0.50 a month if DNS were a Route 53 zone (ours is on Netlify) | Yes, full | Official AWS provider | **No**: AWS is never used | $16 | None now, but breaks the vendor rule |

Sources: Cloudflare's own Registrar API (`domain-check`, run 2026-12-07,
answered $11.17 registration and renewal for a standard `.com`);
[Cloudflare changelog, transfers in the Registrar API beta, 2026-09-30](https://developers.cloudflare.com/changelog/post/2026-09-30-registrar-transfer-api-beta/);
[terraform-provider-cloudflare #7360](https://github.com/cloudflare/terraform-provider-cloudflare/issues/7360)
(resource removed in 5.28, closed 2026-11-07);
[Porkbun's Terraform page](https://porkbun.com/terraform) and
[Porkbun pricing tracker](https://frontdeskreview.com/software/domain-registrars/porkbun/);
[Squarespace reseller domains API](https://developers.squarespace.com/reseller/domains-overview)
and [Squarespace Domains pricing tracker](https://frontdeskreview.com/software/domain-registrars/squarespace-domains/);
[Namecheap .com price change, 2026-11-01](https://www.namecheap.com/support/knowledgebase/article.aspx/10840/2201/com-price-change-november-1-2026/)
and [Namecheap API docs](https://www.namecheap.com/support/api/intro/);
[Route 53 TLD price change, July 2026](https://dev.classmethod.jp/en/articles/route53-tld-pricing-change-2026/).

Why A over the others:

- **Cheapest approved vendor.** Porkbun is $0.09 a year cheaper, which
  isn't "clearly cheaper" under the vendor rule (cost/AGENTS.md), so it
  doesn't earn a new vendor, a new account and a new secret.
- **Easy IaC where it counts.** DNS records are code in the cloudflare
  stack we already run, with no nameserver step to keep in sync. The
  registrar part is one setting, checked weekly.
- **One fewer hand-off.** Registration, zone and certificates sit in one
  account, so 0031's custom domains need nothing at the registrar.
- **Squarespace** costs about $9 more a year and gives us no registrar
  API at all. It would still work (DNS is on Cloudflare either way), so
  it's the choice if Jim prefers it over a card on Cloudflare (Downsides).

## Downsides

- **A payment method on the Cloudflare account.** Cloudflare Registrar
  bills the account's card. Today every vendor runs with no card on file,
  so nothing can bill us ([payment-method-check](../../../standards/docs/runbooks/payment-method-check.md)).
  Cloudflare has no hard spending cap, so with a card, a pay-as-you-go
  product (R2, Workers Paid) turned on by mistake could bill until
  someone notices. Mitigation: the weekly billing check already reads
  Cloudflare's subscriptions; it changes from "no payment method" to "one
  payment method and no subscriptions", and fails on any subscription
  ([issue](../../issues/registrar-check.md)). If Jim doesn't accept
  this, option C (Squarespace) keeps Cloudflare card-free.
- **Nameservers are locked to Cloudflare.** A domain registered at
  Cloudflare can't point at another DNS host. The DNS second seat (row 5
  of the vendor register) then can't fail over by a nameserver change; it
  would need a transfer out (about 5 to 7 days), and a name can't move
  again for 60 days after a transfer. That's acceptable while DNS has one
  seat; if a second DNS host is ever turned on, this decision is revisited
  and Porkbun is the transfer target.
- **One account holds it all.** Losing the Cloudflare account loses the
  name, the DNS and the sites together. The account recovery codes
  ([runbook](../../../standards/docs/runbooks/account-recovery-codes.md))
  and the transfer lock are the guard.
- **The Registrar API is beta** and can't yet renew or change contacts.
  Renewal runs on auto-renew, which needs no API.

## Consequences

- Jim moves DNS from Netlify to Cloudflare first
  ([runbook](../../../standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md)),
  keeping the four names pointed at the Netlify site, then transfers the
  name
  ([human task](../../../issues/human/transfer-jimhillr-com-to-cloudflare-registrar.md)).
  The transfer costs $11.17 and adds a year to the registration, so
  nothing is lost.
- After the transfer nothing is left at AWS for this domain.
- The Netlify site is rebuilt in the repo as a Dioxus app in
  `profiles/jimhillr`, served from Cloudflare Pages (the `jimhillr.com
  site` epic in `profiles/issues/`; profiles is on hold, so it waits
  for Jim). Then Jim retires Netlify
  ([human task](../../../issues/human/retire-netlify.md)).
- `standards/settings.toml` gains `cloudflare-registrar-jimhillr-com`.
- An agent records the domain as a yearly cost in `infra/docs/cost.toml`
  once Jim says the transfer is done, and the financial ledger records
  what he actually paid.

## Cost at scale

Projects now: about 30 (2026-12-07). Every project is a subdomain of the
one name (decision 0029), so project count doesn't add domains. Only a
promoted product buys its own, at the same at-cost price, paid by that
product.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | ~30 | $0.93 ($11.17 a year), down from $1.33 at AWS | No free tier for names; DNS limits as in 0031 | This PR and about 2 small PRs once, then nothing |
| 5x | ~150 | $0.93 for jimhillr.com, plus $0.93 per promoted product's own name | Same | Same |
| 100x | ~3,000 | $0.93, plus $0.93 per promoted product's own name | Same | Same; registrations through the API, one check per name |
