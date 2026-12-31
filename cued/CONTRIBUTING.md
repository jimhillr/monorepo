# Contributing to cued

Cued is being built from [the MVP plan](docs/plans/2026-12-mvp.md). So far
it has its rules, in [core/](core/), its title catalog, in
[catalog/](catalog/), its server, in [worker/](worker/CONTRIBUTING.md), and
the app with one person's own list, in [web/](web/CONTRIBUTING.md). The last
two are Cargo workspaces of their own.

To try it: `cd web && mise install && mise run dev`.

## Getting Started

```bash
cd cued
mise install
mise run ci     # fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
```

`cargo kani -p cued_core` runs the proofs in `core/src/verification.rs`
([formal verification](../standards/docs/formal-verification.md)). Tests that
check a requirement start with its ID, such as `cued_005_`. The catalog's
tests read [recorded answers](catalog/tests/data/README.md), never the live
sources.

## Adding to the watchlist

Add a title to the right file in [watchlist/](watchlist/), or start a new
file for a new group, in the format in
[watchlist/README.md](watchlist/README.md).

## Rules for the code

Read [the MVP plan](docs/plans/2026-12-mvp.md) and work its to-dos in
[issues/](issues/README.md) in order. Two rules hold throughout:

- **User trust first** ([user trust](../standards/docs/user-trust.md)):
  what two people watch and read is personal. No tracking, no ads, and no
  sharing a list beyond the two people on it.
- **Never break a vendor's terms** (Jim, 2026-12-12): any movie, show or
  book data we pull in comes from a source whose terms allow it.
