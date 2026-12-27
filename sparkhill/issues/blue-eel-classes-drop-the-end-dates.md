---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-27
---

Drop `ends_at` and `delete_at` from `blue_eel_classes`, and `warned_at` from `blue_eel_adult_seen`, in a new migration. [Migration 0030](../blue_eel_manage_worker/migrations/0030_blue_eel_school_years.sql) keeps the first two, holding the same far-off day for every class, and [0031](../blue_eel_manage_worker/migrations/0031_blue_eel_no_inactivity_warning.sql) the third, as 0 for everyone, only so the Worker that was live before them went on working while the new one deployed. No code reads or writes them. Do it once the Worker with both has been live for a few days, and delete `the_migration_leaves_the_worker_before_it_working` in [`src/schools/tests.rs`](../blue_eel_manage_worker/src/schools/tests.rs) and the `left_over` columns in `src/closing/tests.rs` with it.
