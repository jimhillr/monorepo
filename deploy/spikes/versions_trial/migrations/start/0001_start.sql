-- One row per cron run: which version ran it, and on what schedule.
CREATE TABLE cron_runs (
  id INTEGER PRIMARY KEY,
  version TEXT NOT NULL,
  cron TEXT NOT NULL,
  at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
INSERT INTO items (name) VALUES ('first');
