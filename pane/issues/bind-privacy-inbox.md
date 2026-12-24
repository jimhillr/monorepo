---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 3: standard policy"
added: 2026-12-23
---

Prove privacy@jimhillr.com works end to end. Pane is bound to the privacy inbox Worker (`PRIVACY_INBOX` in [cloudflare/wrangler.toml](../cloudflare/wrangler.toml), [design_system decision 0005](../../design_system/docs/decisions/0005-privacy-inbox.md)), and Email Routing hands it mail to privacy@, but no real mail has gone through yet. Once pane is deployed with the binding, Jim sends one mail to privacy@jimhillr.com. Done when it gets the automatic answer, shows under **privacy@ requests** on Today and the Human issues page, and **Mark answered** takes it off; then delete this file. [standard-privacy-page](../../design_system/issues/standard-privacy-page.md) waits for it. $0.
