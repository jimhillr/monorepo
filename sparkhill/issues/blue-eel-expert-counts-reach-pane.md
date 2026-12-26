---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Expert feedback / Phase 4: outcomes reach the work"
order: 40
added: 2026-12-22
---

Show when the experts, or the admin, are being kept waiting, in Blue Eel's own admin **Inbox**, not on a pane page: what is about one product belongs in that product (Jim, 2026-12-24; [what belongs in pane](../../pane/docs/mission.md#what-belongs-in-pane)). Agents already read the experts' words with a grant from the admin (SPRK-032, [`src/agent.rs`](../blue_eel_manage_worker/src/agent.rs)); this part is counts only, so it needs no grant.

- **The counts.** Add a read-only `GET /api/experts/summary` to `blue_eel_manage_worker` that returns counts and dates with no text, name or account ID: per question, whether it is open, how many answers it has and the newest one's date; per letter and kind, how many notes are open; and the oldest answer or note still waiting for the admin's reply, move or outcome. Decide who may call it: a job isn't a signed-in adult. The Worker's own hourly sweep can keep the counts, with no new secret.
- **In the Inbox.** Add what waits for the admin to [`attention.rs`](../blue_eel_manage_worker/src/attention.rs), which the Inbox and pane's Products strip already read. [New feedback's count](blue-eel-new-feedback-count.md) changes the same file, so do one after the other.
- **The evals.** Two `observe` evals in [`evals.toml`](../evals.toml): a question open more than 14 days with no answer, and an answer or note waiting more than 7 days for the admin.

Add its load eval ([performance rules](../../performance/docs/rules.md) PERF-101), its rows in `docs/api.toml` and the risk files, and a test that no text or name is in the answer. About 1 session, $0.
