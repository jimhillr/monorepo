---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Event hub
order: 35
added: 2026-12-23
---

When Jim's `merge-next` label lands an upper change with the open changes below it ([stacks](../merger/README.md#the-gate-coordinator-dry-run)), one commit on `main` lands several changes, but the [event hub](../merger/README.md#telling-the-event-hub) is told only of the upper one: a landing's event ID is its commit, so there can be one. The gate still closes the lower ones with a note. Give `Landed` in the [envelope crate](../../operate/events/envelope/src/event.rs) a short list of the other branches that landed with it, filled from the record's `carried` heads, so a listener can withdraw an ask about them too. $0.
