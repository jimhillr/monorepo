---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Expert feedback / Phase 4: outcomes reach the work"
order: 40
added: 2026-12-22
---

Close the loop from what the experts say to the to-dos that wait on it, through the shared agent read API ([feedback decision 0001](../../feedback/docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md), which replaces Jim's 2026-12-22 outcome-only read and the **Copy for a thread** button). Do it after the feedback project's [agent access grants](../../feedback/README.md#agent-access) (built) and [agent read API](../../feedback/README.md#the-agent-read-api) ([guide](../../feedback/docs/user/README.md#serve-feedback-to-an-agent), built).

- **Blue Eel's agent views.** Mount `/api/agent/access` ([guide](../../feedback/docs/user/README.md#let-the-admin-grant-agents-access)), `/api/agent/feedback` and the **Agent access** page (admin only) in Blue Eel. Write an agent-safe view for each kind: letter notes (letter, lettering version, tags, state, text, replies), practice notes (phase 2: the lab's choices, the lettering version, the device kind and the text), question answers and replies with the question id, and each closed question's outcome. Senders appear as `expert-1` and so on, and the admin as `admin`. There is never an email, a sub or anything about a learner, and a test checks it.
- **Counts to pane.** A read-only `GET /api/experts/summary` returns counts with no text: per question, whether it is open, how many answers it has and the newest date; per letter and kind, how many notes are open. A deterministic job (Jim, 2026-12-14) writes it daily to pane's scorecards, with `observe` evals in `sparkhill/evals.toml` for a question open more than 14 days with no answer, and an answer or note waiting more than 7 days for the admin.
- **Tell the experts.** Update the [experts' guide](../docs/user/experts.md), the `/privacy` page and the draft expert agreement: agents read experts' notes and answers through this API, without names, to write to-dos. The words stay stored in Blue Eel. Rank `expert` above `user` in `docs/feedback.toml`.

Add the end-to-end test against the real Worker (`e2e/manage-worker.ts`): ask, approve as admin, read, and find no email or sub. Update the threat model (`docs/threat.toml`). About 1 session, $0.
