---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Run CI once"
order: 40
added: 2026-12-20
---

Moved-main rule ([plan](../docs/plans/2026-12-run-ci-once.md) phase 4). A result for the head holds for a project only when main's changes since the result's base don't affect that project (`affected.sh` logic); otherwise the gate asks for a result on the landing tree from `git merge-tree --write-tree`. Done when a change whose base is behind main on an affected project gets a landing-tree run before it lands. The audit is part of this: Pull Request CI runs it on the branch merged with `main` as of that run, and nothing runs it again on the landing tree, so two changes that each passed can still break a repo-wide rule together (such as both claiming one Worker, NAM-203) until the next PR's CI shows it.
