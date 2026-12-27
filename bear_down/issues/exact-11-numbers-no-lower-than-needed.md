---
kind: todo
priority: priority
tags: [agent-generated]
epic: Exact clinching
order: 26
added: 2026-12-27
---

Point 7 of [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md) publishes a set of magic numbers only when each is tight: one lower and some finish misses the goal. [clinch_truth](../clinch_truth/README.md) checks that against every finish of a last week. After the search began lowering each number in turn (exact-9), one is still right and higher than it needs to be for no reason we know: before the last week of 2014 the Panthers' division asked for 1 against the Falcons and 1 against the Saints, and 0 against the Saints was enough (`last-week 2014`, the "missed" line). Find out why the proof for 0 fails and mend it in `bear_down/clinch`. Then keep the finish that shows each number can't go lower as a certificate and check it in `check.rs`, and make a "missed" line a failure in `run.rs`.
