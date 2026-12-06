---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 90
added: 2026-12-05
---

Finish telling the learner what to change while they draw ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design sections 2 and 3). Done so far (SPRK-012): after Done a miss names its reason (`tracing/src/tracing_check/hints.rs`, `curves` and `compare` only), the `live-feedback` mode marks ink that leaves the letter as it is drawn (`offLetter` in `blue_eel/src/canvas_js.rs`, nearest point of the demonstration within the curves leash), and ink going the wrong way along it (`againstLetter`: every stroke point within half the leash heads more than 120 degrees from the pen's last 4 line units; on 2026-12-06 it marked every lowercase letter traced backwards and none traced forwards). Left: (1) if a long word makes the nearest-point search slow on a phone, swap it for a distance field (a small grid of distances to the nearest stroke) and time it against [blue-eel-speed-requirement-and-budgets](blue-eel-speed-requirement-and-budgets.md); (2) once the domain experts agree on the hint words and on whether live feedback helps or distracts a young learner, show them with every check and decide the live feedback default (a should change to SPRK-012).
