---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 70
added: 2026-12-24
---

Let a person see, copy and correct the shared jimhillr account itself ([risk decision 0005](../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 1): its email, when it was made and last signed in. Each product already shows and copies what that product holds; this is only the account's own part, shown from the product the person is in, in that product's name, with the line that the sign-in is shared. Changing the email is confirmed at the new address before it takes effect and announced to the old one. A sign-in older than an hour signs in again first. An account with an unconfirmed email may see and copy only what it made itself (auth_sdk decision 0009). This belongs to the new `account` project ([standards decision 0055](../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 10), whose first decision is the one on changing an account's email: move this file there when the project exists, and put nothing for it in `auth_sdk`. Check what Auth0's Free plan allows for changing an email first.
