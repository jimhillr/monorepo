---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 110
added: 2026-12-24
---

Distribute, part 1 of [deploy decision 0004](../../deploy/docs/decisions/0004-deploy-deliver-distribute.md), item 15, once Jim has accepted it. Give every `[[flag]]` in `authz/flags.toml` a `kind` (`release`, `experiment`, `kill-switch`, `mode`) and give `release` and `experiment` flags a `remove_by` date. `chores personas` (a new PER rule) fails a flag with no kind, a temporary flag with no date, and one past its date. Existing flags get their kind in the same PR. The Flags page shows kind and date. Done when the audit fails a release flag whose date has passed.
