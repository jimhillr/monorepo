-- No devices in Blue Eel's access model (sparkhill decision 0006 item 4,
-- Jim, 2026-12-13): a learner practices on a tablet only while one of
-- their guardians is signed in there. The pairing tables were empty:
-- GUARDIAN_SIGN_UP was never on.
DROP TABLE IF EXISTS blue_eel_learner_devices;
DELETE FROM blue_eel_learner_codes WHERE kind = 'pair';
ALTER TABLE blue_eel_learner_codes DROP COLUMN device_name;
