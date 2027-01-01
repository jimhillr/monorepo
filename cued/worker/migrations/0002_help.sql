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
-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS support_requests (
  id TEXT NOT NULL,
  secret_hash TEXT NOT NULL,
  build TEXT NOT NULL,
  page TEXT NOT NULL,
  subject TEXT NOT NULL,
  question TEXT NOT NULL,
  state TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  closed_at INTEGER,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS support_requests_by_state ON support_requests (state, updated_at);
CREATE INDEX IF NOT EXISTS support_requests_by_closed ON support_requests (closed_at);
CREATE TABLE IF NOT EXISTS support_replies (
  id TEXT NOT NULL,
  request TEXT NOT NULL,
  author TEXT NOT NULL,
  text TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS support_replies_by_request ON support_replies (request, created_at);
-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS feedback_seen (
  list TEXT NOT NULL,
  opened_at INTEGER NOT NULL,
  PRIMARY KEY (list)
);
