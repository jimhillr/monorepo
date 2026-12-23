---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Feedback by role (feedback 0001)"
order: 30
added: 2026-12-23
---

Serve `GET /api/agent/feedback` from `feedback_worker`, the only way an agent reads a product's feedback ([feedback decision 0001](../docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md) items 3 and 5). It accepts only a live token from [agent access grants](../README.md#agent-access) (`feedback_worker::agent`: `bearer`, `find_token` and `GrantRow::is_live`), serves only the grant's `kinds` and nothing older than its `since`, answers newest first with `since` and `kind` filters and a page limit, and never writes. Define an `AgentView` trait in `feedback_model`. Each kind of item (form feedback, support request, and each product's specific feedback) declares its agent-safe struct on an allow-list, and a test fails if any agent struct has a field named like a name, email, account id, sub, IP, learner or tracing. Run every text through `clean`. Replace senders with labels that are stable within one read (`expert-1`). Never include the opted-in identity. Mark each item with its role rank. Add a `chores feedback read --product <name>` command that starts the access request, prints the approve link in a code block, polls, and writes the reply to a local file for the triage skill. Draft FDBK-012 ("An agent sees only agent-safe fields", must) with its evals. About 1 to 2 sessions, $0.
