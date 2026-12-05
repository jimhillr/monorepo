# Contributing to operate

## Getting Started

### Install Toolchain

operate is a docs-only project today: it needs no toolchain beyond mise itself
(see the root AGENTS.md "Dev commands"):

```bash
cd operate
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

- Decisions go in `docs/decisions/`, runbooks in `docs/runbooks/`, incident records in `docs/incidents/`, and work items
  as one file each in `docs/issues/` (human tasks in `docs/issues/human/`).
- Follow the root AGENTS.md: "risk" means only risk to end users.
