---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`FamilyTreeError`'s messages start with a capital ('Person with id ... already exists in the family tree', 'Invalid relationship: ...'), against QUAL-303 (C-GOOD-ERR: lowercase, no trailing punctuation), and `InvalidRelationship(String)` carries a pre-written sentence instead of the ids involved ([audit](../../../standards/docs/audits/2026-11-29-quality-pattern-drift.md)). Lowercase the messages, give `InvalidRelationship` the two person ids and the relationship as fields, and consider `thiserror`, which `cahokia/ui` already uses. Check `cahokia/ui` and `web` for any UI text built from these messages and word it for users there.
