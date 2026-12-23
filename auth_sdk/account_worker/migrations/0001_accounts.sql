-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS accounts (
  sub_hash TEXT NOT NULL,
  sub TEXT,
  phase TEXT NOT NULL,
  rev INTEGER NOT NULL,
  requested_at INTEGER NOT NULL,
  erase_at INTEGER NOT NULL,
  blocked_at INTEGER,
  erased_at INTEGER,
  next_at INTEGER NOT NULL,
  PRIMARY KEY (sub_hash)
);
CREATE INDEX IF NOT EXISTS accounts_by_next_at ON accounts (next_at);
CREATE TABLE IF NOT EXISTS answers (
  sub_hash TEXT NOT NULL,
  product TEXT NOT NULL,
  rev INTEGER NOT NULL,
  PRIMARY KEY (sub_hash, product)
);
