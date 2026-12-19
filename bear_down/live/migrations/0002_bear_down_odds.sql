-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS product_db_usage (
  day INTEGER PRIMARY KEY,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  CHECK (rows_written <= budget)
);
CREATE TABLE IF NOT EXISTS bear_down_odds (
  inputs TEXT NOT NULL,
  team TEXT NOT NULL,
  season INTEGER NOT NULL,
  week INTEGER,
  model TEXT,
  computed_at TEXT NOT NULL,
  provisional INTEGER NOT NULL,
  guide TEXT NOT NULL,
  PRIMARY KEY (inputs, team)
);
CREATE INDEX IF NOT EXISTS bear_down_odds_by_season ON bear_down_odds (season, week);
CREATE TABLE IF NOT EXISTS bear_down_odds_current (
  slot INTEGER NOT NULL,
  inputs TEXT NOT NULL,
  set_at TEXT NOT NULL,
  PRIMARY KEY (slot)
);
CREATE TRIGGER IF NOT EXISTS bear_down_odds_no_update
BEFORE UPDATE ON bear_down_odds
BEGIN SELECT RAISE(ABORT, 'the odds are append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_no_delete
BEFORE DELETE ON bear_down_odds
BEGIN SELECT RAISE(ABORT, 'the odds are append-only'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_current_whole_insert
BEFORE INSERT ON bear_down_odds_current
WHEN NEW.slot <> 1 OR (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = NEW.inputs) <> 32
BEGIN SELECT RAISE(ABORT, 'the current odds must be a whole computation'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_current_whole_update
BEFORE UPDATE ON bear_down_odds_current
WHEN NEW.slot <> 1 OR (SELECT COUNT(*) FROM bear_down_odds WHERE inputs = NEW.inputs) <> 32
BEGIN SELECT RAISE(ABORT, 'the current odds must be a whole computation'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_current_no_delete
BEFORE DELETE ON bear_down_odds_current
BEGIN SELECT RAISE(ABORT, 'the current odds are only ever replaced'); END;
