-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_grant_letters (
  grant_id TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  grantee_sub TEXT NOT NULL,
  guardian_sub TEXT NOT NULL,
  expression TEXT NOT NULL,
  level TEXT NOT NULL,
  tries INTEGER NOT NULL,
  passes INTEGER NOT NULL,
  last_at INTEGER NOT NULL,
  PRIMARY KEY (grant_id, expression)
);
CREATE INDEX IF NOT EXISTS blue_eel_grant_letters_by_learner ON blue_eel_grant_letters (learner_id);
CREATE TABLE IF NOT EXISTS blue_eel_grant_drawings (
  id TEXT NOT NULL,
  grant_id TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  grantee_sub TEXT NOT NULL,
  guardian_sub TEXT NOT NULL,
  expression TEXT NOT NULL,
  at INTEGER NOT NULL,
  passed INTEGER NOT NULL,
  technique TEXT NOT NULL,
  lettering TEXT NOT NULL,
  recording TEXT NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_grant_drawings_by_grant ON blue_eel_grant_drawings (grant_id, expression);
CREATE INDEX IF NOT EXISTS blue_eel_grant_drawings_by_learner ON blue_eel_grant_drawings (learner_id);
