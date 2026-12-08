---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel accounts and roles"
order: 10
added: 2026-12-08
---

Parents and guardians sign up in the Blue Eel management app and create learners with no account of their own, as [sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md) items 4 to 6 say: the `learner` rows and `learner#guardian` relationships in the `blue_eel` tenant, the learner key a signed-in adult hands to a device, revoking it, and Blue Eel's learner-key exchange that fetches the learner's program and sends only their progress (letters and words finished), with the plain-words "what we share" list the guardian agrees to (decision 0002 item 11) and an e2e test that the list matches what is sent. Needs the consent review of the human task that comes with it (COPPA and GDPR-K) before sign-up opens, the threat models for the Worker and the app, and a requirements PR rewording SPRK-006 for progress sharing (after the SPRK-006 analytics change lands). Sign-up stays off behind a mode until Jim turns it on. Needs [blue-eel-manage-3](blue-eel-manage-3-app-shell-and-letters.md).
