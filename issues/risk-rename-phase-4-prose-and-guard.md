---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Risk rename / Phase 4: prose sweep and a guard"
order: 40
added: 2026-12-12
---

Reword what still says threat in prose (about 530 mentions in 200 Markdown files on 2026-12-12): "threat model" becomes "risk model", "threat check" becomes "risk check", and so on, leaving quotes of Jim and outside names (STRIDE, OWASP) as they are. Then add an audit check (a `chores` command run by the audit) that fails a new `threat` in a file name, identifier, label or workflow name, with an allow list for quotes, so the word doesn't come back. Done when `git grep -i threat` finds only quotes, outside names and the allow list. Needs phases 1 to 3.
