---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Feedback by role (feedback 0001)"
order: 10
added: 2026-12-23
---

Tag form feedback and support requests with the sender's role, and keep their identity only by their choice ([feedback decision 0001](../docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md) item 1). In `feedback_worker`, take the role from the product's verified session (a callback the product passes in, `user` when signed out), never from the body, and store it in a new `role` column (a migration in `feedback/worker/migrations/`). Add **Include my account so you can follow up** to `FeedbackForm` and `AskForHelp`, shown only when signed in, off by default, and in the preview (FDBK-002). When it's ticked, the Worker stores the account id from the session. Read each product's role ranking from its `docs/feedback.toml` (`[roles] expert = 1, user = 9`, lower first) and show the role and rank in the staff inbox (`feedback/manage`). Pass the stored role to the agent read API: read the `role` column in `form_rows` and `support_rows` (`feedback_worker::agent::read`), set it with `AgentItem::from_role`, and fill `AgentConfig::roles` from the same `docs/feedback.toml`; never add the account column to those queries (FDBK-012). Draft FDBK-013 ("Feedback carries the sender's role, and their identity only by their choice", must) in `docs/requirements.md` with its evals, update FDBK-003's Accept to allow the role, and update the [user guide](../docs/user/README.md). About 1 session, $0.
