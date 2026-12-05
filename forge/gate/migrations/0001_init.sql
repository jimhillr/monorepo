-- The gate's local D1 (forge/gate). Phase 0 runs only under `wrangler dev`,
-- so this database lives in .wrangler/state and is never deployed.

-- The latest verdict for each change, keyed by host project and head SHA.
CREATE TABLE verdicts (
  project TEXT NOT NULL,
  sha TEXT NOT NULL,
  change INTEGER NOT NULL,
  approved INTEGER NOT NULL,
  verdict TEXT NOT NULL,
  posted TEXT,
  updated_at TEXT NOT NULL,
  PRIMARY KEY (project, sha)
);

-- One row per write to a host, for the gate's hourly write budget.
CREATE TABLE writes (
  at INTEGER NOT NULL,
  what TEXT NOT NULL
);

-- Set when a host answers 429: the gate makes no writes until it is cleared.
CREATE TABLE stops (
  host TEXT PRIMARY KEY,
  reason TEXT NOT NULL,
  at INTEGER NOT NULL
);
