---
kind: todo
priority: backlog
tags: [agent-generated, agent-ignore]
epic: Tracing accuracy
order: 90
added: 2026-12-05
---

Once the domain experts agree on the hint words and on whether live feedback helps or distracts a young learner, show the hints with every check and decide the live feedback default (a should change to SPRK-012). This is the last part of telling the learner what to change while they draw ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design sections 2 and 3). Agents can't do it until the experts answer: it waits on the experts, who join through the app and are asked this under **Questions** (`live-feedback-and-hints` in [expert-questions.toml](../docs/expert-questions.toml)), and on their tracing session ([HUM-AKJH](../../issues/human/label-blue-eel-tracings.md)), where they can try both. The words to review are in `tracing/src/tracing_check/hints.rs`; today only the `curves` and `compare` checks show them, and the `live-feedback` mode is off by default.

Done so far (SPRK-012): after Done a miss names its reason (`hints.rs`), and the `live-feedback` mode marks ink that leaves the letter (`offLetter` in `blue_eel/src/canvas_js.rs`) and ink going the wrong way along it (`againstLetter`) as it is drawn. On 2026-12-15 its speed was measured on a long word: "handwriting" (890 demonstration points) at 4x CPU slowdown took 0.7 ms a pen move at the 95th percentile, so the nearest-point search stays and no distance field is needed. The `live-feedback-keeps-up` eval (`e2e/speed.spec.ts`, SPRK-013) holds it within 4 ms and says when a distance field (a small grid of distances to the letter) is due.
