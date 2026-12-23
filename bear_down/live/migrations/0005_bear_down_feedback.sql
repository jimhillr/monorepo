-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS feedback (
  id TEXT NOT NULL,
  build TEXT NOT NULL,
  page TEXT NOT NULL,
  topic TEXT NOT NULL,
  rating INTEGER,
  note TEXT,
  about_item TEXT,
  about_shown TEXT,
  variant TEXT,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS feedback_by_time ON feedback (created_at);
CREATE TABLE IF NOT EXISTS exposures (
  day INTEGER NOT NULL,
  arm TEXT NOT NULL,
  season INTEGER NOT NULL,
  week INTEGER NOT NULL,
  tab TEXT NOT NULL,
  team TEXT NOT NULL,
  seen INTEGER NOT NULL,
  PRIMARY KEY (day, arm, season, week, tab, team)
);
