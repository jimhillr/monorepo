---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 40
added: 2026-12-23
---

Make feedback and support requests go with the person ([risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md)): register a delete handler with `auth_sdk` so a deleted jimhillr account soft-deletes its support requests and signed-in feedback through `product_db`, and list anonymous feedback (no account) under `[[kept_after_delete]]` with its existing retention. [How to register a handler](../../auth_sdk/docs/user/README.md#how-to-add-delete-my-account-to-an-app).
