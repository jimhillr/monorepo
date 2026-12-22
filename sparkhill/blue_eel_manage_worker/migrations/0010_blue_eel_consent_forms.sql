-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_consent_forms (
  form_id TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  grantee_sub TEXT NOT NULL,
  guardian_sub TEXT NOT NULL,
  method TEXT NOT NULL,
  confirmed_at INTEGER NOT NULL,
  content_type TEXT NOT NULL,
  bytes INTEGER NOT NULL,
  sha256 TEXT NOT NULL,
  sealed_key TEXT NOT NULL,
  sealed_form TEXT NOT NULL,
  PRIMARY KEY (form_id)
);
CREATE INDEX IF NOT EXISTS blue_eel_consent_forms_by_learner ON blue_eel_consent_forms (learner_id);
