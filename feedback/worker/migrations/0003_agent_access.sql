-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS agent_requests (
  code TEXT NOT NULL,
  secret_hash TEXT NOT NULL,
  reason TEXT NOT NULL,
  kinds TEXT NOT NULL,
  since INTEGER NOT NULL,
  state TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  PRIMARY KEY (code)
);
CREATE TABLE IF NOT EXISTS agent_grants (
  code TEXT NOT NULL,
  token_hash TEXT,
  reason TEXT NOT NULL,
  kinds TEXT NOT NULL,
  since INTEGER NOT NULL,
  approved_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  revoked_at INTEGER,
  PRIMARY KEY (code)
);
CREATE INDEX IF NOT EXISTS agent_grants_by_token ON agent_grants (token_hash);
