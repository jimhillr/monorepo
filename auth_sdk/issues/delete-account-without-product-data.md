---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 80
added: 2026-12-24
---

Show **Delete my account** in every app that signs in, even where the app keeps nothing for the account ([risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 1). Today Cookbook and Cued wait until they keep something ([delete-account-cookbook-and-cued](delete-account-cookbook-and-cued.md)), but the jimhillr account's email is personal data from the first sign-in, and a person who only ever used Cookbook has no button to remove it. Register a handler that answers "nothing here" so the account service can erase the Auth0 user. Then delete the other to-do.
