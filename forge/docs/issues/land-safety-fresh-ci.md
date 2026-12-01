---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Land safety
order: 30
added: 2026-11-30
---

Jim, 2026-11-30: "can we put in the long term roadmap some additional controls to try and make this safer. Maybe some heuristics around how long the branch has been deviated from main, or what files are changed compared to main, etc..."

When a divergence limit or a file overlap trips (land-safety-divergence-limits, land-safety-file-overlap), test exactly what will land: have the gate job build the landing commit (main plus the squashed patch, as chores land does) on a gate branch, run the changed projects' CI on it in GitHub Actions, and land that same commit only when it is green. Its SHA is then the one both forges get, so the tested commit and the landed one are identical.

Done when a held change gets its fresh run without anyone pushing to its branch, and lands only on green.
