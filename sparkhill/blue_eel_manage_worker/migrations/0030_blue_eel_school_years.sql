-- A class belongs to a school year, as its teacher types it, and has no end
-- date: nothing deletes a class but a teacher (Jim, 2026-12-27,
-- ../../docs/decisions/0006-guardian-learner-expert-rights.md item 10).
--
-- The two dates held are dropped, and come back holding 9999-12-31 for every
-- class only so that the Worker live before this one keeps working, and never
-- deletes one, until it is replaced. A later migration drops them for good
-- (../../issues/blue-eel-classes-drop-the-end-dates.md).
ALTER TABLE blue_eel_classes ADD COLUMN school_year TEXT NOT NULL DEFAULT '';
ALTER TABLE blue_eel_classes DROP COLUMN ends_at;
ALTER TABLE blue_eel_classes DROP COLUMN delete_at;
ALTER TABLE blue_eel_classes ADD COLUMN ends_at INTEGER NOT NULL DEFAULT 253402214400;
ALTER TABLE blue_eel_classes ADD COLUMN delete_at INTEGER NOT NULL DEFAULT 253402214400;
