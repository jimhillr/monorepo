-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS people (
  account_id TEXT NOT NULL,
  agreed_version INTEGER NOT NULL,
  agreed_at_ms INTEGER NOT NULL,
  deleted_at INTEGER,
  PRIMARY KEY (account_id)
);
CREATE TABLE IF NOT EXISTS list_items (
  account_id TEXT NOT NULL,
  title TEXT NOT NULL,
  added_at_ms INTEGER NOT NULL,
  deleted_at INTEGER,
  PRIMARY KEY (account_id, title)
);
CREATE TABLE IF NOT EXISTS watched (
  account_id TEXT NOT NULL,
  item TEXT NOT NULL,
  title TEXT NOT NULL,
  season INTEGER,
  on_day TEXT NOT NULL,
  at_ms INTEGER NOT NULL,
  went_ahead INTEGER,
  deleted_at INTEGER,
  PRIMARY KEY (account_id, item)
);
CREATE TABLE IF NOT EXISTS partners (
  account_id TEXT NOT NULL,
  partner_id TEXT NOT NULL,
  since TEXT NOT NULL,
  deleted_at INTEGER,
  PRIMARY KEY (account_id)
);
CREATE TABLE IF NOT EXISTS invites (
  account_id TEXT NOT NULL,
  secret_hash TEXT NOT NULL,
  ends_at_ms INTEGER NOT NULL,
  deleted_at INTEGER,
  PRIMARY KEY (account_id)
);
CREATE INDEX IF NOT EXISTS invites_by_secret ON invites (secret_hash);
CREATE INDEX IF NOT EXISTS invites_by_end ON invites (ends_at_ms);
CREATE TABLE IF NOT EXISTS suggestions (
  account_id TEXT NOT NULL,
  title TEXT NOT NULL,
  partner_id TEXT NOT NULL,
  state TEXT NOT NULL,
  at_ms INTEGER NOT NULL,
  deleted_at INTEGER,
  PRIMARY KEY (account_id, title)
);
CREATE TABLE IF NOT EXISTS together_only (
  account_id TEXT NOT NULL,
  title TEXT NOT NULL,
  partner_id TEXT NOT NULL,
  deleted_at INTEGER,
  PRIMARY KEY (account_id, title)
);
CREATE TABLE IF NOT EXISTS daily_uses (
  account_id TEXT NOT NULL,
  what TEXT NOT NULL,
  day INTEGER NOT NULL,
  uses INTEGER NOT NULL,
  deleted_at INTEGER,
  PRIMARY KEY (account_id, what)
);
CREATE TABLE IF NOT EXISTS shows (
  id INTEGER NOT NULL,
  facts TEXT NOT NULL,
  read_at_ms INTEGER NOT NULL,
  due_at_ms INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS shows_by_due ON shows (due_at_ms);
CREATE TABLE IF NOT EXISTS films (
  id INTEGER NOT NULL,
  facts TEXT NOT NULL,
  read_at_ms INTEGER NOT NULL,
  due_at_ms INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS films_by_due ON films (due_at_ms);
CREATE TABLE IF NOT EXISTS film_series (
  id INTEGER NOT NULL,
  facts TEXT NOT NULL,
  read_at_ms INTEGER NOT NULL,
  due_at_ms INTEGER NOT NULL,
  PRIMARY KEY (id)
);
CREATE INDEX IF NOT EXISTS film_series_by_due ON film_series (due_at_ms);
CREATE TABLE IF NOT EXISTS searches (
  words TEXT NOT NULL,
  found TEXT NOT NULL,
  at_ms INTEGER NOT NULL,
  PRIMARY KEY (words)
);
CREATE INDEX IF NOT EXISTS searches_by_time ON searches (at_ms);
CREATE TABLE IF NOT EXISTS turns (
  source TEXT NOT NULL,
  n INTEGER NOT NULL,
  at_ms INTEGER NOT NULL,
  PRIMARY KEY (source, n)
);
CREATE TABLE IF NOT EXISTS paces (
  id INTEGER NOT NULL,
  paces TEXT NOT NULL,
  PRIMARY KEY (id)
);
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
