# Transfer jimhillr.com from AWS to Cloudflare Registrar

- **Kind:** one-time
- **Status:** open (issues/human/transfer-jimhillr-com-to-cloudflare-registrar.md)
- **Time:** about 20 minutes of clicking, then 5 to 7 days for the
  transfer to finish (often less if you approve it at AWS)
- **Cost:** $11.17, charged by Cloudflare at the start of the transfer
  (the at-cost `.com` price on 2026-12-07). It adds one year to the
  registration, so it replaces the next AWS renewal ($16). AWS charges
  nothing for a transfer out.

## What it's for

Takes `jimhillr.com` off AWS, a vendor we never use, and registers it
where its DNS already lives, at Cloudflare's at-cost price
([infra decision 0001](../../../infra/docs/decisions/0001-domain-registrar.md)).

## Why a person

A transfer needs the auth code from Jim's AWS account, a payment method
on the Cloudflare account, and Jim's approval at both ends. Agents never
hold a credential that can move or pay for a domain. The Registrar API
can start a transfer, but its token could then buy domains, so it stays
a person's step.

## Before you start

- Infra decision 0001 is accepted.
- **The `jimhillr.com` zone is Active on Cloudflare**, on the Free plan,
  in the account that holds the `jimhillr-*` Pages projects
  ([move jimhillr.com's DNS to Cloudflare](move-jimhillr-com-dns-to-cloudflare.md),
  its AWS steps). Cloudflare only accepts a transfer for a domain whose
  zone is active in the same account.
- The four names (apex, `www`, `me`, `app`) have loaded fine for a few
  days on Cloudflare's nameservers, so the DNS move is settled before the
  registration moves.
- The domain was registered, or last transferred, more than 60 days ago,
  and its registrant contact hasn't changed in the last 60 days (an ICANN
  rule; Route 53 > Registered domains > jimhillr.com shows the dates).
  Don't edit the contact before the transfer.
- Signed in to the AWS console (the account with the Route 53 registration)
  and to the Cloudflare dashboard as a Super Administrator.
- You can read the email at the domain's registrant address: AWS and
  Cloudflare both send messages there.

## Steps

1. **Cloudflare: add a payment method.** Manage Account > Billing >
   Payment info. Add a card (or PayPal). Don't subscribe to anything and
   don't change any plan: the zone, Pages and Workers stay on Free.
2. **AWS: turn off DNSSEC** if it's on. Route 53 > Registered domains >
   jimhillr.com > DNSSEC keys: delete the key. You turn DNSSEC on again
   from Cloudflare in step 10. Skip if there are no keys.
3. **AWS: unlock the domain.** Route 53 > Registered domains > jimhillr.com
   > Actions > **Turn off transfer lock**. Wait for the status to show it
   off.
4. **AWS: get the auth code.** Same page > Actions > **Transfer out** >
   Transfer the domain to another registrar > **Get authorization code**.
   Copy it. Treat it like a password: paste it only into Cloudflare, never
   into a chat or a file.
5. **Cloudflare: start the transfer.** Domain Registration > Transfer
   Domains. Select `jimhillr.com` (it's listed because its zone is
   active), enter the auth code, confirm the registrant contact (keep it
   the same as at AWS) and pay $11.17.
6. **Approve the emails.** Cloudflare may ask you to confirm the transfer
   by email. If AWS emails the registrant address about the transfer out
   with an approve link, approve it to finish sooner. If you do nothing at
   AWS, the transfer completes on its own in about 5 days.
7. **Cloudflare: wait for it.** Domain Registration > Manage Domains shows
   the transfer as pending, then active. Cloudflare emails when it's done.
8. **Cloudflare: check the settings.** Manage Domains > jimhillr.com >
   Configuration: **Auto renew** on, **Registrar lock** (transfer lock) on,
   WHOIS redaction on. These match the `cloudflare-registrar-jimhillr-com`
   entry in `standards/settings.toml`.
9. **AWS: clean up**, a week after the transfer, once the sites still
   work. If Route 53 > Hosted zones lists jimhillr.com (DNS was on Netlify,
   so it may not), delete its records, then the zone ($0.50 a month). Check Registered domains no longer lists jimhillr.com
   and that nothing else in the AWS account bills (Billing > Bills).
10. **Cloudflare: DNSSEC**, only if it was on in step 2: jimhillr.com > DNS
    > Settings > **Enable DNSSEC**. Cloudflare Registrar adds the DS record
    for you.

## Where secrets go

None is stored. The AWS auth code is single-use: paste it into Cloudflare
only. The card stays in the Cloudflare billing page.

## Verify

- Cloudflare Domain Registration lists `jimhillr.com` as active, with
  auto-renew and the lock on, and the expiry a year later than at AWS.
- `https://rdap.verisign.com/com/v1/domain/jimhillr.com` names Cloudflare
  as the registrar (or the weekly domain check does, once it exists).
- Cloudflare Billing shows the $11.17 charge and no subscriptions.
- Tell the project "jimhillr.com is at Cloudflare Registrar" with the
  amount paid, so an agent deletes the issue file, records the cost, and
  starts [the registrar check](../../../infra/issues/registrar-check.md).

## Undo or rotate

Before Cloudflare charges (step 5), stop and turn the AWS transfer lock
back on. While pending, reject the transfer from AWS's email in step 6,
then turn the lock back on. After it completes, a name can't move again
for 60 days; after that, unlock it in Cloudflare, get its auth code
(Configuration > Transfer out) and transfer it to the next registrar
(Porkbun is the named fallback in the
[vendor register](../../../reliability/docs/vendors.md)). Never let it
expire while switching.
