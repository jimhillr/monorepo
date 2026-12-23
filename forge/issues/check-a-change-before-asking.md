---
kind: todo
priority: priority
tags: [agent-generated]
epic: Event hub
order: 10
added: 2026-12-23
---

Phase 1 of [operate decision 0004](../../operate/docs/decisions/0004-event-hub.md). Jim, 2026-12-23: "I am pretty annoyed at how many PRs you are linking me that are already merged or approved." Add `chores creds change ask <branch>`: it reads the change through the relay (`GET /changes/<branch>` and its reviews) and exits 1, saying why, when the change is already approved on its head commit, landed, closed, in draft or not green, so no ask about it goes to Jim. Add the rule to [forge/AGENTS.md](../AGENTS.md) that every thread and the coordinating agent run it right before any ask about a change, and name it in the `open-pull-request` skill. $0.
