# Contributing to gypsy

Gypsy is a placeholder: there is no app and no code yet, only its docs,
issue files and the [places](places/) file format. Its tasks come from
`standards/tasks/docs.toml`, so `mise run ci` checks nothing for now.

## Getting Started

```bash
cd gypsy
mise install
mise run ci
```

## Adding places

Add a place to a file in [places/](places/), in the format in
[places/README.md](places/README.md). Keep people's full names, home
addresses and private album links out of the repo: the repo is not the
place for personal data.

## Before building anything

Work the open questions in [issues/](issues/) first, starting with the
interview with Jim. Two rules hold for every answer:

- **User trust first** ([user trust](../standards/docs/user-trust.md)):
  where people went, when, and who with is personal. No tracking, no ads,
  and nothing shared beyond the people on a map.
- **Never break a vendor's terms** (Jim, 2026-12-12): map tiles, place
  search and photo services are used only as their terms allow.

When the app is designed, swap the docs tasks for the shared task file that
fits its stack (`standards/tasks/`), write `docs/requirements.md`, record
choices as decisions in `docs/decisions/`, and redo `docs/threat.toml` and
`docs/cost.toml`.
