# Contributing to deploy

## Getting Started

### Install Toolchain

This folder is docs, so it needs no toolchain beyond mise itself (see the root
AGENTS.md "Dev commands"). The code is in [service](service/CONTRIBUTING.md),
which has its own guide.

```bash
cd deploy
mise install
```

### Build

There is nothing to build yet. The docs are Markdown.

### Test

To run the project's CI task, as CI runs it:

```bash
mise run ci
```

`mise run //:audit` from the repo root checks the repo standards, this
project's README, CONTRIBUTING and user guide included.

## Changing the docs

- Decisions go in `docs/decisions/`, plans in `docs/plans/`, and work items
  as one file each in `docs/issues/` (human tasks in `docs/issues/human/`).
- Follow the root AGENTS.md: "risk" means only risk to end users.
