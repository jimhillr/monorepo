-- Decision 0005's device-keyed sharing is retired: guardian-approved
-- grants (sparkhill decision 0006 items 4 and 5, rights phase 3) replace
-- it, and nothing about a learner is keyed to a device any more. These
-- tables were empty: LEARNER_SHARING was never on.
DROP TRIGGER IF EXISTS blue_eel_learner_grant_history_no_update;
DROP TRIGGER IF EXISTS blue_eel_learner_grant_history_no_delete;
DROP TABLE IF EXISTS blue_eel_learner_grant_history;
DROP TABLE IF EXISTS blue_eel_learner_tracings;
DROP TABLE IF EXISTS blue_eel_learner_letters;
DROP TABLE IF EXISTS blue_eel_learner_grants;
