-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_class_letters (
  learner_id TEXT NOT NULL,
  class_id TEXT NOT NULL,
  expression TEXT NOT NULL,
  level TEXT NOT NULL,
  tries INTEGER NOT NULL,
  passes INTEGER NOT NULL,
  last_at INTEGER NOT NULL,
  PRIMARY KEY (learner_id, expression)
);
CREATE INDEX IF NOT EXISTS blue_eel_class_letters_by_class ON blue_eel_class_letters (class_id);
CREATE TABLE IF NOT EXISTS blue_eel_class_picture_codes (
  class_id TEXT NOT NULL,
  school_id TEXT NOT NULL,
  seed TEXT NOT NULL,
  set_by TEXT NOT NULL,
  set_at INTEGER NOT NULL,
  PRIMARY KEY (class_id)
);
