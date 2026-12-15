-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_tracings (
  id TEXT NOT NULL,
  version TEXT NOT NULL,
  aligned INTEGER NOT NULL,
  expression TEXT NOT NULL,
  technique TEXT NOT NULL,
  label TEXT NOT NULL,
  reason TEXT,
  file TEXT NOT NULL,
  uploaded_by TEXT NOT NULL,
  at INTEGER NOT NULL,
  state TEXT NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_tracings_by_time ON blue_eel_tracings (at);
CREATE TABLE IF NOT EXISTS blue_eel_tracings_history (
  id TEXT NOT NULL,
  at INTEGER NOT NULL,
  actor_sub TEXT NOT NULL,
  tracing_id TEXT NOT NULL,
  change TEXT NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_tracings_history_by_tracing ON blue_eel_tracings_history (tracing_id);
CREATE TRIGGER IF NOT EXISTS blue_eel_tracings_history_no_update
BEFORE UPDATE ON blue_eel_tracings_history
BEGIN SELECT RAISE(ABORT, 'tracing history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_tracings_history_no_delete
BEFORE DELETE ON blue_eel_tracings_history
BEGIN SELECT RAISE(ABORT, 'tracing history is append-only'); END;
