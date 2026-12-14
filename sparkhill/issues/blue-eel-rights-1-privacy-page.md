---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 20
added: 2026-12-13
---

Blue Eel has no privacy page yet. Add one, prerendered at build time on Blue Eel's own origin (no forge links), that renders `docs/privacy/learner-notice.toml` item by item, as the management app's My learners page does from the Worker's `notice_items`, with decision 0005's `WHAT_IS_SHARED` list, and link it from the menu and the learner-session screen ([learner_session.rs](../blue_eel/src/learner_session.rs)). In the same change, the expert agreement in the management app states experts are 18 or over, in plain draft wording now, replaced by the lawyer review's wording (HUM-EQXE, pending, not blocking: Jim, 2026-12-14) when it answers.
