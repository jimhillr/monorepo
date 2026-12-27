---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 70
added: 2026-12-24
---

Let a person see and copy the shared jimhillr account itself ([risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 1): its email, when it was made and last signed in. Each product already shows and copies what that product holds; this is only the account's own part, shown from the product the person is in, in that product's name, with the line that the sign-in is shared. Correcting the email is [change-email-2-account-service](change-email-2-account-service.md). A sign-in older than an hour signs in again first. An account with an unconfirmed email may see and copy only what it made itself (auth_sdk decision 0009).
