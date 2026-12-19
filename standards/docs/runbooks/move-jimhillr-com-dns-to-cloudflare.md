# Move jimhillr.com's DNS from Netlify to a free Cloudflare zone

- **Kind:** one-time
- **Status:** done 2026-12-09 (zone active 03:41 UTC on the Free plan. The four `CNAME` records were created **proxied** (orange cloud), not DNS only as step 2 says; they work, with SSL mode Full, and phase 3 decides which way the code keeps them)
- **Time:** about 20 minutes, plus up to a day for the nameservers to take
- **Cost:** $0. One zone on Cloudflare's Free plan. The registration stays
  at AWS for now; moving it is the next runbook
  ([transfer to Porkbun](transfer-jimhillr-com-to-porkbun.md)).

## What it's for

Every site moves to `<name>.jimhillr.com`
([decision 0031](../decisions/0031-jimhillr-com.md),
[plan](../plans/2026-11-jimhillr-com.md)). Pages custom domains, Worker
custom domains and DNS as code in `infra` all need the domain's zone on
Cloudflare. The registrar moves separately, to Porkbun
([infra decision 0001](../../../infra/docs/decisions/0001-domain-registrar.md)). Without it, phases 3 to 5 stay
blocked.

## Where things are (Jim, 2026-12-07)

- **Registrar:** AWS (Route 53 Domains).
- **DNS:** Netlify DNS, which answers with Netlify's own record types.
  Jim's export of the zone has eight records, all for the Netlify site
  `jimhillr.netlify.app`:

  | Name | Netlify type | Points at |
  | --- | --- | --- |
  | `jimhillr.com` | `NETLIFY` and `NETLIFYv6` | `jimhillr.netlify.app` |
  | `www.jimhillr.com` | `NETLIFY` and `NETLIFYv6` | `jimhillr.netlify.app` |
  | `me.jimhillr.com` | `NETLIFY` and `NETLIFYv6` | `jimhillr.netlify.app` |
  | `app.jimhillr.com` | `NETLIFY` and `NETLIFYv6` | `jimhillr.netlify.app` |

- **No `MX` or `TXT` records**, so no email is on the domain and nothing
  else depends on it.

Those four names keep pointing at the Netlify site after this move, until
the site is rebuilt in the repo (the `jimhillr.com site` epic in
`me/issues/`). Then Netlify is retired
([retire Netlify](retire-netlify.md)).

## Why a person

Adding a zone and changing a domain's nameservers are account-level
actions on a domain Jim pays for, and agents never hold a credential that
can move a domain (AWS, Netlify or Cloudflare).

## Before you start

- Decision 0031 is accepted.
- Signed in to the Cloudflare account (the one that holds the
  `jimhillr-*` Pages projects) as a Super Administrator, to the AWS console
  (the account with the Route 53 registration) and to Netlify.

## Steps

1. In the Cloudflare dashboard, choose **Add a domain**, type
   `jimhillr.com`, keep **Quick scan for DNS records** on, and pick the
   **Free** plan. Never pick a paid plan here.
2. On the review page, delete whatever the scan imported for the four
   names (Netlify's records show up as plain `A` and `AAAA` addresses,
   which can change) and add these instead, each with the proxy status
   **DNS only** (grey cloud), so Netlify keeps serving them and renewing
   their certificates:
   - `CNAME` `jimhillr.com` → `jimhillr.netlify.app` (Cloudflare flattens a
     `CNAME` at the apex)
   - `CNAME` `www` → `jimhillr.netlify.app`
   - `CNAME` `me` → `jimhillr.netlify.app`
   - `CNAME` `app` → `jimhillr.netlify.app`
3. Continue. Cloudflare shows two nameservers, such as
   `xxx.ns.cloudflare.com`. Copy them.
4. If DNSSEC is on: in Netlify, Domains > jimhillr.com > DNSSEC, and at AWS,
   Route 53 > Registered domains > jimhillr.com > DNSSEC keys, remove it at
   AWS first (delete the key), then turn it off in Netlify. Skip if neither
   shows DNSSEC.
5. Change the nameservers at AWS: Route 53 > Registered domains >
   jimhillr.com > Actions > **Edit name servers**. Replace all of Netlify's
   (they look like `dns1.p01.nsone.net`) with the two Cloudflare
   nameservers and save.
6. Back in Cloudflare, choose **Check nameservers**. The zone turns
   **Active** within minutes to 24 hours, and Cloudflare emails when it
   does.
7. Leave Netlify's site and its custom domains (`jimhillr.com`, `www`,
   `me`, `app`) as they are: the site still serves the four names. Its
   DNS zone in Netlify stops answering once the nameservers change; it is
   deleted with the rest of Netlify later.

## Where secrets go

None. This makes no credential. The token scope for DNS edit is added
later by the Infra Mint workflow (plan phase 3).

## Verify

- Cloudflare shows the `jimhillr.com` zone as **Active** on the Free plan,
  with the four `CNAME` records and nothing else.
- `https://jimhillr.com`, `https://www.jimhillr.com`,
  `https://me.jimhillr.com` and `https://app.jimhillr.com` still load the
  Netlify site with a valid certificate.
- Tell the project "jimhillr.com is on Cloudflare" so an agent deletes the
  issue file and starts phase 3.

## Undo or rotate

No longer possible: Netlify was retired on 2026-12-19 and its zone deleted
([retire Netlify](retire-netlify.md)), so the zone stays on Cloudflare.
Before then, the undo was to put Netlify's nameservers back at AWS. Removing the zone from
Cloudflare is a deletion, so only a person does it.
