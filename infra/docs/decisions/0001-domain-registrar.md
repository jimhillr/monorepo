# infra 0001. Register our domains at Porkbun, and keep DNS hosting separate

- Status: Proposed (waiting on Jim; adds Porkbun as a vendor, so it needs his sign-off)
- Date: 2026-12-07
- Asked by: Jim
- Builds on: [standards 0031](../../../standards/docs/decisions/0031-jimhillr-com.md)
  (DNS on a free Cloudflare zone, records as code in `infra`),
  [standards 0007](../../../standards/docs/decisions/0007-infrastructure-as-code.md)
  (Rust synth to Terraform JSON, applied by OpenTofu)
- Runbook: [Transfer jimhillr.com from AWS to Porkbun](../../../standards/docs/runbooks/transfer-jimhillr-com-to-porkbun.md)

## Context

Jim (2026-12-07): "Can you do a tech selection to find the least
expensive domain host that allows for easy IaC?" Then, after a first
draft that picked Cloudflare Registrar: "Do a much deeper dive into the
tech selection for dns? I have moved my dns several times and it costs
every time. It's pretty annoying. I want to be sure I do the right thing
this time. I want a home for my domains that is as flexible and cost
effective as possible. Even if I were to drop cloudflare for everything
else, is it still the best choice. I don't want to overvalue 'already a
vendor' in this decision. I want to use the best vendor."

Where things are (Jim's research, 2026-12-07):

- `jimhillr.com` is **registered at AWS** (Route 53 Domains).
- Its **DNS is on Netlify DNS**: the apex, `www`, `me` and `app` all point
  at the Netlify site `jimhillr.netlify.app`. No `MX` or `TXT` records, so
  no email.
- Jim also holds several domains at Squarespace (radar, 2026-11-27).
- Jim (2026-12-08): `eel.education` is also registered at AWS and must
  move too ("I don't want anything on AWS at this time"). Squarespace
  holds `passionfruit.dev`, which stays there, and `sparkhill.xyz`, which
  is unrelated to this project ([domains](../domains/README.md)).
  The [plan](../plans/2026-12-move-domains-off-aws.md) moves both AWS
  names the same way.
- Neither AWS nor Netlify is a vendor we use, so both go.

### Two jobs, two choices

A domain needs two separate services, which are often sold together:

- **The registrar** holds the name: who owns it, when it renews, the
  transfer lock, DNSSEC keys, and which nameservers it points at. Leaving
  a registrar means a **transfer**: an auth code, a payment (which adds a
  year), up to 5 to 7 days, and then a 60-day ICANN lock before the name
  can move again.
- **The DNS host** answers queries with the records. Leaving a DNS host
  is only a **nameserver change** at the registrar: free, done in
  minutes, live within a day, and reversible.

Jim's past moves cost him because the two were tied together. The way to
make this the last move is to pick a registrar that never forces a DNS
host on us, so any later change (Cloudflare to something else, or a
second DNS host beside Cloudflare) is a nameserver change, not a
transfer.

### The price floor

Every `.com` costs every registrar the same: Verisign's wholesale fee
($10.97 a year since 2026-11-01, up from $10.26) plus ICANN's $0.20, so
**$11.17**. Verisign may raise it up to 7% a year through 2029 (about
$13.42 by then), and every registrar passes that on. A registrar can only
add a markup above the floor, or sell below it for a while to win
customers. All prices below are the **renewal** price, which is the
price that matters for a name we keep, and each is the whole yearly cost:
nothing else is charged to keep the name.

## Decision (proposed)

1. **Porkbun is the registrar** for `jimhillr.com` and `eel.education`
   (added 2026-12-08), and for Jim's other domains as they come up for
   renewal (each a later, separate transfer).
2. **Cloudflare's free zone stays the DNS host** (standards 0031),
   reached through nameservers set at Porkbun. Cloudflare is the best free
   DNS host we found, and our Workers' custom domains need their zone on
   Cloudflare. Choosing Porkbun means this stays a choice, not a lock.
3. **Both are code in `infra`.** A new `porkbun` stack (provider
   `jianyuan/porkbun` through terrars) owns the name's nameservers,
   auto-renew and DNSSEC `DS` records; the cloudflare stack owns the
   records ([issue](../../issues/registrar-stack.md)). Moving DNS later is a
   one-line change to the nameservers in the porkbun stack.
4. **Auto-renew, the transfer lock and WHOIS privacy stay on**, and the
   Porkbun account uses a hardware security key (WebAuthn).
5. **A second DNS host stays possible.** Because nameservers aren't locked,
   a second free DNS host such as deSEC or Hetzner DNS can later answer
   beside Cloudflare (row 5 of the
   [vendor register](../../../reliability/docs/vendors.md);
   [research issue](../../../reliability/docs/issues/dns-second-seat-research.md)).
6. **Cloudflare Registrar is the fallback registrar** if Porkbun stops
   fitting: same price floor, but it would lock DNS to Cloudflare.

## Registrars compared

`.com` renewal, a year, US dollars, as of 2026-12-07 (after the
2026-11-01 Verisign increase unless noted). "Locks DNS" means the
registrar refuses other nameservers.

| Registrar | `.com` renewal | Locks DNS | API and OpenTofu | Account security | Owner and track record |
| --- | --- | --- | --- | --- | --- |
| **Porkbun (recommended)** | **$11.81**, same to register, renew or transfer in | No | Full public API (register, renew, transfer, nameservers, DNS, DNSSEC); provider `jianyuan/porkbun` on the OpenTofu registry covers nameservers, auto-renew, DNSSEC and registration with a price ceiling | App 2FA and WebAuthn security keys; free WHOIS privacy | Independent, founder-led since 2015; 4 million names in 2026, grown without acquisitions |
| Cloudflare Registrar | $11.17, at cost, no markup | **Yes**: only Cloudflare nameservers | Registrar API in beta (register, transfer in, `auto_renew` only); the OpenTofu resource was removed in provider 5.28 | Cloudflare account 2FA and security keys | Public company; registrar since 2018 |
| Spaceship | $10.88 (third-party trackers), below the $11.17 floor, so it will likely rise | No | Public REST API; no OpenTofu provider found | 2FA | Namecheap's sister brand since 2023 |
| Dynadot | $11.62 | No | API; community providers only manage nameservers | 2FA | Independent, since 2002 |
| INWX | $18.50, plus $5.03 a year for WHOIS privacy | No | API and an official provider `inwx/inwx` (nameservers, DNSSEC) | 2FA | Independent, Germany |
| Namecheap | $18.48 to $19.98, plus $0.20 | No | API only with 20 names or $50 spent, from allowlisted fixed IPv4 addresses (CI runners have none); official provider | 2FA | Independent |
| NameSilo | $19.99 ($12.00 with its free discount program) | No | API; no maintained provider found | 2FA | Public company (Canada) |
| Hover | $19.99 | No | No public API | 2FA | Tucows |
| Squarespace Domains | about $20 (no public price page) | No | Reseller API only; nothing for a domain owner | 2FA | Bought Google Domains in 2023; taken private by Permira in 2024 |
| Gandi | Not found for `.com`; a tracked portfolio rose 84% from 2024 to 2026 | No | API and provider | 2FA | Sold twice since 2019 (now Your.Online) |
| AWS Route 53 | $16 | No | Full | IAM | AWS, a vendor we never use |

Sources: Cloudflare's own Registrar API (`domain-check`, 2026-12-07:
$11.17); [Verisign increase](https://domainnamewire.com/2026/04/23/breaking-verisign-raising-wholesale-com-prices/)
and [floor](https://tldes.com/pages/com-price-increase-2026);
[Porkbun on the .com increase](https://kb.porkbun.com/article/201-why-did-com-prices-go-up-and-how-high-will-they-go),
[Porkbun with Terraform](https://porkbun.com/terraform),
[Porkbun WebAuthn](https://kb.porkbun.com/article/119-how-to-secure-your-account-with-a-physical-security-key-using-webauthn),
[Porkbun growth](https://domainnamewire.com/2026/08/05/porkbun-4-million/);
[Cloudflare Registrar FAQ (Cloudflare nameservers only)](https://developers.cloudflare.com/registrar/faq/),
[transfers in the Registrar API](https://developers.cloudflare.com/changelog/post/2026-09-30-registrar-transfer-api-beta/),
[provider issue #7360](https://github.com/cloudflare/terraform-provider-cloudflare/issues/7360);
[Spaceship price](https://domainoffer.net/tld/com/spaceship);
[Dynadot price](https://costgoat.com/pricing/dynadot-domains),
[Dynadot providers](https://github.com/parklogic/terraform-provider-dynadot);
[INWX price](https://domainoffer.net/tld/com/inwx),
[INWX provider](https://search.opentofu.org/provider/inwx/inwx/v1.6.0);
[Namecheap .com price](https://www.namecheap.com/support/knowledgebase/article.aspx/10840/2201/com-price-change-november-1-2026/),
[Namecheap API](https://www.namecheap.com/support/api/intro/);
[NameSilo price](https://www.namesilo.com/blog/en/discount-program/why-com-prices-went-up-in-2026-and-how-to-pay-less);
[Hover price](https://pricingsaas.com/companies/hover);
[Squarespace reseller API](https://developers.squarespace.com/reseller/domains-overview),
[Squarespace and Permira](https://namepros.com/articles/domain-registrar-site-builder-squarespace-purchased-by-permira-for-6-9-billion.1330149);
[Gandi portfolio prices](https://jan.wildeboer.net/2026/04/Domain-Prices-2026/);
[Route 53 prices](https://dev.classmethod.jp/en/articles/route53-tld-pricing-change-2026/).
Third-party price trackers can lag; each figure is checked at checkout.

### Why Porkbun

Judged without counting who we already use, as Jim asked:

- **Flexibility, the main ask.** Porkbun takes any nameservers, so every
  later DNS change is free and reversible. Cloudflare Registrar, the only
  cheaper option that will last, refuses other nameservers: leaving
  Cloudflare, or adding a second DNS host, would mean another transfer,
  the kind of move Jim wants to stop making.
- **Best IaC for a registrar.** It's the only low-cost registrar with a
  public API that covers the whole job and an OpenTofu provider that
  manages nameservers, auto-renew and DNSSEC. Cloudflare's provider has
  none; Spaceship, Dynadot and NameSilo have no full provider; INWX does
  but costs about $12 a year more.
- **Price within $0.64 of the floor.** $11.81 against Cloudflare's $11.17.
  Spaceship's $10.88 is below what the registry charges, so it can't last;
  everyone else is $6 to $9 a year more.
- **No card on Cloudflare.** Cloudflare Registrar would need a payment
  method on the Cloudflare account, which has no hard spending cap. With
  Porkbun, the card sits where it can only buy domains, and every
  Cloudflare service stays on its free plan with no card on file.
- **Stable ownership.** Independent and founder-led since 2015, with no
  sale in its history. Gandi, Squarespace (Google Domains) and Hover have
  changed hands, and Gandi's prices rose sharply after.

### Choice of TLDs for new names

Jim (2026-12-07): "Different registrars support different domain
suffixes. I would also want the greatest selection for new domains."

No registrar sells every TLD. Approximate counts from third-party
trackers (they disagree, and counts change): Dynadot 620 to 800, Porkbun
550 to 700, Namecheap about 550, Cloudflare over 400 by its own docs
(no internationalized names, and several country codes such as `.it`,
`.au` and `.dk` still requested by users). Gandi and INWX are strongest on
European country codes, and both offer local-presence services for some.
DNSimple's count wasn't found.

What matters more than the count:

- **Country codes have their own rules.** `.us` needs a US connection and
  forbids WHOIS privacy; `.ca`, `.eu` and `.au` need local presence; some
  registrars offer a trustee to meet them, others just don't sell them.
- **Renewal price per TLD varies far more than per registrar.** `.io` and
  `.ai` renew for many times a `.com`, and premium names carry a registry
  price that renews high every year. Check the renewal price of the exact
  name before buying it.
- **The API and provider must cover the TLD**, not just the website.
  Cloudflare's Registrar API beta covers only some of its TLDs.
- **A second registrar is fine** because DNS is separate: each name's
  nameservers point at Cloudflare whichever registrar holds it. The cost
  is one more account, secret and provider per registrar, so the rule is:
  Porkbun by default, and a name it doesn't sell goes to the cheapest
  registrar that does, added as a stack only if it has a provider.

This favors Porkbun over Cloudflare Registrar further, and doesn't
change the pick.

Sources: [Cloudflare TLD support](https://developers.cloudflare.com/registrar/top-level-domains/),
[registrar TLD counts](https://instantdomainsearch.com/learn/guides/best-domain-registrars-2026),
[Porkbun count](https://stackscored.pages.dev/pricing/domain-registrars/porkbun/).

### If price mattered less

Jim (2026-12-07): "What if total price optimization wasn't the most
important. Say $30 a month might be worth it if there is better
interfaces or features. What would you pick then?"

- **DNSimple** is the premium pick: `.com` at $15.50 a year, plans from
  $19 a month (Solo Pro) or $29 (Teams), $0.50 a month per hosted zone
  ([plans](https://support.dnsimple.com/articles/dnsimple-plans/),
  [.com price](https://dnsimple.com/tlds/com-domains)). Its OpenTofu
  provider `dnsimple/dnsimple` is written by DNSimple itself, with a
  `dnsimple_registered_domain` resource for nameservers, privacy,
  auto-renew and DNSSEC
  ([provider](https://support.dnsimple.com/articles/terraform-provider/)).
  Its interface is built for managing many domains, and it accepts any
  nameservers. Its own DNS could be a paid second seat beside Cloudflare.
  About $20 a month in all.
- **What the money buys:** a provider the vendor maintains instead of a
  community one, a nicer portfolio interface and support. It doesn't buy
  better DNS (Cloudflare's free DNS is already top tier) or more
  flexibility (Porkbun accepts any nameservers too).
- **Registry lock** is the one real security upgrade money buys:
  Verisign's lock for `.com` through Namecheap's Domain Vault was $19.88
  a month in 2022
  ([report](https://domainnamewire.com/2022/07/19/namecheap-introduces-registry-lock-and-other-security-options/)).
  It's for names whose theft would be a disaster; worth revisiting once a
  product with paying users is promoted to its own domain.
- IBM NS1 Connect (paid plans from about $99 a month) is enterprise
  traffic steering we don't need.

So the recommendation stays Porkbun: the extra money buys polish, not
flexibility. DNSimple is the choice if Jim values that polish.

### DNS hosting, judged on its own

| DNS host | Price | Notes |
| --- | --- | --- |
| **Cloudflare (chosen, standards 0031)** | $0 on the Free plan | Anycast, DNSSEC, the official OpenTofu provider, and needed for Worker custom domains and proxied sites. "Multi-provider DNS" lets another host answer beside it (to confirm on Free) |
| deSEC | $0, non-profit (Berlin) | DNSSEC by default; community OpenTofu provider; a candidate second seat |
| Hetzner DNS | $0, 25 zones | API in the Hetzner Cloud API; a candidate second seat |
| Netlify DNS (today) | $0 | Not a vendor we use; leaves with Netlify |
| Route 53 | $0.50 a month a zone plus queries | AWS, never used |

### Free SSL certificates

Jim (2026-12-07): "When considering dns providers, support for free SSL
certificates and ease of SSL is an important factor. Analyze our dns
decision."

Certificates come from whoever serves the site or answers DNS, not from
the registrar, so this weighs on the DNS host and leaves the Porkbun
choice alone. It strengthens Cloudflare as the DNS host:

- **Automatic and free on Cloudflare.** Every proxied record, Pages
  custom domain and Worker custom domain gets a certificate that
  Cloudflare issues and renews itself (Universal SSL, free on every
  plan), with nothing to set up. That matters more each year: the most a
  public certificate may last drops to 200 days (March 2026), 100 days
  (March 2027) and 47 days (March 2029), so only automatic renewal is
  workable.
- **One level of subdomain.** Universal SSL covers `jimhillr.com` and
  `*.jimhillr.com`, not `a.b.jimhillr.com`. Our names are one level deep
  (`cookbook.jimhillr.com`), so keep them that way; deeper names would
  need Advanced Certificate Manager (about $10 a month).
- **Sites hosted elsewhere still work.** A DNS-only (gray cloud) record
  pointing at another host, like the four names on Netlify today, gets
  its certificate from that host, which proves control over HTTP.
- **Our own servers later** (Flux nodes, a self-hosted seat) get free
  Let's Encrypt certificates by the DNS-01 challenge: a scoped Cloudflare
  API token lets the server write the challenge `TXT` record. deSEC and
  Hetzner DNS support the same through their APIs.
- **`CAA` records become code.** The cloudflare stack publishes `CAA`
  records naming only the authorities we use (Let's Encrypt, Google Trust
  Services and SSL.com for Cloudflare; Let's Encrypt for Netlify), so no
  other authority can issue for the name. Cloudflare adds its own
  authorities automatically when `CAA` records exist.
- **A second DNS host needs care.** If one ever answers beside
  Cloudflare, Cloudflare's certificate checks and any DNS-01 challenge
  must see the same `TXT` records on both; the second-seat research
  covers it.
- **Porkbun's free certificates** only work with Porkbun's own DNS, so
  they don't apply here, and nothing is lost by not using them.

Sources: [Universal SSL](https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/),
[Universal SSL limits](https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/limitations),
[certificate lifetimes](https://kb.wisc.edu/sslservercerts/156631),
[Porkbun free SSL](https://kb.porkbun.com/article/71-how-your-free-ssl-certificates-work).

## Downsides

- **A new vendor.** Porkbun is one more account, one more bill and one
  more API secret. The secret (`PORKBUN_API_KEY`, `PORKBUN_SECRET_KEY`)
  can register domains, so it's held only by the `infra-credentials`
  environment, whose runs Jim approves (standards 0010), and the stack
  sets a price ceiling and never registers anything new without a plan
  Jim reviews.
- **$0.64 a year more than Cloudflare Registrar**, for each `.com`.
- **The community provider.** `jianyuan/porkbun` isn't Porkbun's own. If
  it stalls, the API is small enough to call from `chores`, and the
  settings check covers the registrar by hand meanwhile.
- **No registry lock.** We found no low-cost registrar that offers
  registry-level lock for `.com` to an account like ours; the transfer
  lock, a hardware key on the account and the weekly domain check are the
  guard.
- **A transfer now.** One more move, $11.81, which adds a year, so the
  money isn't lost. It's the move meant to make every later one a
  nameserver change.

## Consequences

- Jim first moves DNS from Netlify to Cloudflare
  ([runbook](../../../standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md)),
  keeping the four names on the Netlify site, then transfers the name to
  Porkbun ([human task](../../../issues/human/transfer-jimhillr-com-to-porkbun.md)).
  Either order works now that the registrar doesn't decide the DNS host;
  doing DNS first changes one thing at a time.
- The Netlify site is rebuilt in the repo as a Dioxus app in
  `me` (it replaced `profiles/jimhillr` on 2026-12-07), served from
  Cloudflare Pages (the `jimhillr.com site` epic in `me/issues/`). Then
  Jim retires Netlify
  ([runbook](../../../standards/docs/runbooks/retire-netlify.md); done 2026-12-19).
- Porkbun becomes an approved vendor (cost/AGENTS.md, the tech radar)
  when this decision is accepted.
- `standards/settings.toml` gains `porkbun-billing`.
- `eel.education` follows the same two steps, DNS first
  ([human task](../../../issues/human/move-eel-education-dns-to-cloudflare.md)),
  then the transfer
  ([human task](../../../issues/human/transfer-eel-education-to-porkbun.md)).
- Jim's Squarespace domain `passionfruit.dev` stays there for now
  ([domains](../domains/README.md)); it can follow the same way at
  its renewal if Jim ever wants it moved.

## Cost at scale

Projects now: about 30 (2026-12-07). Every project is a subdomain of the
one name (decision 0029), so project count doesn't add domains. Only a
promoted product buys its own, at the same price, paid by that product.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | ~30 | $0.98 ($11.81 a year), down from $1.33 at AWS; with `eel.education` (2026-12-08), $3.34 for both ([plan](../plans/2026-12-move-domains-off-aws.md#cost-at-scale)) | No free tier for names; DNS limits as in 0031 | This PR, then about 3 small PRs (terrars bindings, the porkbun stack, the domain check) |
| 5x | ~150 | $0.98, plus $0.98 per promoted product's own name | Same | Same; each new name is a few lines in the stack |
| 100x | ~3,000 | $0.98, plus $0.98 per promoted product's own name; Verisign's increases could take `.com` to about $1.12 a month by 2029 | Same | Same |
