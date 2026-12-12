---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

AR-12 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). Agent threads act on each other's unreviewed output: later threads run scripts kept in `/mnt/project-files` (the audit walk tools), the daily harvest applies every inbox `findings.patch` with `git am` whatever paths it touches (`.agents/skills/run-an-actor/SKILL.md`), and any thread writes memory every thread reads. One misled thread can so steer the rest. Make the harvest refuse a patch that touches anything but `issues/` files and audit reports (a `chores` check, AUD rule), move reusable scripts into the repo where review covers them, and have `chores memory check` flag a memory that gives an instruction rather than a fact. $0.
