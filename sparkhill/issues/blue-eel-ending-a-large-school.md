---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-27
---

End a large school in steps instead of one batch. `EndSchool`, and a school's only teacher deleting their account, write every learner's deletes at once ([`schools.rs`](../blue_eel_manage_worker/src/schools.rs), `end_school`), and each learner no guardian claimed takes several statements, so a school of a few full classes passes D1's 1,000 queries a request and the delete is refused whole. Deleting a school year already goes a class at a time (`delete_class`); the page can delete each class that way and then end the school, and the account delete needs its own answer. Done when: a test ends a school of 20 classes of 40 learners. Do it before `school_accounts` goes on for everyone.
