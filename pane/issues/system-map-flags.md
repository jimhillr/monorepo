---
kind: todo
priority: priority
tags: [agent-generated]
epic: "System map / Phase 3: target and flags"
order: 60
added: 2026-12-23
---

Add **Flag this** to a part's and an arrow's details on the System page ([pane decision 0005](../docs/decisions/0005-system-map.md), "Flags"): it takes a note and builds a finished issue file (front matter, the part, the view's link, the note) to copy into the project chat, the way the [Priorities page](../web/src/priorities.rs) copies its request. Escape the note so it can't change the front matter. When [`/api/edits`](api-edits-route-pane-worker-inserts.md) exists, file it directly. Needs [the page](system-map-page.md).
