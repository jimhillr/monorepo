---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Land safety
order: 10
added: 2026-11-30
---

The gate coordinator lands a change without rebasing its branch (forge plan 2026-11-two-forges-no-primary.md, phase 3), so its CI ran on an older main. Jim, 2026-11-30: "can we put in the long term roadmap some additional controls to try and make this safer. Maybe some heuristics around how long the branch has been deviated from main, or what files are changed compared to main, etc..."

Record how far each change's base lags main when it lands: commits behind, and hours since its base commit. No limit holds a change ([forge decision 0023](../decisions/0023-fix-main-fast-not-more-checks.md), Jim, 2026-12-30); the numbers show whether old bases are what breaks main.

Done when the coordinator computes both numbers for every ready change, and shows them in GET /v1/coordinator.
