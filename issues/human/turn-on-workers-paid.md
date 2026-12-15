---
id: HUM-BRDZ
added: 2026-12-15
unblocks: sign-in email from jimhillr.com through Cloudflare Email Service
runbook: standards/docs/runbooks/turn-on-workers-paid.md
---

## Requirement

Turn on Workers Paid ($5 a month) on the Cloudflare account, which already has a card for R2. Cloudflare Email Service then sends sign-in email (verification links, password resets) from sign-in@jimhillr.com to any address; on Workers Free it sends only to verified addresses. You picked Cloudflare Email Service on 2026-12-15 because Gmail flagged Auth0's built-in test sender. The sending domain, its DNS records, the billing alert and the SMTP token in Auth0 are all made by the infra stack and Infra Mint, which only wait for your Approve taps.

## Why it can't be automated

Workers Paid is a paid subscription, and starting one is Jim's call alone (cost/AGENTS.md, cost decision 0002). Cloudflare also refuses to start a plan with a base charge through its API (account subscriptions only take $0 plans), and the infra guard never lets IaC create a billable subscription (cloudflare_account_subscription is in BILLABLE_TYPE_PREFIXES).

## Runbook

[Turn on Workers Paid for sign-in email](../../standards/docs/runbooks/turn-on-workers-paid.md)
