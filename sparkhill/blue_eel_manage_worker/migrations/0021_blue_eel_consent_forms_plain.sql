-- Signed consent forms are kept as uploaded, like the rest of Blue Eel's
-- data, with the version of the wording they were signed under (secrets
-- decision 0005 items 2 and 6), instead of sealed to a key whose loss
-- would lose them. The sealed columns go, so this stops, changing nothing,
-- if any sealed form is kept: open and carry it over first
-- (LEARNER_SHARING was never on, so none should be). It alters the table
-- in place, so a column another migration adds stays.
DROP TABLE IF EXISTS blue_eel_no_sealed_forms;
CREATE TABLE blue_eel_no_sealed_forms (sealed INTEGER NOT NULL CHECK (sealed = 0));
INSERT INTO blue_eel_no_sealed_forms SELECT COUNT(*) FROM blue_eel_consent_forms;
DROP TABLE blue_eel_no_sealed_forms;
ALTER TABLE blue_eel_consent_forms DROP COLUMN sealed_key;
ALTER TABLE blue_eel_consent_forms DROP COLUMN sealed_form;
ALTER TABLE blue_eel_consent_forms ADD COLUMN wording INTEGER NOT NULL DEFAULT 0;
ALTER TABLE blue_eel_consent_forms ADD COLUMN form TEXT NOT NULL DEFAULT '';
