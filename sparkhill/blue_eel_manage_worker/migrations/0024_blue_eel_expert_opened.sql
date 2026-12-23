-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_expert_opened (
  sub TEXT NOT NULL,
  view TEXT NOT NULL,
  opened_at INTEGER NOT NULL,
  since INTEGER NOT NULL,
  questions TEXT,
  PRIMARY KEY (sub, view)
);
