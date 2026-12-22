---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Expert feedback / Phase 2: notes on the practice"
order: 20
added: 2026-12-22
---

Let a signed-in expert leave a note on what they just practised, not only on a letter. Most of what the waiting to-dos need is about how practice feels: the check, live feedback, the hints, the aligned letters, the font, the look and the practice screen. Today an expert tries those in the **Practice lab** and has nowhere to say what they found.

On a practice page opened from the Practice lab (an expert is signed in on this device), show **Note on this practice** beside the practice buttons. It opens the same note box as a letter note, with the subjects check, feedback while drawing, hints, shapes, look and something else, and, filled in and shown before sending: the lab's mode choices, the lettering version, the letter or word on screen, and the kind of device (screen width band, touch or pen or mouse). Never the tracing, a learner's name or progress, and never when a learner session is open. If the note answers an open question (phase 1), the expert can pick it, and it is sent as an answer to that question.

Practice notes join the **Feedback** view with a filter (Letters, Practice, All) and use the same states (open, taken up, done in) and history. Same Worker, same `product_db` tables with a `kind` column (a D1 migration), same tests, an end-to-end test, and the [experts' guide](../docs/user/experts.md). About 1 to 2 sessions, $0. Do it after phase 1: both change the feedback Worker.
