# cued/worker

Cued's Cloudflare Worker, `jhr-sv-p1-tf0wmm6e`: it serves
[the app](../web/README.md) and its API on one address, and it alone decides
what anyone may read or change. It isn't deployed yet
([go-live to-do](../issues/mvp-go-live.md)).

- [`src/tables.rs`](src/tables.rs): everything Cued keeps, in its own D1
  database through [product_db](../../product_db/README.md). People are account
  IDs, never emails.
- [`src/app.rs`](src/app.rs): the API, with no Workers code, so `cargo test`
  runs all of it on SQLite with the title sources' recorded answers.
- [`src/glue.rs`](src/glue.rs): sign-in
  ([auth_sdk_token_check](../../auth_sdk/token_check/README.md)), headers,
  the title sources over `fetch`, and the hourly refresh.

## Routes

Every `/api/` path needs a jimhillr account's token for Cued and answers for
that account alone; without one it is `401`.

| Route | What it does |
| --- | --- |
| `GET /api/watchlist` | What is left to watch, the latest added first |
| `POST /api/watchlist`, `DELETE /api/watchlist/<id>` | Adds and removes a title |
| `GET /api/search?q=` | Shows and movies by name; asks the sources once a day for the same words |
| `GET /api/titles/<id>` | A show's episodes, or a movie, with your ticks |
| `GET /api/watched`, `POST /api/watched` | What you watched; marks or unmarks an episode, a season, a show or a movie |
| `GET /api/up-next` | [The Up next rule](../docs/plans/2026-12-mvp.md#the-up-next-rule) over your own records |
| `/livez`, `/readyz`, `/startupz`, `/healthz`, `/infoz` | Health, for anyone |

The bodies are in [`../wire`](../wire/src/lib.rs). A title that leaves the
watchlist because it is watched keeps its row, so undoing the tick brings it
back.

## The copy of the title sources

A title is read from TVmaze or Wikidata the first time anyone opens, adds or
marks it. After that every page reads Cued's copy, so they work while a
source is down. The hourly cron reads a few titles again when due: a running
show daily, a film series weekly, a finished show monthly.

See [CONTRIBUTING.md](CONTRIBUTING.md) to work on it.
