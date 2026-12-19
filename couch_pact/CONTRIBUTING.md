# Contributing to couch_pact

Couch Pact is a placeholder: there is no app and no code yet, only its
docs, issue files and a starter watchlist in TOML. Its tasks come from
`standards/tasks/docs.toml`, so `mise run ci` checks nothing for now.

## Getting Started

```bash
cd couch_pact
mise install
mise run ci
```

## Adding to the watchlist

Add a title to the right file in [watchlist/](watchlist/), or start a new
file for a new group, in the format in
[watchlist/README.md](watchlist/README.md).

## Before building anything

Work the open questions in [issues/](issues/) first, starting with the
interview with Jim. Two rules hold for every answer:

- **User trust first** ([user trust](../standards/docs/user-trust.md)):
  what two people watch and read is personal. No tracking, no ads, and no
  sharing a list beyond the two people on it.
- **Never break a vendor's terms** (Jim, 2026-12-12): any movie, show or
  book data we pull in comes from a source whose terms allow it.

When the app is designed, swap the docs tasks for the shared task file that
fits its stack (`standards/tasks/`), write `docs/requirements.md`, record
choices as decisions in `docs/decisions/`, and redo `docs/threat.toml` and
`docs/cost.toml`.
