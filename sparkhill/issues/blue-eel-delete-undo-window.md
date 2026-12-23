---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 30
added: 2026-12-23
---

Move Blue Eel's **Delete my account** for adults (guardians, experts, educators) to the 90-day undo window from [risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md) using [product_db soft delete](../../product_db/docs/user/README.md#soft-delete): today `src/guardians/rights.rs` erases at once. Learners stay erased at once (PRIV-305); a guardian account whose only data is learners they alone look after also erases at once, unless Jim answers question 2 of the decision otherwise. Keep `restore/replay-deletes.sql` in step, add **Keep my account** and **Erase now instead**, bump the learner notice, and register Blue Eel's handler with the account service ([how](../../auth_sdk/docs/user/README.md#how-to-add-delete-my-account-to-an-app)).
