---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Expert feedback / Phase 1: questions for the experts"
order: 10
added: 2026-12-22
---

Let Blue Eel ask its experts the questions its waiting to-dos need answered, so each expert sees one short list of what to look at and answers in the app. Today the only way to give feedback is a note on one letter (`blue_eel_manage_worker/src/feedback.rs`, the **Letters** and **Feedback** views), and nothing tells an expert what we need from them.

- **Questions live in the repo.** `sparkhill/docs/expert-questions.toml` lists each question: an id, the words, what it is about (a letter set at a lettering version, a Practice lab mode and its choices, or the look), optional choices (such as "Helps / Distracts / Not sure"), the Practice lab setup or letters to open beside it, and the to-do it unblocks. The build compiles it in, so a new question is a reviewed PR and no one types questions into the live app.
- **Experts answer in the app.** A **Questions** view, first in the experts' left bar, lists the open questions. Each opens with a button that sets up what it asks about (the Practice lab choices or the letter), the choices, a note box (at most 1,000 characters) and **Send answer**. Experts see each other's answers and can reply, as with letter notes. Nothing about a learner is ever part of an answer.
- **The admin closes a question** with a short outcome in their own words; a closed question moves under **Answered** with its outcome. How outcomes reach the to-dos is phase 4.
- **Storage:** two tables in Blue Eel's own D1 database through `product_db` (answers, replies) plus the existing append-only history, in the daily write budget; answers stay in Blue Eel (Jim, 2026-12-15).
- **First questions** (one each): the feedback hint words and whether live feedback helps or distracts a young learner ([feedback hints](tracing-feedback-says-what-to-fix.md)); a first pass over the 52 letters at the newest version ([letter shapes](letter-shapes-expert-review.md)); and which look should be the default ([design-system look](blue-eel-design-system-default.md)). Leave the Bevy practice screen to its own to-do.

Add a should requirement (SPRK-019, "Blue Eel's experts can answer what Blue Eel asks them") with its evals, the Worker tests and an end-to-end test against the real Worker (`e2e/manage-worker.ts`), and update the [experts' guide](../docs/user/experts.md), and the threat model (`docs/threat.toml`). About 2 sessions, $0 (tens of D1 rows a week).
