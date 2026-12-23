-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_schools (
  school_id TEXT NOT NULL,
  name TEXT NOT NULL,
  made_by TEXT NOT NULL,
  made_at INTEGER NOT NULL,
  terms INTEGER NOT NULL,
  agreed_at INTEGER NOT NULL,
  PRIMARY KEY (school_id)
);
CREATE TABLE IF NOT EXISTS blue_eel_school_educators (
  school_id TEXT NOT NULL,
  educator_sub TEXT NOT NULL,
  since INTEGER NOT NULL,
  PRIMARY KEY (school_id, educator_sub)
);
CREATE INDEX IF NOT EXISTS blue_eel_school_educators_by_sub ON blue_eel_school_educators (educator_sub);
CREATE TABLE IF NOT EXISTS blue_eel_classes (
  class_id TEXT NOT NULL,
  school_id TEXT NOT NULL,
  name TEXT NOT NULL,
  ends_at INTEGER NOT NULL,
  delete_at INTEGER NOT NULL,
  made_by TEXT NOT NULL,
  made_at INTEGER NOT NULL,
  PRIMARY KEY (class_id)
);
CREATE INDEX IF NOT EXISTS blue_eel_classes_by_school ON blue_eel_classes (school_id);
CREATE TABLE IF NOT EXISTS blue_eel_school_learners (
  learner_id TEXT NOT NULL,
  class_id TEXT NOT NULL,
  school_id TEXT NOT NULL,
  educator_sub TEXT NOT NULL,
  since INTEGER NOT NULL,
  claimed INTEGER NOT NULL,
  PRIMARY KEY (learner_id)
);
CREATE INDEX IF NOT EXISTS blue_eel_school_learners_by_class ON blue_eel_school_learners (class_id);
