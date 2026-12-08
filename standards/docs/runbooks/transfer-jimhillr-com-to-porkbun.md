# Transfer jimhillr.com from AWS to Porkbun

- **Kind:** one-time (repeat the transfer steps for any other domain;
  `eel.education` follows it too, see "Other names" at the end)
- **Status:** open (issues/human/transfer-jimhillr-com-to-porkbun.md)
- **Time:** about 25 minutes of clicking, then up to 5 to 7 days for the
  transfer to finish (often less if you approve it at AWS)
- **Cost:** $11.81, charged by Porkbun at the start of the transfer (its
  `.com` price since 2026-11-01). It adds one year to the registration, so
  it replaces the next AWS renewal ($16). AWS charges nothing for a
  transfer out.

## What it's for

Moves `jimhillr.com` off AWS, a vendor we never use, to a registrar that
lets us point the name at any DNS host, so every later DNS change is a
free nameserver change instead of another transfer
([infra decision 0001](../../../infra/docs/decisions/0001-domain-registrar.md)).

## Why a person

Opening an account, paying, the AWS auth code and the first API key all
happen in Jim's own accounts. Agents never hold a credential that can move
or pay for a domain.

## Before you start

- Infra decision 0001 is accepted.
- Preferably, the DNS move from Netlify to Cloudflare is done and the four
  names (apex, `www`, `me`, `app`) have loaded fine for a few days
  ([runbook](move-jimhillr-com-dns-to-cloudflare.md)), so only one thing
  changes at a time. The transfer keeps whatever nameservers the name has.
- The domain was registered, or last transferred, more than 60 days ago,
  and its registrant contact hasn't changed in the last 60 days (an ICANN
  rule; Route 53 > Registered domains > jimhillr.com shows the dates).
  Don't edit the contact before the transfer.
- Signed in to the AWS console (the account with the Route 53
  registration). A hardware security key (or passkey) for the new Porkbun
  account. Access to the email at the domain's registrant address.

## Steps

1. **Porkbun: open the account** at porkbun.com > Sign Up. Then Account >
   Account Settings: add the security key under **WebAuthn**, and app 2FA
   as a backup. Save the recovery codes with the others
   ([account recovery codes](account-recovery-codes.md)).
2. **Porkbun: add a payment method** (Account > Billing). It's only used
   for domains; Cloudflare stays card-free.
3. **AWS: turn off DNSSEC** if it's on: Route 53 > Registered domains >
   jimhillr.com > DNSSEC keys, delete the key. (Skip if there are none; it
   comes back from Cloudflare later.)
4. **AWS: unlock the domain.** Same page > Actions > **Turn off transfer
   lock**. Wait for the status to show it off.
5. **AWS: get the auth code.** Actions > **Transfer out** > Transfer the
   domain to another registrar > **Get authorization code**. Paste it only
   into Porkbun, never into a chat or a file.
6. **Porkbun: start the transfer.** Porkbun home page > **Transfer** tab,
   enter `jimhillr.com` and the auth code, add it to the cart and check
   out ($11.81). Keep WHOIS privacy on (free).
7. **Approve the emails.** Porkbun may ask you to confirm by email. If AWS
   emails the registrant address about the transfer out with an approve
   link, approve it to finish sooner; otherwise it completes on its own in
   about 5 days.
8. **Porkbun: check the domain** once Domain Management lists it as
   active: **Auto Renew** on, **Transfer lock** on, WHOIS privacy on, and
   **Authoritative nameservers** unchanged (Cloudflare's, if the DNS move
   is done). Don't switch to Porkbun's nameservers.
9. **Porkbun: API access for IaC.** In Domain Management, open
   jimhillr.com's Details and turn on **API Access**. Then Account > **API
   Access** > create a key named `jimhillr-infra`. Store both values as
   below and close the page.
10. **Cloudflare: DNSSEC**, only if it was on in step 3: jimhillr.com > DNS
    > Settings > **Enable DNSSEC**, copy the `DS` record and add it in
    Porkbun (Details > DNSSEC). Once the porkbun stack exists, this record
    is code.
11. **AWS: clean up**, a week later, once the sites still work. If Route 53
    > Hosted zones lists jimhillr.com, delete its records, then the zone
    ($0.50 a month). Check Registered domains no longer lists jimhillr.com
    and Billing > Bills shows nothing else for it.

## Where secrets go

`PORKBUN_API_KEY` and `PORKBUN_SECRET_KEY` go only in the
`infra-credentials` environment of jimhillr/monorepo (Settings >
Environments > infra-credentials > Add secret), whose runs Jim approves
(standards decision 0010). Never in git, OpenTofu state, a chat or a note.
The key can register domains, so it lives nowhere else. The AWS auth code
is single-use and isn't stored.

## Verify

- Porkbun Domain Management lists `jimhillr.com` as active with auto
  renew and the lock on, and the expiry a year later than at AWS.
- `https://rdap.verisign.com/com/v1/domain/jimhillr.com` names Porkbun as
  the registrar and the same nameservers as before.
- The four names still load.
- Tell the project "jimhillr.com is at Porkbun" with the amount paid, so
  an agent deletes the issue file, records the cost and starts
  [the porkbun stack](../../../infra/issues/registrar-stack.md).

## Undo or rotate

Before checkout (step 6), stop and turn the AWS transfer lock back on.
While pending, reject the transfer from AWS's email, then relock. After
it completes, a name can't move again for 60 days; after that, unlock it
at Porkbun, get its auth code from the domain's Details, and transfer it
to the next registrar (Cloudflare Registrar is the named fallback). To
rotate the API key, make a new one at Porkbun, replace both secrets,
then delete the old key.

## Other names

The same steps move any other name off AWS. Differences per name:

- **`eel.education`** ([human task](../../../issues/human/transfer-eel-education-to-porkbun.md),
  [plan](../../../infra/docs/plans/2026-12-move-domains-off-aws.md)).
  Do it after its DNS move
  ([runbook](move-eel-education-dns-to-cloudflare.md)) has settled, so
  `blue.eel.education` keeps answering through the transfer. The
  transfer costs about $27.32 and renews at about $28.32 a year (price
  tracker, October 2026; check at checkout). Skip step 1 if the Porkbun
  account already exists. In step 9, turn on API Access for this domain
  too; the same `jimhillr-infra` key covers both names, so don't make a
  second key. Step 11's hosted zone is deleted by the DNS runbook
  instead.
