# cued/worker

Cued's Cloudflare Worker, `jhr-sv-p1-tf0wmm6e`: it serves
[the app](../web/README.md) and its API on one address, and it alone decides
what anyone may read or change. It is deployed with no
public address, so nobody can reach it yet ([go-live to-do](../issues/mvp-go-live.md)).

- [`src/tables.rs`](src/tables.rs): everything Cued keeps, in its own D1
  database through [product_db](../../product_db/README.md). People are account
  IDs, never emails.
- [`src/app.rs`](src/app.rs): the API, with no Workers code, so `cargo test`
  runs all of it on SQLite with the title sources' recorded answers.
- [`src/glue.rs`](src/glue.rs): sign-in
  ([auth_sdk_token_check](../../auth_sdk/token_check/README.md)), headers,
  the title sources over `fetch`, and the hourly refresh.

- [`src/help.rs`](src/help.rs): feedback, help requests and the owner's
  inbox, from [feedback](../../feedback/README.md).

## Limits

[`src/app/limits.rs`](src/app/limits.rs) holds each person to a share of what
everyone uses in a day, and `wrangler.toml` to so many requests a minute.
Every request to a title source waits its turn in
[one queue](src/app/queue.rs), so a burst never passes a source's limit.

## Routes

Every `/api/` path needs a jimhillr account's token for Cued; without one it
is `401`. It answers for that account alone, and under `/api/partner` for the
one it shares with, whom only [`App::partner`](src/app/pairing.rs) names.

| Route | What it does |
| --- | --- |
| `GET /api/watchlist` | What is left to watch, the latest added first |
| `POST /api/watchlist`, `DELETE /api/watchlist/<id>` | Adds and removes a title |
| `GET /api/search?q=` | Shows and movies by name; asks the sources once a day for the same words |
| `GET /api/titles/<id>` | A show's episodes, or a movie, with your ticks |
| `GET /api/watched`, `POST /api/watched` | What you watched; marks or unmarks an episode, a season, a show or a movie |
| `GET /api/up-next` | [The Up next rule](../docs/plans/2026-12-mvp.md#the-up-next-rule) over your own records |
| `GET /api/partner` | Whether they share, since when, and how many suggestions wait |
| `POST /api/partner/invite`, `DELETE /api/partner/invite` | Makes a link, told once and kept only as a hash, or cancels it |
| `POST /api/partner/invite/check`, `POST /api/partner` | Whether a link works for them, and accepting it |
| `DELETE /api/partner` | Ends sharing for both |
| `GET /api/partner/lists` | The partner's watchlist and what they watched, and the suggestions between the two |
| `POST /api/partner/suggestions`, `POST /api/partner/suggestions/answer` | Suggests a title, and accepts or rejects one |
| `POST /api/partner/together` | Sets or lifts the together-only mark |
| `GET /api/agreement`, `POST /api/agreement` | [What people agree to](../docs/privacy/agreement.toml), and agreeing. Until then whatever keeps or shares something new is `409` |
| `GET /api/export` | Everything kept about them, to download |
| `/api/account/deletion` | Delete, keep or erase the account, through the [shared account service](../../auth_sdk/account_worker/README.md) |
| `POST /api/feedback`, `POST /api/support`, `/read`, `/reply` | Send feedback and ask for help, for anyone |
| `/api/manage/feedback`, `/api/manage/support` | The inbox, for Cued's owner only |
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
