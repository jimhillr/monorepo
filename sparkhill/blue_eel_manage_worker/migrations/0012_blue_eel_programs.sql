-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_programs (
  program_id TEXT NOT NULL,
  owner_sub TEXT NOT NULL,
  name TEXT NOT NULL,
  practice TEXT NOT NULL,
  technique TEXT NOT NULL,
  made_at INTEGER NOT NULL,
  changed_at INTEGER NOT NULL,
  PRIMARY KEY (program_id)
);
CREATE INDEX IF NOT EXISTS blue_eel_programs_by_owner ON blue_eel_programs (owner_sub);
CREATE TABLE IF NOT EXISTS blue_eel_learner_programs (
  learner_id TEXT NOT NULL,
  program_id TEXT NOT NULL,
  set_by TEXT NOT NULL,
  set_at INTEGER NOT NULL,
  PRIMARY KEY (learner_id)
);
CREATE INDEX IF NOT EXISTS blue_eel_learner_programs_by_program ON blue_eel_learner_programs (program_id);
