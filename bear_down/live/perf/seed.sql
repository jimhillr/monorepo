-- Seed for the live Worker's load evals (`mise run perf`, PERF-106): the
-- odds a season leaves in Bear Down's own D1 (docs/cost.toml: 32 rows of
-- 15 to 30 KB per computation, about one a day and more on game days).
-- 320 computations of 32 teams, 10,240 rows: 300 kept and 20 provisional
-- ones on top, with the current and provisional pointers set as the
-- release step leaves them. Each guide is about 2 KB of random hex, not
-- 15 to 30 KB, so the local D1 stays near 20 MB: the lookups are by
-- primary key, so the row count is what an index mistake would show.
-- Loaded only into the local D1 that `wrangler dev --local` uses, never
-- into Cloudflare. The inputs keys are 32 hex digits, as in production:
-- printf('%032x', n), so computation n is easy to name in an eval.
WITH RECURSIVE
  runs(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM runs WHERE n < 320),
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
  '{"team":"' || teams.abbr || '","inputs":"' || printf('%032x', runs.n) || '","perf":"' || hex(randomblob(1000)) || '"}'
FROM runs, teams;

-- The pointers: the last kept computation, and a provisional one newer
-- than it (the site route then reads the provisional guide).
INSERT INTO bear_down_odds_current (slot, inputs, set_at)
VALUES (1, printf('%032x', 300), '2026-12-20T18:00:00Z');
INSERT INTO bear_down_odds_provisional (slot, inputs, set_at)
VALUES (1, printf('%032x', 320), '2026-12-21T21:30:00Z');
