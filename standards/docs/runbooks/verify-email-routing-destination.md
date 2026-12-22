# Verify the Email Routing destination

- **Kind:** one-time (again only if the destination is deleted or changes)
- **Status:** open (issues/human/verify-email-routing-destination.md)
- **Time:** about 2 minutes
- **Cost:** $0. Cloudflare Email Routing is free on every plan and only
  forwards: nothing is stored at Cloudflare.

## What it's for

privacy@jimhillr.com is the contact on the standard privacy page
([design_system decision 0001](../../../design_system/docs/decisions/0001-privacy-and-consent.md),
open question 3), so it must reach a person before any app shows the
page. The `cloudflare` stack in `infra`
([email_routing.rs](../../../infra/src/stacks/email_routing.rs)) turns on
Email Routing for jimhillr.com, adds the Cloudflare account's member as
the one destination (read from the account at plan time, so no address
is in git) and forwards privacy@ there. Cloudflare holds every forward
until the destination's owner clicks the link it mails them.

## Why a person

Only the inbox's owner can click the link. No API token can mark an
address verified, and agents never read Jim's mail.

## Before you start

- The PR that adds `email_routing.rs` has landed, Infra Mint has given
  the infra tokens their Email Routing permissions, and Infra Apply of the
  `cloudflare` stack has run. The thread that asked you will say when.
- Access to the inbox of the Cloudflare account's member (the address
  you sign in to dash.cloudflare.com with).

## Steps

1. Look in that inbox for an email from Cloudflare titled like
   "[Cloudflare]: Verify your email address" (it may land in spam).
2. Open its **Verify email address** link and confirm on the page it
   opens.
3. Tell the thread "verified" (or quote HUM-955Q).

If the email never came or the link has expired, open
**dash.cloudflare.com > jimhillr.com > Email > Email Routing > Destination
addresses** and choose **Resend verification** beside the address. Don't
add or delete anything there by hand: the stack owns them.

## Where secrets go

None. Email Routing has no secret; the destination address is only in
Cloudflare and in OpenTofu state as a `sensitive` value.

## Verify

- **Email > Email Routing > Destination addresses** shows the address as
  **Verified**, and **Routing rules** shows privacy@jimhillr.com as
  **Active**.
- An email sent to privacy@jimhillr.com from another account arrives in
  the inbox.
- The `email-routing-destination` settings check in
  [standards/settings.toml](../../settings.toml) re-checks it every 90
  days.

## Undo or rotate

To stop forwarding, remove the address from `receivers()` in
`email_routing.rs` by PR; Infra Apply deletes the rule. Changing the
destination means changing who the account's member is, then a new
verification.
