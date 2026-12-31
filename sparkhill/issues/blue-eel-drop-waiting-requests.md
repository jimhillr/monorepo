---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-30
---

Take out answering a waiting share request, or give it a new use. Nothing makes one since the Share panel stopped asking on 2026-12-30, and any made before ended by 2027-01-13. What is left is `approve_request` and `decline` in [give.rs](../blue_eel_manage_worker/src/grants/give.rs), the `ask` rows read in [grants.rs](../blue_eel_manage_worker/src/grants.rs), the `Requested` email in [mail.rs](../blue_eel_manage_worker/src/retention/mail.rs), and `only_waiting` in [the app's grants](../blue_eel/src/components/grants.rs). Check first whether a teacher or an expert asking a parent directly, as classes move to parent sharing, wants the same request.
