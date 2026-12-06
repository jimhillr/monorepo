---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 70
added: 2026-12-05
---

Let a domain expert save a tracing with a label, and score the checks against those ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 5). The `compare` mode it builds on is in `webapp/src/modes.rs` and the compare panel in `webapp/src/components/practice.rs`. (1) Record a time with each point of a stroke. (2) In `compare` mode, a 'Save this tracing' button with 'right' or 'wrong' and a reason (order, direction, shape, size, lines, other) that downloads one JSON file to the device: letter or word, technique, guide lines, strokes with times, label, app version. No name, no Student, no device id, and no request to any site. (3) `webapp/tracings/` holds the committed files as JSON Lines, one file per batch, with a README on the format and on whose tracings may be added (the plan's question 2: adults only until a decision record covers children's). (4) The scorecard reads them and reports agreement with the labels per check, per letter and per reason, and how many tracings stand behind each figure. (5) Write the human task with `chores new-human-task` and its runbook: the experts try `compare` mode on a tablet, save about 10 tracings a letter including deliberate mistakes, and hand the files to Jim.
