---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Expert feedback / Phase 4: outcomes reach the work"
order: 40
added: 2026-12-22
---

Close the loop from what the experts say to the to-dos that wait on it, without copying their words out of Blue Eel (Jim, 2026-12-15: "All blue eel data should stay in blue eel"; the letter notes promise the same).

- **Counts, not words, leave Blue Eel.** A read-only `GET /api/experts/summary` for a machine caller returns per question: open or closed, number of answers, the date of the newest; and per letter and kind: open notes. No text, no names. A deterministic job (not an agent job: Jim, 2026-12-14) writes it daily to pane's scorecards, with `observe`-stage evals in `sparkhill/evals.toml`: a question open more than 14 days with no answer, and an answer or note waiting more than 7 days for the admin.
- **Outcomes reach the repo through Jim.** When the admin closes a question with an outcome (phase 1), the app shows the outcome with a **Copy for a thread** button: the question id, the outcome text and the to-do it unblocks. Jim pastes it into the project, and a thread does the to-do. Agents never read the experts' answers.

Ask Jim before building whether that second part is what he wants, or whether a thread may read closed questions' outcomes (the admin's words, not the experts') straight from the Worker with a read-only token from the broker. The answer changes what this to-do builds and the privacy notes, not phases 1 to 3. About 1 session, $0.
