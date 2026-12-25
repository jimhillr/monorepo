# Turn on R2 for backups

- **Kind:** one-time
- **Status:** done 2026-12-19 (HUM-67BQ, Jim turned on R2); kept for the record and the undo steps
- **Time:** about 5 minutes
- **Cost:** $0 a month expected: backups use well under 1% of R2's free 10 GB-month ([reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md), "Cost at scale"). The card is charged only past the free allowance.

## What it's for

Nightly D1 backups go to a private R2 bucket with a bucket lock, encrypted
to a post-quantum age key that lives only in Cloudflare Secrets Store
(reliability decision 0004). Cloudflare won't let anyone create a bucket
until R2 is turned on, and it asks for a payment method first. Without
this step, backups phase 0 can't start. You keep no key, password-manager
entry or paper copy: this replaces the old "Make the backup encryption
key" task.

## Why a person

Only a signed-in account owner can add a payment method and accept the R2
subscription, and adding one is Jim's call alone
([cost/AGENTS.md](../../../cost/AGENTS.md)). Everything after it (the
usage notification, the bucket, its lock and lifecycle rules, the key, the
tokens) is made by the `infra` stack and Infra Mint, and each credential
run waits for your Approve tap.

## Before you start

- Signed in to dash.cloudflare.com as the account's Super Administrator.
- An agent has told you the billing check now accepts R2 (the first PR of
  [reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)).
  Before that, the weekly Billing check would ask you to remove the card.
- A card you are happy to keep on the account. Charges are booked as
  owed back to you in the financial ledger if they ever happen.

## Steps

1. dash.cloudflare.com > **Manage Account** > **Billing** > **Payment
   info**: add the card.
2. Left menu > **R2 Object Storage** > **Purchase R2** (or **Get
   started**): accept the R2 plan. It shows $0 and the free allowance.
   Don't create a bucket; the job engine's deploy makes the backup bucket.
3. Don't add a notification by hand. The `infra` `cloudflare` stack
   makes Cloudflare's usage notifications and mails them to the
   account's members (`infra/src/stacks/billing_alert.rs`; Jim,
   2026-12-19: "Can we do that through IaC instead?"): one at a tenth of
   R2's free Class A operations, next to the account-wide alert at $5.
   R2 storage gets its own once Cloudflare's product value for it is
   known ([infra issue](../../../infra/issues/r2-storage-usage-alert.md));
   until then the $5 alert and the Billing check's daily R2 storage
   budget in [free-tiers.md](../free-tiers.md) cover it.
4. Tell any thread "done". An agent then opens backups phase 0, which
   asks you to approve one Infra Mint run (the key and the put-only R2
   token).

## Where secrets go

None. This task makes no secret. The backup key that follows is made by
Infra Mint straight into Cloudflare Secrets Store, and nobody sees it.

## Verify

An agent asks the Cloudflare API for `r2/buckets` and gets an empty list
instead of "enable R2" (error 10042), and the weekly Billing check shows R2
with a payment method and no paid usage.

## Undo or rotate

To turn it off: delete every R2 bucket first (a locked object can't be
deleted until its lock ends, up to a year for weeklies), then cancel R2
under **Billing** > **Subscriptions** and remove the card. Backups stop
with it, so only do this after decision 0004 is replaced.
