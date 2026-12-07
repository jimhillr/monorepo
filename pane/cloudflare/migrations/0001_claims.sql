-- The claims API's tables (pane decision 0002), in pane's segment of the
-- shared jimhillr-store database: every table here starts with `pane_`. A holder is anyone who
-- stakes a claim: an agent session, a person in pane, or a tool. Each
-- holder has a lease that lapses without a heartbeat; a holder holds at
-- most one claim, on a project and optionally one item (an issue file).
CREATE TABLE pane_claim_holders (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('agent', 'person', 'tool')),
  label TEXT NOT NULL,
  link TEXT NOT NULL DEFAULT '',
  started INTEGER NOT NULL,
  last_seen INTEGER NOT NULL,
  lease_secs INTEGER NOT NULL
);

CREATE TABLE pane_claims (
  holder_id TEXT PRIMARY KEY REFERENCES pane_claim_holders (id) ON DELETE CASCADE,
  project TEXT NOT NULL,
  item TEXT NOT NULL DEFAULT '',
  claimed_at INTEGER NOT NULL
);

CREATE INDEX pane_claims_project ON pane_claims (project);
CREATE INDEX pane_claim_holders_expiry ON pane_claim_holders (last_seen, lease_secs);
