---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

`sparkhill/blue_eel/e2e/zz-shots.spec.ts` landed on main with PR 1849 (the expert's first run): it is a throwaway script that took that PR's screenshots, not a test, yet Playwright picks it up with every other spec. Delete it, or, if screenshots of mocked pages are worth keeping, move it under `chores screenshots` and out of `e2e/`.
