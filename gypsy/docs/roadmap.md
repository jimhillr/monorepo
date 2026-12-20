# Gypsy roadmap

A placeholder (2026-12-20). The [mission](mission.md) is a first draft, and
nothing is built. The work is tracked as issue files in
[`../issues/`](../issues/).

## Product roadmap

### Now

- The [places](../places/) file format: places, things to do, and visits
  with a date, who went and an album link.
- Interview Jim on its purpose and design
  ([issue](../issues/interview-jim-on-purpose-and-design.md)).
- Choose where the map and place search come from
  ([issue](../issues/choose-map-and-place-data.md)).
- Decide how photo album links stay private
  ([issue](../issues/keep-album-links-private.md)).

### Next

- Write `docs/requirements.md` from the answers, with Jim's approval.
- A first slice: people sign in, share one map, drop a pin or add a row
  in the table view ([interface](mission.md#interface)), and log a
  visit with a date, who went and an album link.

### Later

- Filters (been there, not yet, near me); trips that group several pins;
  more than one map per person. Ideas, not promises.

## Technical roadmap

Nothing is chosen yet. Follow the repo's defaults: a Rust web app on
Cloudflare at `<name>.jimhillr.com`, sign-in through the shared jimhillr
account, data in files before any database
([files before databases](../../AGENTS.md)), and a cost estimate now, at
5x and at 100x before the first deploy
([cost at scale](../../standards/docs/cost.md)). It may share a lot with
[Cued](../../cued/): both are a shared list of things to do together,
with who and when.
