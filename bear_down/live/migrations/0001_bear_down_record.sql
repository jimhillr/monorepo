-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS bear_down_record (
  published_at TEXT NOT NULL,
  season INTEGER NOT NULL,
  week INTEGER NOT NULL,
  model TEXT,
  commit_sha TEXT,
  entry TEXT NOT NULL,
  PRIMARY KEY (published_at)
);
CREATE INDEX IF NOT EXISTS bear_down_record_by_season ON bear_down_record (season, week);
CREATE TRIGGER IF NOT EXISTS bear_down_record_no_update
BEFORE UPDATE ON bear_down_record
BEGIN SELECT RAISE(ABORT, 'the record is append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_record_no_delete
BEFORE DELETE ON bear_down_record
BEGIN SELECT RAISE(ABORT, 'the record is append-only'); END;
