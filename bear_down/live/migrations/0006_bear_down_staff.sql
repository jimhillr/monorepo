-- Access tables for the `bear_down` tenant (auth_sdk decision 0002 item 5),
-- from auth_sdk_authz::access::Sql::migration.
CREATE TABLE IF NOT EXISTS bear_down_access_requests (
  sub TEXT PRIMARY KEY,
  email TEXT NOT NULL,
  requested_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS bear_down_appointments (
  sub TEXT PRIMARY KEY,
  relation TEXT NOT NULL,
  email TEXT NOT NULL,
  appointed_by TEXT NOT NULL,
  appointed_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS bear_down_access_history (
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
CREATE TRIGGER IF NOT EXISTS bear_down_access_history_no_update
BEFORE UPDATE ON bear_down_access_history
BEGIN SELECT RAISE(ABORT, 'access history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_access_history_no_delete
BEFORE DELETE ON bear_down_access_history
BEGIN SELECT RAISE(ABORT, 'access history is append-only'); END;
-- The `bear_down` tenant always keeps an admin (auth_sdk decision 0006 item 3),
-- from auth_sdk_authz::access::Sql::admin_migration.
CREATE TRIGGER IF NOT EXISTS bear_down_appointments_keep_admin_delete
BEFORE DELETE ON bear_down_appointments
WHEN OLD.relation = 'admin'
  AND NOT EXISTS (SELECT 1 FROM bear_down_appointments WHERE relation = 'admin' AND sub IS NOT OLD.sub)
BEGIN SELECT RAISE(ABORT, 'an app always has an admin'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_appointments_keep_admin_update
BEFORE UPDATE ON bear_down_appointments
WHEN NEW.relation <> 'admin' AND EXISTS (SELECT 1 FROM bear_down_appointments WHERE relation = 'admin')
  AND NOT EXISTS (SELECT 1 FROM bear_down_appointments WHERE relation = 'admin' AND sub IS NOT OLD.sub AND sub IS NOT NEW.sub)
BEGIN SELECT RAISE(ABORT, 'an app always has an admin'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_appointments_keep_admin_insert
BEFORE INSERT ON bear_down_appointments
WHEN NEW.relation <> 'admin' AND EXISTS (SELECT 1 FROM bear_down_appointments WHERE relation = 'admin')
  AND NOT EXISTS (SELECT 1 FROM bear_down_appointments WHERE relation = 'admin' AND sub IS NOT NEW.sub)
BEGIN SELECT RAISE(ABORT, 'an app always has an admin'); END;
-- Flag tables for the `bear_down` tenant (auth_sdk decision 0007 item 2),
-- from auth_sdk_authz::flags::sql::Sql::migration.
CREATE TABLE IF NOT EXISTS bear_down_flag_states (
  flag TEXT PRIMARY KEY,
  state TEXT NOT NULL CHECK (state IN ('off', 'on', 'some')),
  set_by TEXT NOT NULL,
  set_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS bear_down_flag_users (
  sub TEXT NOT NULL,
  flag TEXT NOT NULL,
  choice TEXT NOT NULL,
  expires_at INTEGER,
  set_by TEXT NOT NULL,
  set_at INTEGER NOT NULL,
  why TEXT NOT NULL,
  PRIMARY KEY (sub, flag)
);
CREATE TABLE IF NOT EXISTS bear_down_flag_history (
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
CREATE TRIGGER IF NOT EXISTS bear_down_flag_history_no_update
BEFORE UPDATE ON bear_down_flag_history
BEGIN SELECT RAISE(ABORT, 'flag history is append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_flag_history_no_delete
BEFORE DELETE ON bear_down_flag_history
BEGIN SELECT RAISE(ABORT, 'flag history is append-only'); END;
