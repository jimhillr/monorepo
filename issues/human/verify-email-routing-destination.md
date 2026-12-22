---
id: HUM-955Q
added: 2026-12-22
unblocks: privacy@jimhillr.com, the contact on every app's privacy page
runbook: standards/docs/runbooks/verify-email-routing-destination.md
---

## Requirement

Click the verification link Cloudflare emails to the Cloudflare account's address, so privacy@jimhillr.com starts forwarding there. The standard privacy page names privacy@jimhillr.com as the contact (design_system decision 0001), and no page may show it until it works. Turning on Email Routing, adding the destination and the forwarding rule are all made by the infra stack (`infra/src/stacks/email_routing.rs`); Cloudflare sends the link when Infra Apply first adds the destination.

## Why it can't be automated

Cloudflare forwards to a destination only after its owner clicks the link sent to that inbox. No API token can verify an address (the API refuses `status = "verified"` from anyone but Cloudflare's own admins), and agents never read Jim's inbox.

## Runbook

[Verify the Email Routing destination](../../standards/docs/runbooks/verify-email-routing-destination.md)
