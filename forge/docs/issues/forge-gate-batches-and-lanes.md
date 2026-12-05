---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 6: batches and lanes"
order: 10
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md), phase 6. Not to be built until the gate's own numbers ([forge-gate-measures-itself](forge-gate-measures-itself.md)) show ready changes waiting more than 10 minutes at the median for a week, or more than half of changes needing a fresh run. Then, in order: lanes (held changes that overlap nothing in common get fresh runs at the same time), batches (several held changes in one fresh run, each still landing as its own commit, a red batch split in half until the culprit is alone), and a window that grows and shrinks with success. Check the trigger monthly and note the result here.

Done when the trigger has fired and the first of the three is live, or this issue is closed because the numbers never asked for it.
