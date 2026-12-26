---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Pushing a stack of pull requests (Blue Eel PRs 1301 to 1314 on 2026-12-08) starts about 120 CI jobs at once: each PR runs every project it or the PRs below it touch, and a merge of main into the stack also touches projects that use a changed shared crate (auth_sdk/token_check pulled in cahokia and cookbook). GitHub runs only 20 jobs at a time on a free account, so the lowest PR, the one Jim approves next, waits behind the rest (35 runs in progress and 14 queued at 16:35 UTC). Options: run full CI only on the lowest PR of a stack whose branches are drafts, and on the rest when they become ready; or give each job a priority by PR number. Decide in a forge decision, with its cost at scale.
