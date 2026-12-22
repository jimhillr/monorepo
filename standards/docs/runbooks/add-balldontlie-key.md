# Add the BALLDONTLIE key to Bear Down's live Worker

- **Kind:** one-time, then on demand (rotate when the key may have leaked,
  or when the live Worker is replaced)
- **Status:** done 2026-12-13 for the first Worker; Jim made a new key
  named `jhr-sv-p1-q190wfq5` on 2026-12-22 for the Worker on
  `api.bear-down.jimhillr.com`, which replaced it, and revoked the old key
  ([human task](../../../issues/human/move-balldontlie-key-to-api-host.md))
- **Time:** about 5 minutes
- **Cost:** $0. BALLDONTLIE's free plan (signed off by Jim on 2026-12-12,
  [bear_down decision 0015](../../../bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md)).
  The Worker asks at most once every 15 seconds and only in game windows,
  inside the free plan's per-minute limit (5 a minute).

## What it's for

Bear Down's live scoreboard Worker `jhr-sv-p1-q190wfq5`
([bear_down/live](../../../bear_down/live/README.md); its name is a
resource ID, [its record](../../../bear_down/docs/resources/jhr-sv-p1-q190wfq5.toml))
reads its score source's key from the Worker secret
`BALLDONTLIE_API_KEY`. Without it the Worker serves `no_source` and the
page shows only the kickoff clock ("In progress"), so there are no live
scores on <https://bear-down.jimhillr.com>.

## Why a person

BALLDONTLIE has no API that makes accounts or keys: a person signs up,
accepts its terms and copies the key from its dashboard. Agents never hold
or approve credentials (decisions 0010 and 0011), and a key goes straight
into the one secret that reads it (secrets/AGENTS.md).

## Before you start

- An agent has told you `jhr-sv-p1-q190wfq5` is deployed (the secret
  needs the Worker to exist).
- Signed in to <https://dash.cloudflare.com> with access to the jimhillr
  account's Workers.

## Steps

Do both steps in one sitting: the key goes from BALLDONTLIE into the Worker
secret and nowhere else (no password manager, note or chat). Only one
Worker may hold the key at a time: two pollers on one free key would go
over its 5 requests a minute.

1. In one tab open <https://dash.cloudflare.com> > Workers & Pages >
   `jhr-sv-p1-q190wfq5` > Settings > Variables and Secrets > **Add**.
   Type **Secret** (never Text: a Text value stays readable in the
   version's settings, and the deploy fails on a `_KEY` binding that isn't
   a Secret), name `BALLDONTLIE_API_KEY`.
2. In another tab sign in at <https://app.balldontlie.io> (or sign up for
   the free plan), make a new API key named after the Worker,
   `jhr-sv-p1-q190wfq5` (one key per workload, named after it:
   [secrets decision 0006](../../../secrets/docs/decisions/0006-one-key-per-workload-named-after-it.md)),
   copy it, paste it into the secret's value and press **Deploy**. Close
   the BALLDONTLIE tab.

## Where secrets go

`BALLDONTLIE_API_KEY`: only the Worker secret on `jhr-sv-p1-q190wfq5`.
Its rotation is listed as the `balldontlie-api-key` setting in
[standards/settings.toml](../../settings.toml).

## Verify

Tell the thread "done". During a game window the game cards on
<https://bear-down.jimhillr.com> show the score, quarter and clock with
"Live scores updated … from BALLDONTLIE". Outside a game window, check
that Variables and Secrets on the Worker lists `BALLDONTLIE_API_KEY` as
type Secret. If the cards say no live scores during a game,
the secret's name is wrong or the key was refused (the Worker logs only
the source's own failure).

## Undo or rotate

To rotate: on the BALLDONTLIE dashboard make a new key named after the
Worker that will hold it (or regenerate it),
then in the same sitting **edit** `BALLDONTLIE_API_KEY` on the Worker with
the new value and deploy, and delete the old key at BALLDONTLIE. To turn
live scores off, delete the secret: the Worker goes back to `no_source` and
the page to the kickoff clock.
