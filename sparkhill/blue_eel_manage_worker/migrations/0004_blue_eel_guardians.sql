-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_adults (
  sub TEXT NOT NULL,
  guardian INTEGER NOT NULL,
  educator INTEGER NOT NULL,
  blocked INTEGER NOT NULL,
  notice INTEGER NOT NULL,
  confirmed_at INTEGER NOT NULL,
  consent_method TEXT NOT NULL,
  consent_at INTEGER NOT NULL,
  PRIMARY KEY (sub)
);
CREATE TABLE IF NOT EXISTS blue_eel_learners (
  learner_id TEXT NOT NULL,
  nickname TEXT NOT NULL,
  avatar TEXT NOT NULL,
  consent_level INTEGER NOT NULL,
  created_by TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (learner_id)
);
CREATE TABLE IF NOT EXISTS blue_eel_guardians (
  learner_id TEXT NOT NULL,
  guardian_sub TEXT NOT NULL,
  since INTEGER NOT NULL,
  PRIMARY KEY (learner_id, guardian_sub)
);
CREATE INDEX IF NOT EXISTS blue_eel_guardians_by_sub ON blue_eel_guardians (guardian_sub);
CREATE TABLE IF NOT EXISTS blue_eel_learner_devices (
  key_hash TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  name TEXT NOT NULL,
  paired_by TEXT NOT NULL,
  paired_at INTEGER NOT NULL,
  last_seen_day INTEGER NOT NULL,
  PRIMARY KEY (key_hash)
);
CREATE INDEX IF NOT EXISTS blue_eel_learner_devices_by_learner ON blue_eel_learner_devices (learner_id);
CREATE TABLE IF NOT EXISTS blue_eel_learner_codes (
  code_hash TEXT NOT NULL,
  kind TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  made_by TEXT NOT NULL,
  device_name TEXT NOT NULL,
  expires_at INTEGER NOT NULL,
  PRIMARY KEY (code_hash)
);
CREATE INDEX IF NOT EXISTS blue_eel_learner_codes_by_learner ON blue_eel_learner_codes (learner_id);
CREATE TABLE IF NOT EXISTS blue_eel_learner_history (
  id TEXT NOT NULL,
  at INTEGER NOT NULL,
  learner_id TEXT NOT NULL,
  actor TEXT NOT NULL,
  event TEXT NOT NULL,
  detail TEXT NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_learner_history_by_learner ON blue_eel_learner_history (learner_id);
CREATE TRIGGER IF NOT EXISTS blue_eel_learner_history_no_update
BEFORE UPDATE ON blue_eel_learner_history
BEGIN SELECT RAISE(ABORT, 'learner history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_learner_history_no_delete
BEFORE DELETE ON blue_eel_learner_history
WHEN OLD.at > CAST(strftime('%s', 'now') AS INTEGER) - 94608000
BEGIN SELECT RAISE(ABORT, 'learner history is kept for three years'); END;
