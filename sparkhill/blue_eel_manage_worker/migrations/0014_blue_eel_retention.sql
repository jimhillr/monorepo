-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS blue_eel_adult_seen (
  sub TEXT NOT NULL,
  email TEXT NOT NULL,
  seen_at INTEGER NOT NULL,
  warned_at INTEGER NOT NULL,
  PRIMARY KEY (sub)
);
CREATE TABLE IF NOT EXISTS blue_eel_mail_outbox (
  mail_id TEXT NOT NULL,
  to_sub TEXT NOT NULL,
  notice TEXT NOT NULL,
  learner_id TEXT NOT NULL,
  nickname TEXT NOT NULL,
  about TEXT NOT NULL,
  until_at INTEGER NOT NULL,
  made_at INTEGER NOT NULL,
  PRIMARY KEY (mail_id)
);
CREATE TABLE IF NOT EXISTS blue_eel_mail_days (
  day INTEGER NOT NULL,
  sent INTEGER NOT NULL,
  PRIMARY KEY (day)
);
CREATE TABLE IF NOT EXISTS blue_eel_grant_reminders (
  grant_id TEXT NOT NULL,
  expires_at INTEGER NOT NULL,
  PRIMARY KEY (grant_id)
);
INSERT OR IGNORE INTO blue_eel_adult_seen (sub, email, seen_at, warned_at)
SELECT sub, '', confirmed_at, 0 FROM blue_eel_adults;
