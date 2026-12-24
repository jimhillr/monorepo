-- Seed for the live Worker's load evals (`mise run perf`, PERF-106): the
-- odds Bear Down's own D1 holds, which is the newest 30 computations
-- (src/odds.rs, KEEP; docs/cost.toml), however long the season. 30
-- computations of 32 teams, 960 rows: 10 kept and 20 provisional ones on
-- top, with the current and provisional pointers set as the release step
-- leaves them. Each guide is about 31 KB, the size a real one is, so the
-- local D1 is near 30 MB like the real one.
-- Loaded only into the local D1 that `wrangler dev --local` uses, never
-- into Cloudflare. The inputs keys are 32 hex digits, as in production:
-- printf('%032x', n), so computation n is easy to name in an eval.
WITH RECURSIVE
  runs(n) AS (SELECT 291 UNION ALL SELECT n + 1 FROM runs WHERE n < 320),
  teams(abbr) AS (VALUES
    ('ARI'), ('ATL'), ('BAL'), ('BUF'), ('CAR'), ('CHI'), ('CIN'), ('CLE'),
    ('DAL'), ('DEN'), ('DET'), ('GB'), ('HOU'), ('IND'), ('JAX'), ('KC'),
    ('LV'), ('LAC'), ('LA'), ('MIA'), ('MIN'), ('NE'), ('NO'), ('NYG'),
    ('NYJ'), ('PHI'), ('PIT'), ('SF'), ('SEA'), ('TB'), ('TEN'), ('WAS'))
INSERT INTO bear_down_odds (inputs, team, season, week, model, computed_at, provisional, guide)
SELECT
  printf('%032x', runs.n),
  teams.abbr,
  2026,
  1 + (runs.n - 1) / 18,
  'perf',
  strftime('%Y-%m-%dT%H:%M:%SZ', '2026-09-01', '+' || (runs.n * 8) || ' hours'),
  CASE WHEN runs.n > 300 THEN 1 ELSE 0 END,
  '{"team":"' || teams.abbr || '","inputs":"' || printf('%032x', runs.n) || '","perf":"' || hex(randomblob(15500)) || '"}'
FROM runs, teams;

-- The pointers: the last kept computation, and a provisional one newer
-- than it (the site route then reads the provisional guide).
INSERT INTO bear_down_odds_current (slot, inputs, set_at)
VALUES (1, printf('%032x', 300), '2026-12-20T18:00:00Z');
INSERT INTO bear_down_odds_provisional (slot, inputs, set_at)
VALUES (1, printf('%032x', 320), '2026-12-21T21:30:00Z');
