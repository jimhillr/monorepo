# Couch Pact roadmap

A placeholder (2026-12-19). The [mission](mission.md) is a first draft, and
nothing is built. The work is tracked as issue files in
[`../issues/`](../issues/).

## Product roadmap

### Now

- The first titles, as repo files: pirate shows and the James Bond films
  ([watchlist](../watchlist/), Jim, 2026-12-18).
- Interview Jim on its purpose and design
  ([issue](../issues/interview-jim-on-purpose-and-design.md)).
- Choose where title details (year, seasons, cover) come from
  ([issue](../issues/choose-title-data-source.md)).

### Next

- Write `docs/requirements.md` from the answers, with Jim's approval.
- A first slice: two people sign in, share one list, add a title,
  "save it for us", and tick off seasons.

### Later

- Books beside movies and shows; "where to watch" links; more than two
  people on a list.

## Technical roadmap

Nothing is chosen yet. Follow the repo's defaults: a Rust web app on
Cloudflare at `<name>.jimhillr.com`, sign-in through the shared jimhillr
account, data in files before any database
([files before databases](../../AGENTS.md)), and a cost estimate now, at
5x and at 100x before the first deploy
([cost at scale](../../standards/docs/cost.md)).
