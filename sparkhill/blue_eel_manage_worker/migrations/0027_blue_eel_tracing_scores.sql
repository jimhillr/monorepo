-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_tracing_scores (
  tracing_id TEXT NOT NULL,
  checks TEXT NOT NULL,
  points INTEGER NOT NULL,
  curves INTEGER NOT NULL,
  PRIMARY KEY (tracing_id)
);
CREATE TRIGGER IF NOT EXISTS blue_eel_tracing_scores_go_with_it
AFTER DELETE ON blue_eel_tracings
BEGIN DELETE FROM blue_eel_tracing_scores WHERE tracing_id = OLD.id; END;
