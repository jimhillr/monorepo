---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 15
added: 2026-12-07
---

Add a `stripe` stack to infra (Jim asked 2026-12-07 whether Stripe allows IaC): the official provider [stripe/stripe](https://github.com/stripe/terraform-provider-stripe), pinned to an exact 0.x version in `terrars_stripe.json` with only `stripe_product` and `stripe_price` generated, both allowlisted in `src/guard.rs` (IAC-004). It declares one product per app in the sponsorship portal's `apps.toml` (metadata `app`) and its preset one-time and monthly sponsorship amounts, so Stripe config changes only by PR and is applied from main (risk decision 0003). Plans use `STRIPE_INFRA_READ_KEY` (repository secret), applies `STRIPE_INFRA_APPLY_KEY` (`infra` environment); both come from [make-stripe-restricted-keys.md](../../standards/docs/runbooks/make-stripe-restricted-keys.md). Never `stripe_webhook_endpoint`: its signing secret would land in state (IAC-002); the money run reads settled payments instead. Check the provider works with OpenTofu's registry and terrars before building; if it doesn't, record why in infra/README.md and let the portal send inline `price_data` instead. $0.
