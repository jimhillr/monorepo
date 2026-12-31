# What the title sources answered

Read once on 2026-12-31 for the
[title source check](../../../docs/decisions/0001-title-data-from-tvmaze-and-wikidata.md#what-the-sources-hold).
The tests read these files and never the live services. Fields the catalog
doesn't read were dropped; the rest is as it came.

| Files | From | Terms |
| --- | --- | --- |
| `tvmaze-*.json` | [TVmaze](https://www.tvmaze.com), its public API | [CC BY-SA](https://creativecommons.org/licenses/by-sa/4.0/), and so are these files |
| `wikidata-*.json` | [Wikidata](https://www.wikidata.org), its query service, with the queries in [`src/wikidata/`](../../src/wikidata/) | Public domain ([CC0](https://creativecommons.org/publicdomain/zero/1.0/)) |

`tvmaze-show-<id>.json` and `tvmaze-episodes-<id>.json` are the five shows of
[pirate-shows.toml](../../../watchlist/pirate-shows.toml) and Sherlock (335),
which has specials. `wikidata-series.json` holds the two James Bond series and
14 other well-known ones; `wikidata-collections.json` holds three that aren't
series anyone watches in order. `wikidata-film-151904.json` is one film asked
for by its ID, Casino Royale (2006).
