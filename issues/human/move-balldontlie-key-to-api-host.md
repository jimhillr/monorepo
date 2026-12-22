---
id: HUM-30QV
added: 2026-12-22
unblocks: Bear Down live scores on api.bear-down.jimhillr.com (cost decision 0005 point 9)
runbook: standards/docs/runbooks/add-balldontlie-key.md
---

## Requirement

Move the BALLDONTLIE key from the old live Worker to the new one, in one sitting. You chose the move on 2026-12-22 ("Move it, I'll re-paste the key"). Bear Down's live Worker now deploys as `jhr-sv-p1-q190wfq5` on `api.bear-down.jimhillr.com`, and the page reads only that host, so live scores stay off until the key is in the new Worker.

1. In <https://dash.cloudflare.com> > Workers & Pages > `jimhillr-bear-down-live` > Settings > Variables and Secrets, delete `BALLDONTLIE_API_KEY`. The old Worker then stops polling, so the two never share the free plan's 5 requests a minute.
2. Add the key to `jhr-sv-p1-q190wfq5` as the [runbook](../../standards/docs/runbooks/add-balldontlie-key.md) says (type Secret, name `BALLDONTLIE_API_KEY`), copying it from <https://app.balldontlie.io>.

Do it before Sunday 2026-12-27: that is the game day the Worker keeps BALLDONTLIE's real replies for (bear_down/issues/live-recorded-reply-fixture.md). The old Worker is retired in standards/resources.toml and is deleted by hand after 2026-12-29; this file holds that deletion until it is gone.

## Why it can't be automated

Agents never hold or move credentials (decisions 0010 and 0011, secrets/AGENTS.md), and a Worker secret can't be copied from one Worker to another: Cloudflare never shows a secret's value again. BALLDONTLIE has no API that makes or reads keys.

## Runbook

[Add the BALLDONTLIE key to Bear Down's live Worker](../../standards/docs/runbooks/add-balldontlie-key.md)
