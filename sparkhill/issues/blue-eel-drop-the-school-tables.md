---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-30
---

Drop the six empty tables Blue Eel's schools used (`blue_eel_schools`, `blue_eel_school_educators`, `blue_eel_school_learners`, `blue_eel_classes`, `blue_eel_class_letters` and `blue_eel_class_picture_codes`), in a new migration. [Migration 0032](../blue_eel_manage_worker/migrations/0032_blue_eel_one_to_one.sql) emptied the tables, and kept them only so the Worker that was live before went on working while the new one deployed. No code reads or writes them. Do it once the Worker with 0032 has been live for a few days.
