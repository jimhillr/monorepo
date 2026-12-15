---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-15
---

Jim, 2026-12-15: "Can we set usage limits within cloudflare to guarantee we stay below $10 a month?" Cloudflare has no hard spending cap on Workers Paid, so today nothing *guarantees* it: the daily Billing check goes yellow past $5 and red past $10 (`cost/budgets/cloudflare.toml`), and the `cloudflare` stack's `billing_budget_alert` emails at $5 of usage charges. Build a brake that acts on its own before $10: a job-engine job (operate, AGENTS.md "A job engine") that reads this period's usage (`GET /accounts/{id}/billing/usage` or the Workers analytics behind it, with the existing `CLOUDFLARE_BILLING_READ_TOKEN`) every hour and, past about $8, turns off what bills, in this order: Auth0's email provider back to the built-in sender (no more Email Service sends), then Workers routes for public hosts that aren't sign-in. Each step goes through IaC or Infra Mint, never a hand write (risk decision 0003), and pages Jim. Weigh first whether a per-Worker CPU limit (`limits.cpu_ms`, Workers Paid only) and the existing rate limiting rules make the worst month small enough that the alert alone is enough; write that down with the numbers ($0.30 per million requests past 10 million, $0.02 per million CPU ms past 30 million, $0.35 per 1,000 emails past 3,000). Cost at scale and the downtime trade-off go in the PR; Jim decides whether a brake that can stop sign-in email is worth it.
