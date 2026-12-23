-- privacy@jimhillr.com requests (design_system decision 0005,
-- src/store.rs). One row per message kept. `closed_at` is set when Jim
-- marks it answered in pane; the daily sweep deletes the row
-- `erase_after` (two years after it was answered). Spam is deleted at
-- once. Cloudflare encrypts D1 at rest.
CREATE TABLE requests (
  id TEXT PRIMARY KEY,
  received_at INTEGER NOT NULL,
  due_at INTEGER NOT NULL,
  -- Who to answer: the SMTP envelope sender, lowercased.
  envelope_from TEXT NOT NULL,
  -- The From header's address and name, as shown in pane.
  from_addr TEXT NOT NULL DEFAULT '',
  from_name TEXT NOT NULL DEFAULT '',
  subject TEXT NOT NULL DEFAULT '',
  message_id TEXT NOT NULL DEFAULT '',
  -- The plain text body, at most 20,000 characters.
  text TEXT NOT NULL DEFAULT '',
  -- The whole message as received, at most 1 MiB.
  raw BLOB,
  raw_size INTEGER NOT NULL,
  -- How the automatic answer went: pending, sent or why not
  -- (src/mail.rs NoReply).
  reply TEXT NOT NULL DEFAULT 'pending',
  closed_at INTEGER,
  closed_as TEXT,
  erase_after INTEGER
);

CREATE INDEX requests_open ON requests (closed_at, due_at);
CREATE INDEX requests_sender ON requests (envelope_from, received_at);
CREATE INDEX requests_received ON requests (received_at);
CREATE INDEX requests_erase ON requests (erase_after);
