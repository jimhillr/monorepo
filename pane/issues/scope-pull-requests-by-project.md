---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Projects first / Phase 2: narrow what is left"
order: 10
added: 2026-12-26
---

Narrow **Approve** and **Acknowledge** to the projects the filter bar shows ([pane decision 0007](../docs/decisions/0007-projects-first.md), item 8). A pull request doesn't say which projects it changes, so both pages show all of them with a note. Read each pull request's changed top-level folders once (the gate already reads them to pick its reviewers; pane's Worker can cache them beside the queue), keep them on the queue item and the merged row, and drop a row whose folders are all outside the scope. A pull request that touches root files counts as Repo-wide. Then delete the two `NotNarrowed` notes.
