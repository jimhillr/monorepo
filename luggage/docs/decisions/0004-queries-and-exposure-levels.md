# luggage 0004. Queries run on the device; a store sees more only at named, opt-in exposure levels

- Status: Proposed (waiting on Jim)
- Date: 2026-12-07
- Asked by: Jim (project thread, 2026-12-07: "We should talk about
  technical performance. SQL is pretty performant because it has access
  to all the data. There might be some tradeoffs there, but I think it
  might be okay to expose the keys of data, just not the data itself so
  that we can build some SQL support or something similar based on keys
  even if the data itself is encrypted (there will be a ton of design
  trade-offs in this space, but we can't sacrifice privacy without being
  explicit about it).")
- Plan: [2026-12-architecture.md](../plans/2026-12-architecture.md#11-queries-and-performance)
- Builds on: [0001](0001-sealed-closet-on-dumb-lockers.md),
  [user trust](../../../standards/docs/user-trust.md),
  the [SQLite store issue](../../../reliability/issues/sqlite-store-port.md)

## Context

Decision 0001 makes a locker a store that can't read or compute, which
is what makes it replaceable and blind. It also means a locker can't
answer a query. SQL is fast because the database sits beside plain data,
and in luggage only the person's device does. Jim is open to showing a
store the keys of the data (which record, which kind, which fields),
with values still sealed, to get SQL-style queries, as long as every
privacy trade is explicit. We read "keys" as those identifying parts, not
cryptographic keys.

## Decision (proposed)

1. **The default is level 0: everything sealed, and queries run on the
   device** over a local SQLite index built from tags and chosen fields.
   Trolley gives apps SQL over the cubes they were granted. This leaks
   nothing.
2. **A store may see more only through named exposure levels,** each
   with a fixed list of what it leaks: 1 blind keys (keyed hashes), 2
   open keys (definition ids, field names, cube ids and times in the
   clear), 3 open index fields (plain values of fields a definition marks
   low-sensitivity). The table is in the
   [plan](../plans/2026-12-architecture.md#exposure-levels).
3. **Levels above 0 are opt-in three times over:** the cube definition
   permits a highest level, the person turns it on for one store, and the
   app shows what that store can then see (LUGG-108). Nothing above 0 is
   ever a default.
4. **Fields marked personal or special never go above level 1.**
5. **Exposed keys live in a separate query store,** a SQLite-style
   database behind the SQLite store port, not in a locker. The locker
   port stays four calls, so decision 0001 holds unchanged for anyone who
   doesn't opt in.
6. **The recommended way to get server-side SQL is a query store on the
   person's own machine,** which can run at any level with no privacy
   cost, with vendors holding sealed backups.
7. **No encryption scheme that searches or orders sealed values on a
   vendor's server.** What is exposed is exposed in the open or as a
   keyed hash, and said so.
8. **Performance is measured, not assumed:** phase 1 adds performance
   evals for sealing, first sync, local queries and mirroring.

## Options

Money is ours a month at now, 5x and 100x. A person's own stores are
their cost.

| Option | What | Server-side queries | What a vendor learns | Money now / 5x / 100x | Effort |
| --- | --- | --- | --- | --- | --- |
| A. Device only, no levels | Level 0 always | None | Size and timing | $0 / $0 / $0 | 3 to 4 sessions for the local index |
| **B. Device by default, named opt-in levels on a separate query store (recommended)** | This decision | Exact match and joins at 1, structure at 2, ranges on chosen fields at 3 | Only what the chosen level lists | $0 / $0 / $0 | A, plus 6 to 8 for the query store port and levels |
| C. Keys always in the open | Level 2 for everyone | Good | What kinds of data every person has, how much and when | $0 / $0 / $0 | 4 to 5 |
| D. Searchable or order-preserving encryption | Values "encrypted" but queryable | Good | More than it claims: published attacks recover values from access and order patterns | $0 / $0 / $0 | 15 or more, plus new cryptography to review |
| E. Our own service holds a plain index | A hosted database of everyone's keys | Best | We learn everything in the index, and so does anyone who breaks us | $0 / $0 / D1 past its free plan | 8 to 10 |

A is safest and is what B does until someone opts in. C makes Jim's
trade for everyone silently. D hides the trade, which is the one thing
he ruled out. E makes us the vendor to distrust.

## Consequences

- Cube definitions gain a "highest exposure level" and per-field
  index notes, reviewed like code.
- A second port, the query store, with its own conformance suite that
  checks a store at level N holds nothing above level N.
- The app needs a plain screen per store: what this store can see.
- The [threat model](../threat.md) lists what each level leaks
  (LUGG-T38 to T40).

## Downsides

- **Levels 1 to 3 are real leaks,** chosen knowingly. Level 1's hashes
  still show which rows share a value and how often each is read, and
  common values can be guessed from frequency.
- **A leak can't be taken back.** Turning a level off stops new exposure
  only.
- **Two ports instead of one,** and more for a person to understand. Most
  people should never see the choice.
- **A thin client with no homelab** gets slower queries at level 0, or
  has to accept a level.
- **Our performance figures are estimates** until phase 1 measures them.

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27, none on luggage | $0 | None | 3 to 4 sessions for the local index in phase 1; 6 to 8 for the query store, after phase 2 |
| 5x | 135, about 1,000 people | $0: query stores are people's own | A person's own D1 or libSQL plan | About a session a quarter |
| 100x | 2,700, about 100,000 people | $0 | The same, per person | A session a month on definitions' index notes |

## Questions for Jim

1. Accept B? Recommended: yes ($0 at every scale). It reads "expose the
   keys" as an opt-in per store, never the default.
2. Is "keys" right as "which record, which kind, which fields", with
   plain values only at level 3 for low-sensitivity fields?
