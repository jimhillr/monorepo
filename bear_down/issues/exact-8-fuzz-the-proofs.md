---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Exact clinching
order: 80
blocked_by: [bear_down/issues/exact-4-which-games-matter-and-how.md]
added: 2026-12-26
---

Jim, 2026-12-26: "once we are really confident in our proof we can run some monte Carlos with fuzzing to try and see if we ever find a scenario that our math is not handling properly." The fuzzing rows of point 6 of [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md), under the [fuzzing standard](../../standards/docs/fuzzing.md). Make random schedules (any who-plays-whom that gives every team the same number of games), weeks, results, ties and scores, steered toward rare tiebreakers: three and four teams level, ties that reach strength of victory, strength of schedule or points. Run each through the whole method and compare every claim with the standings code on random and, where few games are left, on all finishes. So the judge is checked too, write a second, plain copy of the tiebreakers from the NFL's text, kept only in the tests, and feed both copies the same seasons; they must also both match the real seeds of every season since 2002. Any mismatch is saved as a permanent test with its season inline (FUZZ-005). Run it weekly from the repo and report the seasons tried and the mismatches found.
