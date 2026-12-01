---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Land safety
order: 20
added: 2026-11-30
---

Jim, 2026-11-30: "can we put in the long term roadmap some additional controls to try and make this safer. Maybe some heuristics around how long the branch has been deviated from main, or what files are changed compared to main, etc..."

When main has moved since a change's base, compare the files the change touches with the files main changed since that base, and treat any overlap (same file, or the same project folder for build files such as Cargo.toml, Cargo.lock and mise.toml) as a reason for a fresh CI run before it lands. The fail-closed start is decide::main_untouched on branch forge-merger-reuse-checks (closed MR !101). Reads must fit Workers Free (one compare call per ready change).

Done when the coordinator records the overlap for each ready change and holds overlapping ones for a fresh run (land-safety-fresh-ci).
