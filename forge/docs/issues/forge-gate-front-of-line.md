---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 2: approve once, see the line"
order: 20
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md) ("Front of the line"), Jim's queued ask: move a PR to the front of the gate's line, controlled by Jim. A change carrying the `merge-next` label is read on every poll and sorted ahead of every waiting change once it is ready; earliest label first. It never skips approval, checks or the gate's rules, and never interrupts a landing that has started. The label counts only when the forge's label events show it was added by a human who holds a reviewer role in `standards/reviewers.toml`; a label from anyone else is ignored with one comment. The landing commit gets a `Gate-priority:` trailer, fixed when the change becomes ready so both forges get the same bytes. Which control (label now, pane button later) is question 1 in the roadmap; build the label unless Jim says otherwise.

Done when, in tests and on a sandbox, Jim's labelled change lands ahead of five waiting ones and an agent's label is refused.
