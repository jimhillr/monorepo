-- The stand-in product's tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS notes (
  id TEXT NOT NULL,
  sub TEXT NOT NULL,
  deleted_at INTEGER,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS notes_by_sub ON notes (sub);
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
