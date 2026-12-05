---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

**Begin** on Blue Eel's home page always opens `/letter` (`webapp/src/pages/home.rs`), and a finished level's saved progress is never restored (`progress::restore` drops a complete state, so `begin` in `components/practice.rs` saves a fresh one). So a learner who has finished the letters and moved on to words or capitals, and comes back another day and presses **Begin**, as the [user guide](../docs/user/blue-eel.md#getting-started) tells them to, starts the whole letter course again from b with no sign of their work. The same happens to anyone who finishes a level and closes the page before pressing **Go**. The guide promises "closing the page and coming back later carries on where that learner left off". Save each learner's current level and technique round when it changes, have **Begin** open it, and keep a finished-but-not-Go'd level on its "ready for the next level" screen. Add a Playwright test (a learner past the letters reloads, presses Begin and lands on words), and update the guide. Found by the blueeel actor's user-docs audit: [report](../docs/audits/2026-12-05-blueeel-user-docs.md).
