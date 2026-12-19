# Add the BALLDONTLIE key to Bear Down's live Worker

- **Kind:** one-time, then on demand (rotate when the key may have leaked)
- **Status:** done 2026-12-13 (Jim added the key; the Worker served live scores that afternoon)
- **Time:** about 5 minutes
- **Cost:** $0. BALLDONTLIE's free plan (signed off by Jim on 2026-12-12,
  [bear_down decision 0015](../../../bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md)).
  The Worker asks at most once every 15 seconds and only in game windows,
  inside the free plan's per-minute limit.

## What it's for

Bear Down's live scoreboard Worker `jimhillr-bear-down-live`
([bear_down/live](../../../bear_down/live/README.md)) reads its score
source's key from the Worker secret `BALLDONTLIE_API_KEY`. Without it the
Worker serves `no_source` and the page shows only the kickoff clock ("In
progress"), so there are no live scores on
<https://bear-down.jimhillr.com>.

## Why a person

BALLDONTLIE has no API that makes accounts or keys: a person signs up,
accepts its terms and copies the key from its dashboard. Agents never hold
or approve credentials (decisions 0010 and 0011), and a key goes straight
into the one secret that reads it (secrets/AGENTS.md).

## Before you start

- An agent has told you `jimhillr-bear-down-live` is deployed (the secret
  needs the Worker to exist).
- Signed in to <https://dash.cloudflare.com> with access to the jimhillr
  account's Workers.

## Steps

Do both steps in one sitting: the key goes from BALLDONTLIE into the Worker
secret and nowhere else (no password manager, note or chat).

1. In one tab open <https://dash.cloudflare.com> > Workers & Pages >
   `jimhillr-bear-down-live` > Settings > Variables and Secrets > **Add**.
   Type **Secret** (never Text: a Text value stays readable in the
   version's settings, and the deploy fails on a `_KEY` binding that isn't
   a Secret), name `BALLDONTLIE_API_KEY`.
2. In another tab sign up for the free plan at <https://app.balldontlie.io>
   (or sign in), copy the API key from the dashboard, paste it into the
   secret's value and press **Deploy**. Close the BALLDONTLIE tab.

## Where secrets go

`BALLDONTLIE_API_KEY`: only the Worker secret on `jimhillr-bear-down-live`.
Its rotation is listed as the `balldontlie-api-key` setting in
[standards/settings.toml](../../settings.toml).

## Verify

Tell the thread "done". During a game window
<https://bear-down-live.jimhillr.com/live/scoreboard.json> (or
<https://jimhillr-bear-down-live.jim-hill-r.workers.dev/live/scoreboard.json>)
says `"source":"balldontlie"` and `"state":"live"` with this week's games,
and the game cards on <https://bear-down.jimhillr.com> show the score,
quarter and clock with "Live scores updated … from BALLDONTLIE". Outside a
game window the file says `idle`. If it says `no_source`, the secret's name
is wrong; if `stale`, the key was refused (the Worker logs only the
source's own failure).

## Undo or rotate

To rotate: on the BALLDONTLIE dashboard make a new key (or regenerate it),
then in the same sitting **edit** `BALLDONTLIE_API_KEY` on the Worker with
the new value and deploy, and delete the old key at BALLDONTLIE. To turn
live scores off, delete the secret: the Worker goes back to `no_source` and
the page to the kickoff clock.
