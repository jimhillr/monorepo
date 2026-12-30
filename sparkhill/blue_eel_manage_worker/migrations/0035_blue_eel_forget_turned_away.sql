-- Blue Eel keeps nothing about someone who said they are under 18
-- (../../docs/decisions/0006-guardian-learner-expert-rights.md item 2,
-- amended 2026-12-30): they are turned away, and that is all. This deletes
-- what it kept about them until now, for good: the row that blocked their
-- account and the history line that says so. It changes nothing when there
-- are none. An adult's rows stay, the lines of one unblocked by 0029
-- included.
--
-- An account it unblocks holds no role, and is asked the year again before
-- it gets one.
DELETE FROM blue_eel_adults WHERE blocked = 1;
-- The history refuses deletes for three years, so its trigger steps aside
-- for this one and comes back as it was (0004).
DROP TRIGGER IF EXISTS blue_eel_learner_history_no_delete;
DELETE FROM blue_eel_learner_history
WHERE event = 'adult_blocked' AND actor NOT IN (SELECT sub FROM blue_eel_adults);
CREATE TRIGGER IF NOT EXISTS blue_eel_learner_history_no_delete
BEFORE DELETE ON blue_eel_learner_history
WHEN OLD.at > CAST(strftime('%s', 'now') AS INTEGER) - 94608000
BEGIN SELECT RAISE(ABORT, 'learner history is kept for three years'); END;
