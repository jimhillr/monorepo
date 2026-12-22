-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS bear_down_odds_provisional (
  slot INTEGER NOT NULL,
  inputs TEXT NOT NULL,
  set_at TEXT NOT NULL,
  PRIMARY KEY (slot)
);
CREATE TRIGGER IF NOT EXISTS bear_down_odds_provisional_whole_insert
BEFORE INSERT ON bear_down_odds_provisional
WHEN NEW.slot <> 1 OR (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = NEW.inputs AND provisional = 1) <> 32
BEGIN SELECT RAISE(ABORT, 'the provisional odds must be a whole provisional computation'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_provisional_whole_update
BEFORE UPDATE ON bear_down_odds_provisional
WHEN NEW.slot <> 1 OR (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = NEW.inputs AND provisional = 1) <> 32
BEGIN SELECT RAISE(ABORT, 'the provisional odds must be a whole provisional computation'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_provisional_no_delete
BEFORE DELETE ON bear_down_odds_provisional
BEGIN SELECT RAISE(ABORT, 'the provisional odds are only ever replaced'); END;
