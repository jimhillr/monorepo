# watch-freshness.json

What in the "cheapest way to watch" data (BEAR-013) is out of date on the
day the site was built. `bear_down freshness` writes it into the site at
`/watch-freshness.json` in every release build, and two `cd` evals in
[evals.toml](../evals.toml) fail while either list is not empty. Nightly CD
rebuilds the site every day with that day's nflverse schedule, so a price
nobody rechecked or a game nobody gave an outlet shows up within a day,
and the eval triage turns it into an issue file
([plan](plans/2026-12-cheapest-way-to-watch.md#keeping-it-right)). The
code is [cli/src/freshness.rs](../cli/src/freshness.rs) and
[core/src/watch/freshness.rs](../core/src/watch/freshness.rs); change them
and this file together.

The page doesn't read it. It is one line of compact JSON, so the evals can
look for `"stale_offers":[]`:

```json
{"format":"bear-down-watch-freshness/1","checked_on":"2026-12-13","season":2026,"in_season":true,"max_price_age_days":45,"stale_offers":[],"games_without_outlet":[]}
```

| Field | Meaning |
| --- | --- |
| `format` | Always `bear-down-watch-freshness/1`. |
| `checked_on` | The UTC day of the build, `YYYY-MM-DD`. |
| `season` | The latest season in the schedule. |
| `in_season` | From 14 days before that season's first game until its last game is played. Out of season both lists are empty. |
| `max_price_age_days` | 45: the oldest a price may be in season. |
| `stale_offers` | Each offer in `data/watch/services.toml` checked more than 45 days ago, oldest first: `id`, `checked` (`YYYY-MM-DD`) and `age_days`. |
| `games_without_outlet` | The nflverse ids of regular-season games still to be played that neither `data/broadcasts/<season>.toml` nor the Sunday afternoon rule gives an outlet, in date order. Week 18 games count once every week 17 game is played, and then need an entry in the season file. |

## Fixing a miss

- **A stale offer:** recheck the price on the offer's `source` (the
  vendor's own page where there is one) and update `price_cents`, `note`
  and `checked`.
- **A game without an outlet:** add it to the season file with its outlets
  and a `source`. A whole new season with no file yet fails on every
  non-Sunday-afternoon game until `data/broadcasts/<season>.toml` exists
  (and `bear_down_core::watch` reads it).
