---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 3: standard policy"
added: 2026-12-23
---

Take security@jimhillr.com through the privacy inbox Worker ([`privacy_inbox`](../privacy_inbox/README.md), [decision 0005](../docs/decisions/0005-privacy-inbox.md)). Every site's `/.well-known/security.txt` already names it as the `Contact` (`risk/docs/security.txt`, THR-014), and it bounces until this lands. Add a second route in `infra/src/stacks/email_routing.rs` (`routes()`) to the same Worker, accept both addresses in the `email` handler, keep a `mailbox` column (`privacy` or `security`) so pane can tell them apart, tag security reports so only the security reviewer role reads them, and send an automatic answer without the 30-day promise (say a person reads every report and how to send one safely). Amend decision 0005 or write 0006 for the access rule. Depends on [bind-privacy-inbox](../../pane/issues/bind-privacy-inbox.md). Done when a test mail to security@ gets its automatic answer and appears in pane, apart from privacy@ requests. $0.
