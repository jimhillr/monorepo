---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel accounts and roles"
added: 2026-12-23
---

Let a school name more than one educator (`school#educator` in [`../authz/schema.zed`](../authz/schema.zed)). Today only the educator who added a school and agreed its terms acts for it ([`schools.rs`](../blue_eel_manage_worker/src/schools.rs)); when they delete their account the school ends and its unclaimed learners are deleted. Add an invite code an educator of the school makes for another teacher (who confirms they teach there and agrees the school notice), leaving a school without ending it, and the history rows for both. `delete_for_educator` already keeps a school that has another educator.
