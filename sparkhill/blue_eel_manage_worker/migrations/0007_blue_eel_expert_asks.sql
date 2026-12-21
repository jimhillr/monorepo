-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_expert_asks (
  sub TEXT NOT NULL,
  note TEXT,
  asked_at INTEGER,
  declined_at INTEGER,
  agreed_at INTEGER,
  PRIMARY KEY (sub)
);
