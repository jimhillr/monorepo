---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Blue Eel keeps each learner's name and practice on the device in `localStorage`, keyed by the name typed as **Student** in Practice settings: `blueeel.learner`, `blueeel.progress.<level>.<name>` ([progress.rs](../blue_eel/src/progress.rs)), `blueeel.place.<name>` ([place.rs](../blue_eel/src/place.rs)), `blueeel.mode.<mode>.<name>` ([modes.rs](../blue_eel/src/modes.rs)) and `blueeel.share.<name>` ([share.rs](../blue_eel/src/share.rs)). The only way to remove them is to clear the browser's site data ([user guide](../docs/user/blue-eel.md#getting-help)), so on a shared classroom or family tablet children's names stay on the device indefinitely, and anyone can type another child's name to open their progress. Add a **Forget this learner** action on the Practice settings page (`/settings`, [practice_settings.rs](../blue_eel/src/pages/practice_settings.rs)) that removes every key for that name, and the saved name, after a confirm; list what the app keeps on the device in the user guide's Blue Eel page; and test it in Playwright. A signed-in learner's server-side data is separate: deleting it is [rights phase 2](blue-eel-rights-2-data-rights.md). Moved from the retired `webapp/issues/` folder; found by the [risk audit](../docs/audits/2026-12-05-blueeel-risk.md#3-a-learners-name-and-progress-can-not-be-removed).
