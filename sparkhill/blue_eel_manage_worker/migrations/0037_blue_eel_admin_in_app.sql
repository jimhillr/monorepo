-- The `blue_eel` tenant always keeps an admin (auth_sdk decision 0006 item 3),
-- from auth_sdk_authz::access::Sql::admin_migration.
CREATE TRIGGER IF NOT EXISTS blue_eel_appointments_keep_admin_delete
BEFORE DELETE ON blue_eel_appointments
WHEN OLD.relation = 'admin'
  AND NOT EXISTS (SELECT 1 FROM blue_eel_appointments WHERE relation = 'admin' AND sub IS NOT OLD.sub)
BEGIN SELECT RAISE(ABORT, 'an app always has an admin'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_appointments_keep_admin_update
BEFORE UPDATE ON blue_eel_appointments
WHEN NEW.relation <> 'admin' AND EXISTS (SELECT 1 FROM blue_eel_appointments WHERE relation = 'admin')
  AND NOT EXISTS (SELECT 1 FROM blue_eel_appointments WHERE relation = 'admin' AND sub IS NOT OLD.sub AND sub IS NOT NEW.sub)
BEGIN SELECT RAISE(ABORT, 'an app always has an admin'); END;
CREATE TRIGGER IF NOT EXISTS blue_eel_appointments_keep_admin_insert
BEFORE INSERT ON blue_eel_appointments
WHEN NEW.relation <> 'admin' AND EXISTS (SELECT 1 FROM blue_eel_appointments WHERE relation = 'admin')
  AND NOT EXISTS (SELECT 1 FROM blue_eel_appointments WHERE relation = 'admin' AND sub IS NOT NEW.sub)
BEGIN SELECT RAISE(ABORT, 'an app always has an admin'); END;
