---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 96
added: 2026-12-23
---

In the ideal letters (lettering version v2, tracing/ideal-letters/), the `curves` check passes a v drawn for an r, and an r drawn for a v ([scorecard](../docs/tracing-scorecard.md), row "as another letter"). They are the only settled cases it gets wrong on any set. Both are one stroke down, then up to the right, and the ideal r's arm is close enough to the v's that the farthest point is 17.1 units off, inside the 18-unit leash; the traced and rigid sets need 19.7 or more. This needs the domain experts, because each fix is theirs to choose: a new lettering version whose r keeps its stem upright for longer or ends its arm lower (`tracing/README.md`, "Adding a lettering version"; a version they have seen never changes), or a shorter leash set from their labelled tracings (HUM task label-blue-eel-tracings). A leash of 17 would just catch these two, but it also failed a few tracings with a 5-unit wobble that should pass (A, X, C and l on the traced set). Then drop the exception for v2 in the_curves_check_gets_every_settled_case_right (tracing/src/tracing_scorecard/mod.rs).
