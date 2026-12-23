-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS pane_check_reports (
  workflow TEXT NOT NULL,
  run_url TEXT NOT NULL,
  conclusion TEXT NOT NULL,
  finished_at INTEGER NOT NULL,
  received_at INTEGER NOT NULL,
  PRIMARY KEY (workflow, run_url)
);
CREATE INDEX IF NOT EXISTS pane_check_reports_by_time ON pane_check_reports (workflow, finished_at);
CREATE TABLE IF NOT EXISTS pane_check_latest (
  workflow TEXT NOT NULL,
  run_url TEXT NOT NULL,
  conclusion TEXT NOT NULL,
  finished_at INTEGER NOT NULL,
  received_at INTEGER NOT NULL,
  PRIMARY KEY (workflow)
);
