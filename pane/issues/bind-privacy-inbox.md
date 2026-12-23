---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 3: standard policy"
added: 2026-12-23
---

Bind the privacy inbox Worker to pane, so open privacy@ requests show on Today and the Human issues page ([design_system decision 0005](../../design_system/docs/decisions/0005-privacy-inbox.md)). Pane's code is in: `GET /api/privacy/requests` and `POST /api/privacy/requests/<id>/close` ([cloudflare/src/lib.rs](../cloudflare/src/lib.rs) `handle_privacy`) and the `PrivacyRequests` list ([web/src/privacy.rs](../web/src/privacy.rs)), which say "isn't bound to pane yet" until then. Once the Worker `jhr-sv-p1-22g4tq5b` is deployed (check `https://jhr-sv-p1-22g4tq5b.jim-hill-r.workers.dev/version.json`), add to [cloudflare/wrangler.toml](../cloudflare/wrangler.toml):

```toml
[[services]]
binding = "PRIVACY_INBOX"
service = "jhr-sv-p1-22g4tq5b"
```

It is separate because Cloudflare refuses a service binding to a Worker that doesn't exist yet and projects deploy in parallel ([deploy-order-service-bindings](../../standards/issues/deploy-order-service-bindings.md)). Add `pane/cloudflare/wrangler.toml` to the record's `bound_in` ([jhr-sv-p1-22g4tq5b.toml](../../design_system/docs/resources/jhr-sv-p1-22g4tq5b.toml)). Done when a test mail to privacy@jimhillr.com gets the automatic answer and shows in pane, and **Mark answered** takes it off. $0.
