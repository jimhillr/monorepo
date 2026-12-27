-- No account is deleted for not signing in any more (Jim, 2026-12-27,
-- ../../docs/decisions/0006-guardian-learner-expert-rights.md item 8), so
-- when a warning was sent is not kept.
--
-- The column comes back as 0 for everyone only so that the Worker live
-- before this one keeps working until it is replaced: 0 is "not warned",
-- and it deletes nobody it hasn't warned. A later migration drops it for
-- good (../../issues/blue-eel-classes-drop-the-end-dates.md).
ALTER TABLE blue_eel_adult_seen DROP COLUMN warned_at;
ALTER TABLE blue_eel_adult_seen ADD COLUMN warned_at INTEGER NOT NULL DEFAULT 0;
