# 0001. Title data comes from TVmaze for shows and Wikidata for films

- Status: Proposed. Jim chose the sources on a question card on
  2026-12-30; he has yet to approve the pull request that adds this
- Date: 2026-12-30
- Deciders: Jim
- Plan: [the Cued MVP](../plans/2026-12-mvp.md)

## Context

Cued records what a person watched by episode and suggests what is left
of a show or a film series they started (answers 3 and 4 in the
[plan](../plans/2026-12-mvp.md#what-jim-decided)). So it needs, for any
title a person types: a show's seasons and episodes with release dates,
and which film series a film belongs to and in what order.

Two things narrow the choice:

- Cued is open to anyone with a jimhillr account (answer 12), and the app
  suite takes sponsorships. A source that bars use that earns money is
  out, and we never pick a source whose terms forbid our use (Jim,
  2026-12-12).
- Every SaaS-dependent part is designed for two SaaS seats and one
  self-hosted ([vendor redundancy](../../../reliability/docs/vendor-redundancy.md)).

## Options

Terms were read on 2026-12-30 from the pages linked. Nothing was tried
against the live services; that is the
[first build to-do](../../issues/mvp-check-title-sources.md).

| Option | Covers | Terms | Money | Jim's part | Claude Code effort |
| --- | --- | --- | --- | --- | --- |
| **A. TVmaze and Wikidata** (chosen) | Shows, seasons and episodes from TVmaze; films and film series ("part of the series") from Wikidata | TVmaze: CC BY-SA, free at 20 calls per 10 seconds per IP ([plans](https://www.tvmaze.com/api/plans)); staff say paid use is fine with credit ([forum](https://www.tvmaze.com/threads/6552/using-posters-and-data-from-tvmaze-api-on-a-commercial-website)). Wikidata: public domain data, no key | $0 now, at 5x and at 100x | None | Two adapters and a join: about 2 sessions |
| B. TMDB | Everything, with posters | Free only for non-commercial use with credit; earning from it needs a written agreement ([terms](https://www.themoviedb.org/api-terms-of-use), [FAQ](https://developer.themoviedb.org/docs/faq)) | $0 while Cued earns nothing; a paid agreement after (price unknown) | Sign up for a key; later negotiate | One adapter: about 1 session |
| C. Ask TMDB first | As B | As B, pending their answer | $0 | Send a note and wait | As B, later |

## Decision

1. **Shows come from TVmaze, films and film series from Wikidata**, behind
   one catalog port in `cued/catalog`, so a source can be swapped without
   touching the rules or the pages.
2. **Cued keeps its own copy** of every title it has looked up, in its own
   database, with each row's source and ID. Pages and the Up next rule read
   that copy. The Worker asks a source only for a new search and to
   refresh shows that are still running, at most once a day each.
3. **Credit is shown** wherever the data is: "Show data from TVmaze" with
   a link on each show, "Film data from Wikidata" on each film, and both
   under Account.
4. **The seats.** Shows: TVmaze first, Wikidata second (it has seasons and
   episodes for well-known shows), our copy as the self-hosted seat.
   Films: Wikidata first, our copy as the self-hosted seat, and **no
   second SaaS seat**, because the other free film sources bar use that
   earns money. An admin can correct or add a title by hand in our copy.
5. **TMDB is not used.** If Cued is ever certain to earn nothing, or Jim
   signs an agreement with TMDB, a new record can add it as an adapter.

## Downsides

- **Film posters will often be missing.** Wikidata has few pictures we may
  use. A film shows as its name and year.
- **Film series in Wikidata are edited by volunteers.** A series can be
  missing a film or have none recorded. The first to-do measures this on
  the Bond films and ten well-known trilogies before anything is built on
  it; if it fails, this record is reopened.
- **Share-alike.** TVmaze's licence is CC BY-SA. What keeping a copy in our
  database asks of us beyond credit is not settled here and has not been
  read by a lawyer.
- **Two sources to join.** A search asks both and shows one list. The same
  title can't come from both, since one has only shows and we ask the
  other only for films.

## Cost at scale

Scale is people using Cued.

| Scale | People | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 2 | $0 | None near | About 2 sessions to build both adapters |
| 5x | 10 | $0 | None near | None |
| 100x | 200 | $0 | TVmaze, 20 calls per 10 seconds per IP, during a burst of new searches; served from our copy otherwise | One PR for a search queue |

TVmaze's paid tiers are $250 and $500 a month (its plans page) and are
not needed while searches are cached.
