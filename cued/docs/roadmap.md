# Cued roadmap

Everything in the first release is built, on a local build: your own list and
Up next, sharing with a partner, download and delete. What is left is putting
it live. Jim
answered the interview on 2026-12-30, and the first release is planned in
[the MVP plan](plans/2026-12-mvp.md). The work is tracked as issue files in [`../issues/`](../issues/README.md).

## Product roadmap

### Now

- The MVP, in the plan's five phases: requirements, the rules and the
  title catalog, your own list with Up next, partners (invite link, each
  other's lists, suggestions, together-only), and what makes it safe to
  open to anyone with a jimhillr account.

### Next

- A second source for film details and posters, if one's terms allow it
  ([decision 0001](decisions/0001-title-data-from-tvmaze-and-wikidata.md)).
  Pictures have to come through our own server: loading them from the source
  would tell it who looked at what.
- Telling you outside the app when your partner suggests a title.

### Later

- Books beside movies and shows; "where to watch" links; sharing with
  more than one person; titles only you can see.

## Technical roadmap

The repo's defaults, as the plan's
[How it is built](plans/2026-12-mvp.md#how-it-is-built) lays out: a Rust
(Dioxus) web app at `cued.jimhillr.com`, a Rust Worker on Cloudflare with
Cued's own D1 database, sign-in through the shared jimhillr account, and
title data from TVmaze and Wikidata kept in our own copy. Cost now, at 5x
and at 100x is in the plan.
