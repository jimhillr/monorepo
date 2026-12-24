-- The odds table keeps the newest 30 computations and the ones being served
-- (Bear Down decision 0019, amendment 2026-12-24). This removes the older rows.
DROP TRIGGER IF EXISTS bear_down_odds_no_delete;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_served_no_delete
BEFORE DELETE ON bear_down_odds
WHEN OLD.inputs IN (SELECT inputs FROM bear_down_odds_current) OR OLD.inputs IN (SELECT inputs FROM bear_down_odds_provisional)
BEGIN SELECT RAISE(ABORT, 'the odds being served stay'); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_current_trim_insert
AFTER INSERT ON bear_down_odds_current
BEGIN DELETE FROM bear_down_odds
WHERE inputs NOT IN (SELECT inputs FROM bear_down_odds GROUP BY inputs ORDER BY MAX(computed_at) DESC, inputs LIMIT 30)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_current)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_provisional); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_current_trim_update
AFTER UPDATE ON bear_down_odds_current
BEGIN DELETE FROM bear_down_odds
WHERE inputs NOT IN (SELECT inputs FROM bear_down_odds GROUP BY inputs ORDER BY MAX(computed_at) DESC, inputs LIMIT 30)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_current)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_provisional); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_provisional_trim_insert
AFTER INSERT ON bear_down_odds_provisional
BEGIN DELETE FROM bear_down_odds
WHERE inputs NOT IN (SELECT inputs FROM bear_down_odds GROUP BY inputs ORDER BY MAX(computed_at) DESC, inputs LIMIT 30)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_current)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_provisional); END;
CREATE TRIGGER IF NOT EXISTS bear_down_odds_provisional_trim_update
AFTER UPDATE ON bear_down_odds_provisional
BEGIN DELETE FROM bear_down_odds
WHERE inputs NOT IN (SELECT inputs FROM bear_down_odds GROUP BY inputs ORDER BY MAX(computed_at) DESC, inputs LIMIT 30)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_current)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_provisional); END;
DELETE FROM bear_down_odds
WHERE inputs NOT IN (SELECT inputs FROM bear_down_odds GROUP BY inputs ORDER BY MAX(computed_at) DESC, inputs LIMIT 30)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_current)
AND inputs NOT IN (SELECT inputs FROM bear_down_odds_provisional);
