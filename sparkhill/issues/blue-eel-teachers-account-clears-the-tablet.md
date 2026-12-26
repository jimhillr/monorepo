---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-26
---

When a school's only teacher deletes their account, or only their Blue Eel data, remove the class's learners that deletes from the tablet in use too. The API Worker then ends the school (`delete_for_educator` in [schools.rs](../blue_eel_manage_worker/src/schools.rs)) and deletes every learner no guardian claimed, but [your_account.rs](../blue_eel/src/components/your_account.rs) clears only the learners the account is a guardian of, so the class's practice stays on the classroom tablet under IDs nobody can list any more. **End** and **Take out** on My class already clear them (`schools::deletes` in [schools.rs](../blue_eel/src/schools.rs)). Done when: both ways to delete clear the unclaimed learners of each school the teacher is the only teacher of, keep a claimed one's practice and any school with another teacher, the words before deleting say so, and [clear-tablet.spec.ts](../blue_eel/e2e/clear-tablet.spec.ts) checks it. Mind SPRK-013: the page is in the learner's main file, so read only the IDs, as `has_learner` does.
