-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_question_answers (
  id TEXT NOT NULL,
  question_id TEXT NOT NULL,
  choice TEXT,
  body TEXT NOT NULL,
  author_sub TEXT NOT NULL,
  author_name TEXT NOT NULL,
  at INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_question_answers_by_time ON blue_eel_question_answers (at);
CREATE TABLE IF NOT EXISTS blue_eel_question_replies (
  id TEXT NOT NULL,
  answer_id TEXT NOT NULL,
  body TEXT NOT NULL,
  author_sub TEXT NOT NULL,
  author_name TEXT NOT NULL,
  at INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_question_replies_by_time ON blue_eel_question_replies (at);
CREATE TABLE IF NOT EXISTS blue_eel_question_outcomes (
  question_id TEXT NOT NULL,
  body TEXT NOT NULL,
  closed_by_sub TEXT NOT NULL,
  closed_by_name TEXT NOT NULL,
  at INTEGER NOT NULL,
  PRIMARY KEY (question_id)
);
