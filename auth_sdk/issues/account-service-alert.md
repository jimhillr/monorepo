---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 25
added: 2026-12-23
---

Tell somebody when an account can't be erased. [The account service](../docs/decisions/0008-delete-my-account.md) retries every hour and logs which product or Auth0 call failed, but nobody reads that log. Report accounts stuck for more than a day (a count and the product's name, never an account ID) to pane's repo health lights, which every scheduled job already reports to, before the first product registers.
