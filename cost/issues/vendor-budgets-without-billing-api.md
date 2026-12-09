---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Give each `billed` vendor with no billing read API an automated check of
what it actually billed against its budget in [`../budgets/`](../budgets/README.md),
so it stops showing as **unverified** in the Billing check
([cost decision 0002](../docs/decisions/0002-vendor-budgets.md), Jim,
2026-12-09: "we have billing automation that tracks what we pay and go red
if we are over budget for that vendor").

Today that is Claude Code ($25 a month), Porkbun ($40 a year) and
Squarespace ($60 a year); Jim's settings checks cover them meanwhile.
Candidates, each read-only and never printing card or address details:

- Read the vendors' receipt emails (invoice amount and date only) from a
  mailbox the check can read, or a forwarding address that lands in a
  Worker, and book the period's total against the budget.
- Claude Code: the session API's usage and rate-limit events, if they
  carry spend; otherwise receipts.
- Porkbun: its API shows each domain's expiry, so renewals due this period
  give an expected charge to hold to the budget.
- Squarespace: move the remaining domains to Porkbun
  ([`../../issues/cost-tracking-phase-4-domains-as-costs.md`](../../issues/cost-tracking-phase-4-domains-as-costs.md))
  and set its file to `free`.

Done when every `billed` file names an `api` the Billing check runs, or
the vendor is back to `free`. Do it in Rust with the port in
[vendor-billing-automation-in-pane.md](vendor-billing-automation-in-pane.md)
rather than growing `billing-check.sh`.
