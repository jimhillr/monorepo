---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 26
added: 2026-12-23
---

Send the one confirmation email of PRIV-301 when somebody deletes their account: what goes, when, and how to keep it, with no link that acts on its own. [The account service](../docs/decisions/0008-delete-my-account.md) is the place to send it from, and needs the person's verified email from their token at the time of the ask, not kept afterward. Follow [email.md](../../standards/docs/email.md).
