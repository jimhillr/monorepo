---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel accounts and roles"
order: 31
added: 2026-12-23
---

Build Blue Eel's pages for schools (rights phase 6, second half). The API Worker's `/api/schools` is built behind the `school_accounts` flag ([`schools.rs`](../blue_eel_manage_worker/src/schools.rs), [README](../blue_eel_manage_worker/README.md), wire example [`tests/schools-wire.json`](../blue_eel_manage_worker/tests/schools-wire.json)); nothing in Blue Eel calls it yet. In My class (`blue_eel/src/components/my_class.rs`), for an educator whose `/v1/flags` has `school_accounts` on: add a school after reading the school notice's terms and ticking them (the page's `terms` and `notice`), agree again when the notice changed (a 409), add classes with their end day, add learners (nickname and picture, as the guardian's Add a learner), print or copy the `[home]` list to send home ([decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md) item 11), make a claim code shown once with its link and QR code (as the grant code card), remove a learner (say plainly that an unclaimed learner is deleted) and end a school. Let a teacher invite another teacher at the school with a code shown once (`invite_educator`, the page's `invite`), join a school with such a code after reading and ticking the terms (`join_school`), see how many teachers act for each school (`educators`) and leave one (`leave_school`; the only teacher ends it instead). Keep a copy of `schools/wire.rs` in Blue Eel held equal by a test reading `tests/schools-wire.json`. The `/join` page already accepts a claim code (`school_learner`). Add the school section to the user guide and the privacy page (it renders `school-notice.toml`'s `[home]`), e2e for the educator and the claiming guardian, axe, and before and after screenshots.
