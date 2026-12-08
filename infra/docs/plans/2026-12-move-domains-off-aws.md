# Move our domains off AWS

- Status: proposed (waiting on Jim; builds on infra decision 0001, which
  still needs his sign-off)
- Date: 2026-12-08
- Asked by: Jim
- Builds on: [infra decision 0001](../decisions/0001-domain-registrar.md)
  (Porkbun registers, Cloudflare's free zone answers DNS),
  [standards 0031](../../../standards/docs/decisions/0031-jimhillr-com.md)
  (DNS on Cloudflare, records as code in `infra`)
- Domain list: [infra/docs/domains/](../domains/README.md)

## Why

Jim (2026-12-08), answering the Squarespace domain list:

> Squarespace has: passionfruit.dev renewing dec 2027 and sparkhill.xyz
> renewing sep 2027. Sparkhill.xyz is actually unrelated to this project,
> so we can ignore it. passionfruit.dev is another possibility for our
> domain instead of jimhillr.com, so I am holding it for now, but we can
> leave it on squarespace for now.
> AWS has: eel.education and jimhillr.com which both need to move since I
> don't want anything on AWS at this time

So two names leave AWS, `jimhillr.com` and `eel.education`, and the
Squarespace names stay where they are.

## Where each name goes

Infra decision 0001 already chose the homes, and they fit `eel.education`
as well as `jimhillr.com`:

- **Registrar: Porkbun.** It takes any nameservers, so a later change of
  DNS host is a free nameserver change, never another transfer. It sells
  `.education`.
- **DNS: a free Cloudflare zone per name**, records as code in the
  cloudflare stack.
- **Fallback registrar: Cloudflare Registrar**, which would lock DNS to
  Cloudflare.

Cloudflare Registrar is a little cheaper for `.education` ($27.20 at cost
against Porkbun's $28.32 renewal, about $1.12 a year), as it is for
`.com` ($0.64). That gap doesn't outweigh 0001's reasons (any
nameservers, an OpenTofu provider for the registrar, no card on the
Cloudflare account), and one registrar for both names keeps one account,
one secret and one stack. If Jim prefers Cloudflare Registrar after all,
it is a change to 0001, not to this plan: the order and the DNS steps are
the same.

**Two SaaS and one self-hosted seat** don't apply to registration: a name
lives at exactly one registrar, and running our own registrar needs ICANN
accreditation. Row 6 of the
[vendor register](../../../reliability/docs/vendors.md) records it as an
exception, with Cloudflare Registrar as the named transfer target, and now
lists both names. The seats rule applies to DNS (row 5), which this plan
doesn't change.

## What runs where today

| Name | Registrar | DNS (as far as we know) | What it serves |
| --- | --- | --- | --- |
| `jimhillr.com` | AWS Route 53 Domains | Netlify DNS (Jim's export, 2026-12-07) | Apex, `www`, `me`, `app` on the Netlify site |
| `eel.education` | AWS Route 53 Domains | Unknown; likely a Route 53 hosted zone | `blue.eel.education`, the original Blue Eel app, served by Amazon S3 behind CloudFront (response headers, 2026-12-08; the page was last changed in 2020) |

Our sandbox can't query DNS or RDAP for either name (the network policy
refuses DNS-over-HTTPS and RDAP hosts), and the Cloudflare account has no
zones yet (Cloudflare API, 2026-12-08). The runbook has Jim read the
records from Route 53 before anything changes.

## Order

One change at a time, each verified before the next. The two names can
go side by side.

1. **DNS to Cloudflare, registration still at AWS.**
   - `jimhillr.com`:
     [move its DNS from Netlify](../../../standards/docs/runbooks/move-jimhillr-com-dns-to-cloudflare.md)
     (already a human task).
   - `eel.education`:
     [move its DNS from Route 53](../../../standards/docs/runbooks/move-eel-education-dns-to-cloudflare.md)
     (new human task). `blue.eel.education` keeps pointing at the same
     CloudFront distribution, through a DNS-only `CNAME`.
2. **Wait about three days** and check that every name still loads.
3. **Transfer each registration to Porkbun**
   ([runbook](../../../standards/docs/runbooks/transfer-jimhillr-com-to-porkbun.md),
   which now covers both names), keeping Cloudflare's nameservers.
4. **Clean up AWS**: delete the Route 53 hosted zones a week later.
5. **Then the porkbun stack** in `infra`
   ([issue](../../issues/registrar-stack.md)) takes over both names'
   nameservers, auto-renew and DNSSEC as code.

### The 60-day locks

- **Before the transfer:** a name can't move if it was registered,
  transferred, or had its registrant contact changed in the last 60 days.
  Route 53 shows the dates. Don't edit the contact before transferring;
  an edit restarts the clock.
- **After the transfer:** neither name can move again for 60 days. Fine,
  since Porkbun is meant to be the last move.
- **Near expiry:** if a name expires within about 15 days, renew it at AWS
  first, or transfer at once: the transfer adds a year either way, but a
  name that expires mid-transfer is a mess to recover. Both names' expiry
  dates are on the Route 53 page.

## What could break, and the guard

| What could break | Who'd notice | Guard |
| --- | --- | --- |
| A record left behind in the move (a forgotten `TXT` or `MX`) | Learners on `blue.eel.education`, or mail if any | Jim lists every Route 53 record before switching (step 1 of the runbook) and checks Cloudflare has the same set before changing nameservers |
| `blue.eel.education` is a Route 53 alias, not a plain record | Learners | Recreated in Cloudflare as a DNS-only `CNAME` to the distribution's `dxxxx.cloudfront.net` name, which CloudFront accepts for any alternate domain it already lists |
| The CloudFront certificate (AWS Certificate Manager) can't renew | Learners, months later, when it expires | Copy ACM's validation `CNAME` (`_xxxx.blue.eel.education` or `_xxxx.eel.education`) into Cloudflare, DNS-only, so ACM keeps renewing it |
| DNSSEC left on while nameservers change | Everyone, at once: validating resolvers refuse the name | Turn DNSSEC off at Route 53 first (delete the DS record at the registrar, wait two days, then disable signing), then switch nameservers; turn it on again from Cloudflare later |
| Low TTLs not set, so a mistake lingers | Learners | Lower record TTLs to 300 seconds a day before the switch; the switch itself is undone by putting the AWS nameservers back |
| A transfer fails part-way | Nobody, the name keeps resolving | Transfers keep the nameservers; a refused transfer leaves the name at AWS, relock it |

Nothing in the transfer itself (step 3) changes what answers DNS, so it
carries no outage risk once step 1 is done.

## What still runs on AWS after this

Moving the names takes AWS out of DNS and registration only. The original
Blue Eel app at `blue.eel.education` is served from S3 and CloudFront,
and loads its letter shapes from the public `eel3-data` S3 bucket, whose
`practice/` folder holds real learners' tracings
([sparkhill issues README](../../../sparkhill/issues/README.md#blue-eel-parity)).
Jim chose on 2026-12-08 to **retire the original app** and send its
learners to our Blue Eel. It retires the way the
[`retired` gate](../../../standards/docs/product-lifecycle.md#into-retired)
asks, because the bucket holds learners' data:

1. **Notice, day 0.** Jim puts a banner on the old app with a retirement
   date at least 30 days away and a contact for anyone who wants their
   uploaded tracings, or wants them deleted sooner.
2. **Requests, days 1 to 30.** Jim sends each person who asks only their
   own files, and keeps no copy. Agents never read the `practice/` files.
3. **On the date.** An agent turns on a Cloudflare redirect from every
   path on `blue.eel.education` to our Blue Eel
   ([issue](../../../sparkhill/issues/redirect-blue-eel-education.md)),
   then Jim deletes the CloudFront distribution, its certificate and both
   buckets, `practice/` included, and closes the AWS account once the
   transfers are done
   ([human task](../../../issues/human/shut-down-original-blue-eel-on-aws.md),
   [runbook](../../../standards/docs/runbooks/shut-down-original-blue-eel-on-aws.md)).

Learners' progress lived in the old app's browser storage, so it doesn't
carry over; our app says so for a while. The redirect stays at least
until `eel.education`'s next renewal, so no link breaks.

## Downsides

- **Two transfers cost money up front**, $39.13 in all, though each adds a
  year, so it replaces the next AWS renewals rather than adding to them.
- **A hosted zone on Route 53 is guesswork from here.** If `eel.education`
  has records nobody remembers (old mail, a verification `TXT`), the scan
  and Jim's list are the only check.
- **`blue.eel.education` still depends on AWS** until the old app is
  shut down, at least 30 days after its notice.

## Cost at scale

Projects now: about 30 (2026-12-08). Every project is a subdomain of
`jimhillr.com` (decision 0029), so the project count adds no names; only a
promoted product buys its own. `.education` renewal figures are from a
price tracker (October 2026) and are checked at checkout.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | ~30 | $3.34 ($11.81 + $28.32 a year at Porkbun), down from AWS's renewals plus $0.50 a month for each Route 53 hosted zone; one-time $39.13 for the two transfers | Cloudflare Free: unlimited zones for DNS; no free tier for names | This PR, then the porkbun stack PR (already an issue) and two small PRs when Jim reports each step done |
| 5x | ~150 | $3.34, plus each promoted product's own name | Same | Same; another name is a few lines in the stack |
| 100x | ~3,000 | $3.34, plus each promoted product's own name; registry increases could add about $0.15 a month by 2029 | Same | Same |

`passionfruit.dev` stays on Squarespace and is outside this plan; its
cost is recorded by the cost tracking phase 4 issue.
