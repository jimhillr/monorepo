---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
added: 2026-12-08
---

Keep Stripe Climate off by IaC. Jim turned it off by hand on 2026-12-08 after the test checkout showed "JIMHILLR will contribute 1% of your purchase to removing CO₂". His rule ([money.md](../../cost/docs/money.md), point 4): climate giving is a cost we book after revenue, never done through the payment seat. Find out whether Stripe's API exposes the Climate commitment (the Stripe CLI may have a `climate commitment` command; docs.stripe.com wasn't reachable from the agent sandbox). If it does, set it off in the `stripe` stack ([stripe-stack.md](stripe-stack.md)) with a read-only drift check. If it doesn't, add a `stripe-climate-off` entry to standards/settings.toml so the weekly digest asks Jim to re-check it, plus a step in the [open-stripe-account runbook](../../standards/docs/runbooks/open-stripe-account.md). $0.
