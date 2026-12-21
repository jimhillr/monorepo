-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_access_grants (
  grant_id TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  grantee_sub TEXT NOT NULL,
  email TEXT NOT NULL,
  kind TEXT NOT NULL,
  scopes TEXT NOT NULL,
  approved_by TEXT NOT NULL,
  approved_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  notice INTEGER NOT NULL,
  PRIMARY KEY (grant_id)
);
CREATE INDEX IF NOT EXISTS blue_eel_access_grants_by_learner ON blue_eel_access_grants (learner_id);
CREATE INDEX IF NOT EXISTS blue_eel_access_grants_by_grantee ON blue_eel_access_grants (grantee_sub);
CREATE TABLE IF NOT EXISTS blue_eel_grant_requests (
  request_id TEXT NOT NULL,
  via TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  grantee_sub TEXT NOT NULL,
  email TEXT NOT NULL,
  kind TEXT NOT NULL,
  scopes TEXT NOT NULL,
  asked_by TEXT NOT NULL,
  made_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  PRIMARY KEY (request_id)
);
CREATE INDEX IF NOT EXISTS blue_eel_grant_requests_by_learner ON blue_eel_grant_requests (learner_id);
