-- A family account nobody opens for three years is deleted, after an email
-- that really went out (Jim, 2026-12-30: "Delete after 3 unopened years",
-- ../../docs/decisions/0006-guardian-learner-expert-rights.md item 8).
--
-- opened_at is when somebody last opened it. For everybody here now the
-- three years start when this runs, whenever they last signed in, so nobody
-- is deleted for a time before the rule. It is apart from seen_at, which
-- stays the day they really signed in.
--
-- The Worker live before this one writes seen_at and not opened_at until it
-- is replaced; the sweep goes by the later of the two.
ALTER TABLE blue_eel_adult_seen ADD COLUMN opened_at INTEGER NOT NULL DEFAULT 0;
UPDATE blue_eel_adult_seen SET opened_at = CAST(strftime('%s', 'now') AS INTEGER), warned_at = 0;
-- An adult whose sign-in was never kept gets a row, so the rule reaches
-- them. With no email they can't be warned, so nothing is deleted until
-- they sign in again.
INSERT OR IGNORE INTO blue_eel_adult_seen (sub, email, seen_at, opened_at, warned_at)
SELECT sub, '', confirmed_at, CAST(strftime('%s', 'now') AS INTEGER), 0
FROM blue_eel_adults
WHERE guardian = 1 AND blocked = 0 AND sub NOT LIKE 'sample|%' AND deleted_at IS NULL;
