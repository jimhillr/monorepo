# Turn on Workers Paid for sign-in email

- **Kind:** one-time
- **Status:** done 2026-12-15 (HUM-BRDZ): Jim turned it on, and a password reset from `sign-in@jimhillr.com` reached his Gmail the same day. Kept for a rebuild
- **Time:** about 5 minutes
- **Cost:** $5 a month (Workers Paid). It includes 3,000 emails a month from Cloudflare Email Service, then $0.35 per 1,000, and 10 million Worker requests a month. Budget $10 a month with an alert past $5 ([cost/budgets/cloudflare.toml](../../../cost/budgets/cloudflare.toml), Jim, 2026-12-15).

## What it's for

Sign-in email (verification links, password resets) moves from Auth0's
built-in test sender, which Gmail flagged as suspicious, to Cloudflare
Email Service, sent from `sign-in@jimhillr.com` with SPF, DKIM and DMARC
on our own domain. Jim picked it on 2026-12-15. On Workers Free,
Cloudflare Email Service only sends to verified addresses, so people
signing up wouldn't get their link. Everything else is code: the
`cloudflare` stack onboards `jimhillr.com` as a sending domain
(`infra/src/stacks/email_sending.rs`) and sets the billing alert
(`billing_alert.rs`), and Infra Mint writes the SMTP token straight into
Auth0 ([auth0-email-provider](auth0-email-provider.md)).

## Why a person

Workers Paid is a paid subscription, and starting one is Jim's call alone
([cost/AGENTS.md](../../../cost/AGENTS.md), cost decision 0002).
Cloudflare's API only starts plans with no base charge, and the infra guard
never lets IaC create a billable subscription.

## Before you start

- Signed in to dash.cloudflare.com as the account's Super Administrator.
- The card from [Turn on R2](turn-on-r2.md) is on the account.
- The PR that added this runbook has landed, so the Billing check expects
  the $5 plan and goes yellow only past $5.

## Steps

1. dash.cloudflare.com > **Compute** > **Workers & Pages** > **Plans** (or
   search the dashboard for "Workers plans").
2. Under **Workers Paid**, choose **Purchase** and confirm $5 a month on
   the card already on file.
3. Approve the Infra Apply and Infra Mint runs an agent links you to (they
   onboard `jimhillr.com` and put the SMTP token into Auth0). They can run
   before or after step 2.
4. Tell any thread "done".

## Where secrets go

None from you. Infra Mint makes the Cloudflare token `jimhillr-auth0-email`
(Email Sending Write only) and writes it straight into Auth0's email
provider as the SMTP password. No GitHub secret, chat or note holds it.

## Verify

An agent asks Cloudflare for `GET /accounts/{id}/email/sending/limits` and
sees `recipient_mode` is no longer `verified_only`, and the daily Billing
check shows the Workers Paid subscription at $5 within the $10 budget. Then
sign in on a Blue Eel or Cookbook page with a new Gmail address: the
verification email comes from `sign-in@jimhillr.com` and Gmail shows no
warning.

## Undo or rotate

To stop: Infra Mint or a PR moves Auth0 back to its built-in sender first
(or sign-in email stops), then **Workers & Pages** > **Plans** > downgrade
to Workers Free. Nothing is lost; Workers past the free limits fail again
instead of billing.
