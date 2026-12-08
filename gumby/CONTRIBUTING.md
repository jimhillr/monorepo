# Contributing to gumby

Gumby is a placeholder: there is no app and no code yet, only its docs and
issue files. Its tasks come from `standards/tasks/docs.toml`, so
`mise run ci` checks nothing for now.

## Getting Started

```bash
cd gumby
mise install
mise run ci
```

## Before building anything

Work the [interview issue](issues/interview-jim-on-purpose-and-design.md)
first. The app's purpose, its first features and its look come from Jim's
answers, recorded in [mission.md](docs/mission.md) and
[roadmap.md](docs/roadmap.md). When the app is designed, swap the docs tasks
for the shared task file that fits its stack (`standards/tasks/`), write
`docs/requirements.md` and redo `docs/threat.toml` and `docs/cost.toml`.
