---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 80
added: 2026-12-05
---

Make `curves` the default check once it has earned it ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 5). Needs: enough of the experts' uploaded tracings, letter by letter, on the [scorecard on **Tracings**](../docs/user/experts.md#how-to-read-the-scorecard); that scorecard showing no more wrong passes and fewer wrong misses than `points` on the labelled tracings, with tolerances set from them; the experts' agreement; and a sparkhill decision record (letters as curve files, the five judgements, the tolerances and where they came from, with its Cost at scale). In the same PR reword SPRK-003 so stroke order and direction on every letter are explicit and 'wherever it sits' covers up-and-down within the tolerance, and update its evals: a must-requirement change, so Jim approves. Then delete the `points` check, `patterns.json`, the mode's `points` and `compare` choices if the experts no longer need them, and the pinned weak-spot tests in `tracing/src/tracing_scorecard/`.
