-- Access tables for the `blue_eel` tenant (auth_sdk decision 0002 item 5),
-- from auth_sdk_authz::access::Sql::migration.
CREATE TABLE IF NOT EXISTS blue_eel_access_requests (
  sub TEXT PRIMARY KEY,
  email TEXT NOT NULL,
  requested_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS blue_eel_appointments (
  sub TEXT PRIMARY KEY,
  relation TEXT NOT NULL,
  email TEXT NOT NULL,
  appointed_by TEXT NOT NULL,
  appointed_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS blue_eel_access_history (
  id INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,
  actor_sub TEXT NOT NULL,
  sub TEXT NOT NULL,
  level_before TEXT,
  level_after TEXT,
  reason TEXT NOT NULL,
  prev_hash TEXT NOT NULL,
  hash TEXT NOT NULL UNIQUE
);
CREATE TRIGGER IF NOT EXISTS blue_eel_access_history_no_update
BEFORE UPDATE ON blue_eel_access_history
BEGIN SELECT RAISE(ABORT, 'access history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_access_history_no_delete
BEFORE DELETE ON blue_eel_access_history
BEGIN SELECT RAISE(ABORT, 'access history is append-only'); END;
