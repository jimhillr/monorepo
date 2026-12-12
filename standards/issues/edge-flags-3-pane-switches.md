---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Edge flags / Phase 3: flip flags in pane"
order: 30
added: 2026-12-12
---

Add a page to pane, behind its Access sign-in, that lists each site's edge flags (key, description, state) and lets Jim set off, preview or on, writing the site's KV namespace and appending the change (who, when, before, after, why) to one file per site on a `flags` data branch, the way `claims` works ([decision 0018 amendment](../docs/decisions/0018-feature-flags.md#amendment-edge-flags-for-unreleased-features-on-our-sites-jim-2026-12-12) item 4). Add the IaC for pane's KV bindings, a weekly check that each KV value matches the last history line, and the pane user guide section. Until this lands, a flag's state is set by the deploy from its code default. Needs phase 1 first.
