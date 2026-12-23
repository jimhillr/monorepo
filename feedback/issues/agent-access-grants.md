---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Feedback by role (feedback 0001)"
order: 20
added: 2026-12-23
---

Let a product's admin grant an agent one hour of read-only access to the product's feedback ([feedback decision 0001](../docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md) item 4). In `feedback_worker`: `POST /api/agent/access` (product, a reason of at most 200 characters) answers a short code, an approve link and a poll secret. `POST /api/agent/access/poll` answers `pending`, `denied`, `expired` or the token. Codes last 10 minutes and are kept 1 day. Store only hashes of the poll secret and the token, in two `product_db` tables. In `feedback_manage`: an **Agent access** page at the approve link, admin only (`auth_sdk` 0006). It shows what the grant unlocks (which kinds, since when, read-only, 1 hour) and the reason, and offers **Approve**, **Deny**, and a list of live grants with **Revoke**. Rate-limit the start route through the product's binding. Add a threat entry to `docs/threat.toml` (a leaked token reads agent-safe data for at most an hour) and Worker tests, plus an end-to-end test in the first product that mounts it. Follow risk decision 0003. About 1 session, $0.
