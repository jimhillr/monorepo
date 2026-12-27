---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 120
added: 2026-12-24
---

Find out and write down what a sponsor can see, copy, correct and remove ([risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 1 marks sponsor "not checked"). List what the sponsor portal, Stripe and the financial ledger each keep about a sponsor, fill in sponsor's `[rights]` table in [privacy.toml](../docs/privacy.toml), and open to-dos for any right with no button. The [privacy page](../src/pages/privacy.rs) already says payment records stay as long as tax law requires (PRIV-304) and sends requests to privacy@jimhillr.com. Stripe's own customer portal may cover part of it ([human task](../../issues/human/set-up-stripe-sponsor-self-service.md)).
