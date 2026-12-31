-- The experts' logs end after three years, as the learner history does
-- (0004): the daily sweep (src/retention.rs) deletes older rows, so no
-- account ID stays for ever. The Worker before this one never deletes a
-- row, so it works with these triggers too.
-- The `blue_eel` tenant's access history may end after three years, from
-- auth_sdk_authz::access::Sql::end_migration.
CREATE TABLE IF NOT EXISTS blue_eel_history_starts (
  log TEXT NOT NULL,
  id INTEGER NOT NULL,
  hash TEXT NOT NULL,
  PRIMARY KEY (log)
);
DROP TRIGGER IF EXISTS blue_eel_access_history_no_delete;
CREATE TRIGGER blue_eel_access_history_no_delete
BEFORE DELETE ON blue_eel_access_history
WHEN OLD.at > CAST(strftime('%s', 'now') AS INTEGER) - 94608000
  OR NOT EXISTS (SELECT 1 FROM blue_eel_history_starts WHERE log = 'access' AND id >= OLD.id)
BEGIN SELECT RAISE(ABORT, 'access history is kept for three years'); END;
-- The `blue_eel` tenant's flags history may end after three years, from
-- auth_sdk_authz::flags::sql::Sql::end_migration.
CREATE TABLE IF NOT EXISTS blue_eel_history_starts (
  log TEXT NOT NULL,
  id INTEGER NOT NULL,
  hash TEXT NOT NULL,
  PRIMARY KEY (log)
);
DROP TRIGGER IF EXISTS blue_eel_flag_history_no_delete;
CREATE TRIGGER blue_eel_flag_history_no_delete
BEFORE DELETE ON blue_eel_flag_history
WHEN OLD.at > CAST(strftime('%s', 'now') AS INTEGER) - 94608000
  OR NOT EXISTS (SELECT 1 FROM blue_eel_history_starts WHERE log = 'flags' AND id >= OLD.id)
BEGIN SELECT RAISE(ABORT, 'flag history is kept for three years'); END;
-- The notes' and tracings' histories have no hash chain to keep.
DROP TRIGGER IF EXISTS blue_eel_feedback_history_no_delete;
CREATE TRIGGER blue_eel_feedback_history_no_delete
BEFORE DELETE ON blue_eel_feedback_history
WHEN OLD.at > CAST(strftime('%s', 'now') AS INTEGER) - 94608000
BEGIN SELECT RAISE(ABORT, 'feedback history is kept for three years'); END;
DROP TRIGGER IF EXISTS blue_eel_tracings_history_no_delete;
CREATE TRIGGER blue_eel_tracings_history_no_delete
BEFORE DELETE ON blue_eel_tracings_history
WHEN OLD.at > CAST(strftime('%s', 'now') AS INTEGER) - 94608000
BEGIN SELECT RAISE(ABORT, 'tracing history is kept for three years'); END;
