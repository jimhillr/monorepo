---
kind: todo
priority: backlog
tags: [agent-generated, agent-ignore]
added: 2026-12-07
---

When Jim accepts [infra 0001](../../infra/docs/decisions/0001-domain-registrar.md), the Cloudflare account gets a payment method for Cloudflare Registrar. Change the weekly billing check (standards/scripts/billing-check.sh, ported to Rust if it is touched, QUAL-404) and the [payment-method-check runbook](../../standards/docs/runbooks/payment-method-check.md) so Cloudflare expects exactly one payment method and fails on any subscription or paid plan, since Cloudflare has no hard spending cap. Remove agent-ignore once Jim accepts the decision.
