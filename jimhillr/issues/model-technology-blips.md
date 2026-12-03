---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Dev-plane data model / Phase 4: technology"
order: 40
added: 2026-11-29
---

Add a `Technology` newtype for tech radar blips, loaded from `standards/radar/radar.json`, once the technology facet (decision 0037) is on main, and a `Facets` struct (plane, kind, domains, technologies) per project read from `docs/project.toml`. Fail on `tier =` (read it with `Plane::from_legacy` and say to rename). Why: [decision 0001](../docs/decisions/0001-dev-plane-data-model.md) point 3.
