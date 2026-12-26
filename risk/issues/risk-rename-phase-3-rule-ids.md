---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Risk rename / Phase 3: THR rule IDs become RSK"
order: 30
added: 2026-12-12
---

Rename the THR-xxx rule IDs (134 mentions in 33 files on 2026-12-12: `standards/docs/security.md`, the risk model crate's `rules.rs`, findings, issue files, decisions) to RSK-xxx with the same numbers, and keep a short table of old to new IDs in `security.md` so links and older PRs still resolve. Check first that no other rule set uses RSK (`git grep 'RSK-[0-9]'`). Needs phase 1.
