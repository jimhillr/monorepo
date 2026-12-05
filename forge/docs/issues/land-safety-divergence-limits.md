---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Land safety
order: 10
added: 2026-11-30
---

The gate coordinator lands a change without rebasing its branch (forge plan 2026-11-two-forges-no-primary.md, phase 3), so its CI ran on an older main. Jim, 2026-11-30: "can we put in the long term roadmap some additional controls to try and make this safer. Maybe some heuristics around how long the branch has been deviated from main, or what files are changed compared to main, etc..."

Add limits on how far a change's base may lag main before it lands as is: commits behind, and hours since its base commit. Store the limits in one place (standards/reviewers.toml or a forge config), with defaults to tune from data. A change past a limit doesn't land until it gets a fresh CI run on main plus its patch (see land-safety-fresh-ci).

Done when the coordinator computes both numbers for every ready change, shows them in GET /v1/coordinator, and holds a change over its limit.
