---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 7: first language"
order: 70
added: 2026-12-08
---

Ship the first real language once Jim has answered open questions 1 and 2 in [decision 0002](../docs/decisions/0002-internationalization.md) (which language for which product, and where reviewers come from). Then write the human task and runbook to engage the reviewer (with `chores new-human-task`; a paid reviewer is a new vendor and money and needs Jim's sign-off), draft with the `translate` skill, get every message and page reviewed, and add the locale to the app's `docs/i18n.toml` `shipped` list in a PR Jim approves. Needs phases 1 to 6.
