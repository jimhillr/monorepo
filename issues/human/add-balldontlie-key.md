---
id: HUM-MZX7
added: 2026-12-13
unblocks: live scores on bear-down.jimhillr.com (BEAR-015)
runbook: standards/docs/runbooks/add-balldontlie-key.md
---

## Requirement

Make a free BALLDONTLIE account and paste its API key straight into the Worker secret BALLDONTLIE_API_KEY on jimhillr-bear-down-live, in one sitting, once an agent says the Worker is deployed, and keep it nowhere else (secrets/AGENTS.md). Until then the Worker serves no_source and the page shows the kickoff clock only.

## Why it can't be automated

BALLDONTLIE has no API that creates accounts or keys: a person signs up and accepts its terms in its dashboard, and agents never hold or approve credentials (decisions 0010 and 0011).

## Runbook

[Add the BALLDONTLIE key to Bear Down's live Worker](../../standards/docs/runbooks/add-balldontlie-key.md)
