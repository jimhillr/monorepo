# 0001. Title data comes from TVmaze for shows and Wikidata for films

- Status: Accepted. Jim chose the sources on a question card on
  2026-12-30 and approved the pull request that added this on 2026-12-31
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
against the live services then; [what the sources hold](#what-the-sources-hold)
is what a check found the day after.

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

## What the sources hold

Read once on 2026-12-31, before the catalog was built on them. The answers
are the test files in
[`cued/catalog/tests/data/`](../../catalog/tests/data/README.md).

**Shows (TVmaze).** All five shows in
[pirate-shows.toml](../../watchlist/pirate-shows.toml) are there with the
number of seasons the file gives, and every one of their 89 episodes has a
release date. Specials have a season and no episode number, which is how the
rules tell them apart. One difference: TVmaze says "Pirates: Behind the
Legends" first aired in 2024, and the file says 2021.

**Films (Wikidata).** All 27 films in
[bond-movies.toml](../../watchlist/bond-movies.toml) are in the James Bond
series, numbered in order and dated. So are the films of 13 other well-known
series, among them Back to the Future, The Lord of the Rings, The Dark
Knight, The Matrix, Toy Story, The Godfather and Indiana Jones. The Alien
films are all there with dates and no numbers. None of the 15 lacks a film,
against the one in ten that would have reopened this record.

What Wikidata gets wrong for us, and what the catalog does about it:

| Gap | What the catalog does |
| --- | --- |
| Whole studios and characters count as film series: Walt Disney's 66 animated films, Studio Ghibli's 23, 42 Batman films | Leaves those three out by name, and any series of more than 40 films. A collection of fewer films that we haven't met would still put them all in Up next |
| Shared universes such as Marvel's count too | Leaves out what Wikidata marks as a shared universe or a brand, so one Marvel film doesn't suggest 45 more. |
| Extras sit in a series with no number: a theme park ride in Back to the Future, a short in Toy Story, and two later Lord of the Rings films | When at least two films are numbered, only the numbered ones count |
| Some series have no numbers, such as Alien | Goes by release date |
| Two films share a number: Lightyear and Toy Story 5 | The one released first comes first |
| A film has many dates, one a country, and some give only a year | Takes the earliest. A year alone counts from its last day, so nothing is suggested before it is out |
| The Hobbit films share a longer series with The Lord of the Rings | Nothing. Someone who saw one of the three Rings films is offered the Hobbit films too |

### Limits

The session that did the check could not open the sources' own pages on
their terms, so these come from web search excerpts of the pages linked,
2026-12-31, and should be read again before go-live:

- **TVmaze**: 20 calls every 10 seconds per address; more get status 429.
- **Wikidata's query service**: 60 seconds a query, 60 seconds of computing a
  minute for each client, and 5 queries at once per address. A client that
  ignores 429 is banned for a while
  ([manual](https://www.mediawiki.org/wiki/Wikidata_Query_Service/User_Manual)).
- **Wikimedia's other APIs**: 10 requests a minute for a client that doesn't
  say who runs it, 200 for one that does
  ([limits](https://www.mediawiki.org/wiki/Wikimedia_APIs/Rate_limits)). The
  check itself was told to wait 9 seconds after about 12 quick searches
  there, so the catalog searches inside the query service, in one request.

The catalog asks TVmaze at most 20 times in 10 seconds and Wikidata at most
10 times a minute. Every request waits its turn in one queue kept in Cued's
database (`worker/src/app/queue.rs`), so this holds however many people search
at once; someone who would wait over 10 seconds is told which source is busy.
When either says stop, it asks that one nothing for as
long as it says, and the search tells the person which source didn't answer.
It names itself to both, and the Worker will give Cued's own address as the
contact.

## Downsides

- **Film posters will often be missing.** Wikidata has few pictures we may
  use. A film shows as its name and year.
- **Film series in Wikidata are edited by volunteers.** A series can be
  missing a film or have none recorded. The Bond films and 14 other
  well-known series were whole when [checked](#what-the-sources-hold);
  lesser-known ones were not.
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
| 100x | 200 | $0 | Our own cap of 10 Wikidata requests a minute, then TVmaze's 20 calls per 10 seconds per IP, during a burst of new searches, when some people are asked to try again; served from our copy otherwise | None: the search queue is built |

TVmaze's paid tiers are $250 and $500 a month (its plans page) and are
not needed while searches are cached.
