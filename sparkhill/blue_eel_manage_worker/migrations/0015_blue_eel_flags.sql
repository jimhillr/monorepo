-- Flag tables for the `blue_eel` tenant (auth_sdk decision 0007 item 2),
-- from auth_sdk_authz::flags::sql::Sql::migration.
CREATE TABLE IF NOT EXISTS blue_eel_flag_states (
  flag TEXT PRIMARY KEY,
  state TEXT NOT NULL CHECK (state IN ('off', 'on', 'some')),
  set_by TEXT NOT NULL,
  set_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS blue_eel_flag_users (
  sub TEXT NOT NULL,
  flag TEXT NOT NULL,
  choice TEXT NOT NULL,
  expires_at INTEGER,
  set_by TEXT NOT NULL,
  set_at INTEGER NOT NULL,
  why TEXT NOT NULL,
  PRIMARY KEY (sub, flag)
);
CREATE TABLE IF NOT EXISTS blue_eel_flag_history (
  id INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,
  actor_sub TEXT NOT NULL,
  sub TEXT NOT NULL,
  flag TEXT NOT NULL,
  before TEXT,
  after TEXT,
  why TEXT NOT NULL,
  prev_hash TEXT NOT NULL,
  hash TEXT NOT NULL UNIQUE
);
CREATE TRIGGER IF NOT EXISTS blue_eel_flag_history_no_update
BEFORE UPDATE ON blue_eel_flag_history
BEGIN SELECT RAISE(ABORT, 'flag history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_flag_history_no_delete
BEFORE DELETE ON blue_eel_flag_history
BEGIN SELECT RAISE(ABORT, 'flag history is append-only'); END;
