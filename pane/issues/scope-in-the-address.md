---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Projects first / Phase 2: narrow what is left"
order: 60
added: 2026-12-26
---

Carry the filter in the address (`?plane=product&project=bear_down`) so a link can open pane already narrowed ([pane decision 0007](../docs/decisions/0007-projects-first.md), "Options"). The browser keeps it in `localStorage` (`pane.scope.v1`) today. An address with the fields wins over the stored choice and doesn't overwrite it; every `Link` in pane keeps them. Do it once Jim wants to send a narrowed view to someone, or an agent wants to link one from chat.
