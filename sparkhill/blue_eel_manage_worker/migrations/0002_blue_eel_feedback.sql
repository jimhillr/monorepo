-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_feedback (
  id TEXT NOT NULL,
  version TEXT NOT NULL,
  aligned INTEGER NOT NULL,
  letter TEXT NOT NULL,
  tags TEXT NOT NULL,
  body TEXT NOT NULL,
  author_sub TEXT NOT NULL,
  author_name TEXT NOT NULL,
  at INTEGER NOT NULL,
  state TEXT NOT NULL,
  done_in TEXT,
  keep_out_of_repo INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_feedback_by_time ON blue_eel_feedback (at);
CREATE TABLE IF NOT EXISTS blue_eel_feedback_replies (
  id TEXT NOT NULL,
  feedback_id TEXT NOT NULL,
  body TEXT NOT NULL,
  author_sub TEXT NOT NULL,
  author_name TEXT NOT NULL,
  at INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_feedback_replies_by_time ON blue_eel_feedback_replies (at);
CREATE TABLE IF NOT EXISTS blue_eel_feedback_history (
  id TEXT NOT NULL,
  at INTEGER NOT NULL,
  actor_sub TEXT NOT NULL,
  feedback_id TEXT NOT NULL,
  change TEXT NOT NULL,
  detail TEXT,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_feedback_history_by_note ON blue_eel_feedback_history (feedback_id);
CREATE TRIGGER IF NOT EXISTS blue_eel_feedback_history_no_update
BEFORE UPDATE ON blue_eel_feedback_history
BEGIN SELECT RAISE(ABORT, 'feedback history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_feedback_history_no_delete
BEFORE DELETE ON blue_eel_feedback_history
BEGIN SELECT RAISE(ABORT, 'feedback history is append-only'); END;
