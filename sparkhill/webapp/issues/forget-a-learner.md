---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Blue Eel keeps each learner's name and progress in `localStorage` (`blueeel.learner`, `blueeel.progress.<level>.<name>`) with no way to remove them except clearing the browser's site data. On a shared classroom or family tablet, children's names stay on the device indefinitely, and anyone can type another child's name to open their progress. Add a 'Forget this learner' action in the Settings panel that removes that name's progress keys (and the saved name), list what the app keeps in the user guide's Blue Eel page, and test it in Playwright. Found by the [risk audit](../../docs/audits/2026-12-05-blueeel-risk.md#3-a-learners-name-and-progress-can-not-be-removed).
