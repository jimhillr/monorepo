---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 70
added: 2026-12-24
---

Let a person see, copy and correct their jimhillr account in every app that signs in ([risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 1). Today only delete is shared ([decision 0008](../docs/decisions/0008-delete-my-account.md)). On the account page add **What we keep about you**: the account's email, when it was made and last signed in, and each product's part through a handler the product registers, as it does for delete; **Save a copy**, one JSON file of the same; and a way to change the email, which is confirmed at the new address before it takes effect and announced to the old one. A sign-in older than an hour signs in again first. An account with an unconfirmed email may see and copy only what it made itself (auth_sdk decision 0009). Check what Auth0's Free plan allows for changing an email before designing that part.
