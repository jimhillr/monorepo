-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_waiting (
  id TEXT NOT NULL,
  counted_at INTEGER NOT NULL,
  question_waits INTEGER NOT NULL,
  admin_waits INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE TABLE IF NOT EXISTS feedback_seen (
  list TEXT NOT NULL,
  opened_at INTEGER NOT NULL,
  PRIMARY KEY (list)
);
