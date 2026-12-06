---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 90
added: 2026-12-05
---

Tell the learner what to change while they draw ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design sections 2 and 3). After Done is done (SPRK-012, `webapp/src/tracing_check/hints.rs`), in the `curves` and `compare` checks only; once the domain experts agree on its words, show them with every check. While drawing: a distance field for the letter (a small grid of distances to the nearest stroke) or the corridor test, checked on each pointer move, so the app can show the learner they have left the line or are going the wrong way. Whether live feedback helps or distracts a young learner is an experts' call: put it behind its own mode and try it in `compare` first. Keep it inside the speed budgets ([blue-eel-speed-requirement-and-budgets](blue-eel-speed-requirement-and-budgets.md)).
