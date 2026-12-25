---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 28
added: 2026-12-24
---

Phase 2 of [deploy decision 0005](../docs/decisions/0005-safe-to-deliver.md), item 6 (`upgrade`). Depends on [evals aimed at a candidate](three-d-27-evals-aim-at-a-candidate.md) and [apps carrying the previous version's files](three-d-22-apps-carry-previous-files.md). Add a shared browser check every app runs before delivery: load the page from `p1`, switch the browser's later requests to the candidate by override, then use the page (open each place, load each late part, make one API call); and the reverse, candidate first then `p1`, which is what a shift back does to an open tab. It is the rollout trial's 31-of-50 break written as a check. Done when the check fails on a build without the previous version's files and passes with them, for Blue Eel and Bear Down.
