---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

When a teacher removes a learner from a class, or ends the class's school, remove that learner's practice from the classroom tablet too. A class's learner practices under `@<id>` in the browser's `localStorage`, as a guardian's does, and the teacher's **Remove** and **End school** on My class (`../blue_eel/src/schools.rs`) call only the Worker. Deleting a guardian's learner already clears them with `forget::deleted_js` (`../blue_eel/src/forget.rs`), and a guardian has **Clear from this tablet** on Data; a teacher has neither. A learner a guardian claimed stays with that guardian, whose own tablet must keep their practice. Done when: removing an unclaimed learner, or ending the school, clears those learners from the tablet in use; a teacher can clear one learner from the tablet without removing them; and "For teachers: My class" in the [user guide](../docs/user/blue-eel.md) says so, and that another tablet keeps its copy.
