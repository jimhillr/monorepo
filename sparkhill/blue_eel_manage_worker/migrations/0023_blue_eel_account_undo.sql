CREATE TABLE IF NOT EXISTS product_db_deletions (
  id TEXT NOT NULL,
  owner TEXT,
  owner_hash TEXT NOT NULL,
  requested_at INTEGER NOT NULL,
  erase_at INTEGER NOT NULL,
  erased_at INTEGER,
  PRIMARY KEY (id)
);
CREATE UNIQUE INDEX IF NOT EXISTS product_db_deletions_by_owner ON product_db_deletions (owner);
CREATE INDEX IF NOT EXISTS product_db_deletions_due ON product_db_deletions (erase_at);
-- Soft delete for blue_eel_adults, from product_db::add_soft_delete.
ALTER TABLE blue_eel_adults ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_guardians, from product_db::add_soft_delete.
ALTER TABLE blue_eel_guardians ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_programs, from product_db::add_soft_delete.
ALTER TABLE blue_eel_programs ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_school_educators, from product_db::add_soft_delete.
ALTER TABLE blue_eel_school_educators ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_adult_seen, from product_db::add_soft_delete.
ALTER TABLE blue_eel_adult_seen ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_expert_asks, from product_db::add_soft_delete.
ALTER TABLE blue_eel_expert_asks ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_feedback, from product_db::add_soft_delete.
ALTER TABLE blue_eel_feedback ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_feedback_replies, from product_db::add_soft_delete.
ALTER TABLE blue_eel_feedback_replies ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_tracings, from product_db::add_soft_delete.
ALTER TABLE blue_eel_tracings ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_question_answers, from product_db::add_soft_delete.
ALTER TABLE blue_eel_question_answers ADD COLUMN deleted_at INTEGER;
-- Soft delete for blue_eel_question_replies, from product_db::add_soft_delete.
ALTER TABLE blue_eel_question_replies ADD COLUMN deleted_at INTEGER;
CREATE INDEX IF NOT EXISTS blue_eel_learner_history_by_learner ON blue_eel_learner_history (learner_id);
CREATE INDEX IF NOT EXISTS blue_eel_feedback_by_author ON blue_eel_feedback (author_sub);
CREATE INDEX IF NOT EXISTS blue_eel_feedback_replies_by_author ON blue_eel_feedback_replies (author_sub);
CREATE INDEX IF NOT EXISTS blue_eel_tracings_by_uploader ON blue_eel_tracings (uploaded_by);
CREATE INDEX IF NOT EXISTS blue_eel_question_answers_by_author ON blue_eel_question_answers (author_sub);
CREATE INDEX IF NOT EXISTS blue_eel_question_replies_by_author ON blue_eel_question_replies (author_sub);
-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_parked_access (
  id TEXT NOT NULL,
  sub TEXT NOT NULL,
  row TEXT NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS blue_eel_parked_access_by_sub ON blue_eel_parked_access (sub);
