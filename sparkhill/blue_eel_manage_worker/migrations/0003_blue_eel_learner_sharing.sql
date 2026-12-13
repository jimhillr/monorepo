-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_learner_grants (
  learner_id TEXT NOT NULL,
  expert_sub TEXT NOT NULL,
  email TEXT NOT NULL,
  granted_at INTEGER NOT NULL,
  PRIMARY KEY (learner_id, expert_sub)
);
CREATE INDEX IF NOT EXISTS blue_eel_learner_grants_by_expert ON blue_eel_learner_grants (expert_sub);
CREATE TABLE IF NOT EXISTS blue_eel_learner_letters (
  learner_id TEXT NOT NULL,
  expression TEXT NOT NULL,
  level TEXT NOT NULL,
  tries INTEGER NOT NULL,
  passes INTEGER NOT NULL,
  last_at INTEGER NOT NULL,
  PRIMARY KEY (learner_id, expression)
);
CREATE TABLE IF NOT EXISTS blue_eel_learner_tracings (
  id TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  expression TEXT NOT NULL,
  at INTEGER NOT NULL,
  passed INTEGER NOT NULL,
  technique TEXT NOT NULL,
  lettering TEXT NOT NULL,
  recording TEXT NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_learner_tracings_by_learner ON blue_eel_learner_tracings (learner_id, expression);
CREATE TABLE IF NOT EXISTS blue_eel_learner_grant_history (
  id TEXT NOT NULL,
  at INTEGER NOT NULL,
  learner_id TEXT NOT NULL,
  expert_sub TEXT NOT NULL,
  change TEXT NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_learner_history_by_learner ON blue_eel_learner_grant_history (learner_id);
CREATE TRIGGER IF NOT EXISTS blue_eel_learner_grant_history_no_update
BEFORE UPDATE ON blue_eel_learner_grant_history
BEGIN SELECT RAISE(ABORT, 'learner grant history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_learner_grant_history_no_delete
BEFORE DELETE ON blue_eel_learner_grant_history
BEGIN SELECT RAISE(ABORT, 'learner grant history is append-only'); END;
