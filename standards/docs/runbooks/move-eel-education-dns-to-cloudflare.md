# Move eel.education's DNS from Route 53 to a free Cloudflare zone

- **Kind:** one-time
- **Status:** open (issues/human/move-eel-education-dns-to-cloudflare.md)
- **Time:** about 30 minutes, spread over two days if DNSSEC is on, plus up
  to a day for the nameservers to take
- **Cost:** $0. One zone on Cloudflare's Free plan. It ends the Route 53
  hosted zone's $0.50 a month once the zone is deleted (step 11). The
  registration stays at AWS for now; moving it is the
  [transfer runbook](transfer-jimhillr-com-to-porkbun.md).

## What it's for

Takes `eel.education` out of AWS DNS (Jim, 2026-12-08: "I don't want
anything on AWS at this time"), and lets `infra` keep its records as code
like `jimhillr.com`'s
([plan](../../../infra/docs/plans/2026-12-move-domains-off-aws.md),
[infra decision 0001](../../../infra/docs/decisions/0001-domain-registrar.md)).
`blue.eel.education` keeps being served by the same CloudFront
distribution; only who answers DNS changes. Retiring the app itself is a
[separate issue](../../../sparkhill/issues/redirect-blue-eel-education.md).

## Why a person

Adding a zone and changing a domain's nameservers are account-level
actions on a domain Jim pays for, and agents never hold a credential for
AWS or one that can move a domain.

## Before you start

- Signed in to the AWS console (the account with the Route 53 registration
  and the CloudFront distribution) and to the Cloudflare account that
  holds the `jimhillr-*` projects, as a Super Administrator.
- Learners use `blue.eel.education`, so pick a quiet time (an evening or a
  weekend), and leave a day free to watch it afterwards.

## Steps

1. **AWS: list every record.** Route 53 > Hosted zones > `eel.education`.
   Note every record: name, type, value, and whether it's an **Alias**.
   Expect at least `blue.eel.education` as an alias to a CloudFront
   distribution (`dxxxx.cloudfront.net`), and possibly a `CNAME` starting
   with an underscore, `_xxxx.eel.education` or `_xxxx.blue.eel.education`,
   pointing at `acm-validations.aws`: that one keeps the site's certificate
   renewing. Also note any `MX` or `TXT` records (mail, site
   verifications). If Hosted zones has no `eel.education`, DNS is
   elsewhere: Registered domains > `eel.education` shows its nameservers;
   reply in the project with them and stop.
2. **AWS: check DNSSEC.** Registered domains > `eel.education` > DNSSEC
   keys. If a key is listed, delete it there, then wait two days before
   step 7 so resolvers forget it. Then, under Hosted zones >
   `eel.education` > DNSSEC signing, **Disable DNSSEC signing**. Skip both
   if no key is listed.
3. **AWS: lower the TTLs** of records that aren't aliases (aliases have no
   TTL of their own) to 300 seconds, a day before step 7, so a mistake
   clears quickly. Skip if all records are aliases or the NS records.
4. **Cloudflare: add the zone.** Add a domain > `eel.education`, keep
   **Quick scan for DNS records** on, pick the **Free** plan. Never a paid
   plan.
5. **Cloudflare: make the records match step 1.** On the review page:
   - Delete the scanned `A` and `AAAA` records for `blue.eel.education`
     (CloudFront's addresses change) and add `CNAME` `blue` →
     `dxxxx.cloudfront.net` (the alias target from step 1), **DNS only**
     (grey cloud).
   - Add the ACM validation `CNAME` exactly as in step 1, **DNS only**.
   - Add every other record from step 1 (`MX`, `TXT`, other names), and
     any other alias the same way as `blue`. Proxy status **DNS only** for
     all of them, so nothing Cloudflare does changes how the site is
     served.
   - Delete anything the scan imported that wasn't in step 1.
6. **Cloudflare: copy the two nameservers** it shows
   (`xxx.ns.cloudflare.com`).
7. **AWS: switch the nameservers.** Registered domains > `eel.education`
   > Actions > **Edit name servers**. Replace the four AWS ones
   (`ns-xxx.awsdns-xx.org` and the like) with Cloudflare's two and save.
8. **Cloudflare: Check nameservers.** The zone turns **Active** within
   minutes to a day, and Cloudflare emails when it does.
9. **Check the site** in a private window, from a phone too:
   `https://blue.eel.education` loads with a valid certificate, and a
   letter page draws.
10. **Leave CloudFront and its certificate as they are.** The distribution
    still lists `blue.eel.education` as an alternate domain name, so it
    keeps serving it.
11. **A week later, AWS: delete the hosted zone**, once the site still
    works. Hosted zones > `eel.education`: delete every record except the
    `NS` and `SOA`, then the zone. Billing shows its $0.50 a month gone the
    next month.

## Where secrets go

None. This makes no credential. The Cloudflare token scope for editing
this zone's records is added later by the Infra Mint workflow, as for
`jimhillr.com`.

## Verify

- Cloudflare shows the `eel.education` zone **Active** on the Free plan,
  with the same records as Route 53 had.
- `https://blue.eel.education` loads with a valid certificate.
- AWS Certificate Manager (region `us-east-1`) still shows the
  certificate for `blue.eel.education` as **Issued**, with renewal
  **Eligible**.
- Tell the project "eel.education is on Cloudflare", with the list of
  records from step 1 (names and types, no values needed), so an agent
  deletes the issue file and adds the zone to the cloudflare stack.

## Undo or rotate

Until step 11, put the four AWS nameservers back at Registered domains >
`eel.education` > Edit name servers (Hosted zones > `eel.education` lists
them in its `NS` record): Route 53 still has every record, so the switch
back is clean. After step 11 the hosted zone is gone, so fix the record
in Cloudflare instead. Removing the zone from Cloudflare is a deletion, so
only a person does it.
