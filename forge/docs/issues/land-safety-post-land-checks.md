---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Land safety
order: 40
added: 2026-11-30
---

Jim, 2026-11-30: "can we put in the long term roadmap some additional controls to try and make this safer. Maybe some heuristics around how long the branch has been deviated from main, or what files are changed compared to main, etc..."

Watch main after each landing: run the changed projects' CI on the new main commit, and if it fails, stop the coordinator (stopped, which only a person clears) and open a FIX issue naming the landing commit, so a bad combination never piles up more landings. Also record, per landing, how far it had diverged and whether it overlapped, so the limits in land-safety-divergence-limits can be tuned from real failures.

Done when a red main after a landing stops further landings within one coordinator run and says why.
