-- There are no schools and no classes (Jim, 2026-12-30,
-- ../../docs/decisions/0006-guardian-learner-expert-rights.md item 10): a
-- guardian shares one learner with one educator, and each educator sets a
-- program of their own for that learner.
--
-- 1. Everything the school pages kept goes (Jim, 2026-12-30: "Yes, delete it
--    all"): a learner a teacher typed in whom no guardian claimed, with every
--    row about them; every school, class and place in one; the class's
--    progress and picture codes; the codes teachers made; and who had the
--    school_accounts flag. A learner a guardian claimed stays with them. The
--    history says each, so restore/replay-deletes.sql deletes them again.
--
-- The six empty tables stay only so that the Worker live before this one
-- keeps working until it is replaced. A later migration drops them
-- (../../issues/blue-eel-drop-the-school-tables.md).
INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
SELECT 'schools-gone-' || l.learner_id, CAST(strftime('%s', 'now') AS INTEGER), l.learner_id, '',
  'learner_deleted', ''
FROM blue_eel_learners l
WHERE l.learner_id IN (SELECT learner_id FROM blue_eel_school_learners)
  AND l.learner_id NOT IN (SELECT learner_id FROM blue_eel_guardians)
  AND l.created_by NOT LIKE 'sample|%';
INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
SELECT 'schools-left-' || l.learner_id, CAST(strftime('%s', 'now') AS INTEGER), l.learner_id, '',
  'school_link_ended', ''
FROM blue_eel_learners l
WHERE l.learner_id IN (SELECT learner_id FROM blue_eel_school_learners)
  AND l.learner_id IN (SELECT learner_id FROM blue_eel_guardians)
  AND l.created_by NOT LIKE 'sample|%';
DELETE FROM blue_eel_learner_programs WHERE learner_id IN (SELECT learner_id FROM blue_eel_school_learners)
  AND learner_id NOT IN (SELECT learner_id FROM blue_eel_guardians);
DELETE FROM blue_eel_mail_outbox WHERE learner_id IN (SELECT learner_id FROM blue_eel_school_learners)
  AND learner_id NOT IN (SELECT learner_id FROM blue_eel_guardians);
DELETE FROM blue_eel_learners WHERE learner_id IN (SELECT learner_id FROM blue_eel_school_learners)
  AND learner_id NOT IN (SELECT learner_id FROM blue_eel_guardians);
DELETE FROM blue_eel_learner_codes WHERE kind IN ('claim', 'educator');
DELETE FROM blue_eel_class_letters;
DELETE FROM blue_eel_class_picture_codes;
DELETE FROM blue_eel_school_learners;
DELETE FROM blue_eel_classes;
DELETE FROM blue_eel_school_educators;
DELETE FROM blue_eel_schools;
DELETE FROM blue_eel_flag_states WHERE flag = 'school_accounts';
DELETE FROM blue_eel_flag_users WHERE flag = 'school_accounts';
DELETE FROM blue_eel_parked_access WHERE row ->> 'flag' = 'school_accounts';

-- 2. The program each educator set for a learner shared with them, kept by
--    the share and deleted with it, so two educators of one learner never
--    overwrite each other's. blue_eel_learner_programs stays for the one the
--    learner's guardians set.
CREATE TABLE IF NOT EXISTS blue_eel_grant_programs (
  grant_id TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  grantee_sub TEXT NOT NULL,
  guardian_sub TEXT NOT NULL,
  program_id TEXT NOT NULL,
  set_at INTEGER NOT NULL,
  PRIMARY KEY (grant_id)
);
CREATE INDEX IF NOT EXISTS blue_eel_grant_programs_by_program ON blue_eel_grant_programs (program_id);
CREATE INDEX IF NOT EXISTS blue_eel_grant_programs_by_learner ON blue_eel_grant_programs (learner_id);
-- Which rows are a persona's (auth_sdk decision 0007 item 6).
ALTER TABLE blue_eel_grant_programs ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;
INSERT OR IGNORE INTO blue_eel_grant_programs
  (grant_id, learner_id, grantee_sub, guardian_sub, program_id, set_at)
SELECT g.grant_id, p.learner_id, p.set_by, g.approved_by, p.program_id, p.set_at
FROM blue_eel_learner_programs p
JOIN blue_eel_access_grants g ON g.learner_id = p.learner_id AND g.grantee_sub = p.set_by
WHERE g.kind = 'educator' AND p.set_by NOT LIKE 'sample|%'
  AND NOT EXISTS (SELECT 1 FROM blue_eel_guardians w WHERE w.learner_id = p.learner_id AND w.guardian_sub = p.set_by);
DELETE FROM blue_eel_learner_programs WHERE NOT EXISTS (
  SELECT 1 FROM blue_eel_guardians w
  WHERE w.learner_id = blue_eel_learner_programs.learner_id
    AND w.guardian_sub = blue_eel_learner_programs.set_by
);
