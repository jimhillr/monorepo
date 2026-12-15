# Contributing to unwalled

Unwalled is a placeholder: there is no app and no code yet, only
its docs and issue files. Its tasks come from `standards/tasks/docs.toml`,
so `mise run ci` checks nothing for now.

## Getting Started

```bash
cd unwalled
mise install
mise run ci
```

## Before building anything

Work the open questions in [issues/](issues/) first, starting with the
interview with Jim. Two rules hold for every answer:

- **Never break a publisher's or vendor's terms** (Jim, 2026-12-12). We
  link to articles; we don't republish them, scrape what a site's terms or
  `robots.txt` forbid, or help anyone around a paywall.
- **User trust first** ([user trust](../standards/docs/user-trust.md)): no
  tracking of what a reader clicks beyond what they agree to.

When the app is designed, swap the docs tasks for the shared task file that
fits its stack (`standards/tasks/`), write `docs/requirements.md`, record
choices as decisions in `docs/decisions/`, and redo `docs/threat.toml` and
`docs/cost.toml`.
