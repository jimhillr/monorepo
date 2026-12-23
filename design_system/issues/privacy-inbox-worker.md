---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 3: standard policy"
order: 25
added: 2026-12-23
---

Make privacy@jimhillr.com work without a personal inbox. Jim, 2026-12-23: "I don't really want things going to my personal email since I would mostly ignore it in that context. I think logging it to a long term storage and surfacing it in pane as a human task is the way to go." Email Routing is already on for jimhillr.com (`infra/src/stacks/email_routing.rs`); nothing forwards anywhere. Build a Cloudflare Email Worker (`email()` handler, free on Workers) that, for each message to privacy@: (1) stores the raw message and its parsed sender, subject, date and body in long-term storage we own (R2 or D1, per the database policy; encrypted at rest, kept as long as the privacy policy says we answer and keep requests), (2) sends one automatic reply from privacy@ that says the request was received and will be answered within 30 days (the promise in [policy.md](../docs/privacy/policy.md)), through Cloudflare Email Service with the EML rules in `standards/docs/email.md`, never replying to bounces, auto-replies or SPF/DMARC failures, and (3) shows each open request in pane as a human task with its received date and 30-day due date, which Jim closes when answered. Then add the routing rule in `email_routing.rs` (`cloudflare_email_routing_rule`, action `worker`) and the Worker to `infra` and its deploy. Design first as a decision record with Cost at scale, threat model (spam, abuse, personal data in the store) and how pane reads the store. Done when a test mail to privacy@ gets the auto-reply and appears in pane. Unblocks [standard-privacy-page](standard-privacy-page.md).
