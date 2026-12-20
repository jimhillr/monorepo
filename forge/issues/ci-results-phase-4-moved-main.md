---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 40
added: 2026-12-20
---

Moved-main rule ([plan](../docs/plans/2026-12-run-ci-once.md) phase 4). A result for the head holds for a project only when main's changes since the result's base don't affect that project (`affected.sh` logic); otherwise the gate asks for a result on the landing tree from `git merge-tree --write-tree`. Done when a change whose base is behind main on an affected project gets a landing-tree run before it lands.
