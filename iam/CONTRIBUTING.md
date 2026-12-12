# Contributing to iam

## Getting Started

### Install Toolchain

iam is a docs-only project today: it needs no toolchain beyond mise itself
(see the root AGENTS.md "Dev commands"):

```bash
cd iam
mise install
```

### Build

There is nothing to build yet. The docs are Markdown. The checks the
plan describes are built in the secrets broker, pane and `chores`.

### Test

To run the project's CI task, as CI runs it:

```bash
mise run ci
```

`mise run //:audit` from the repo root checks the repo standards, this
project's README, CONTRIBUTING and user guide included.

## Changing the docs

- Decisions go in `docs/decisions/`, plans in `docs/plans/`, and work
  items as one file each in `issues/`.
- Follow [AGENTS.md](AGENTS.md): a permission change is approved in pane,
  and permissions are declared in the repo, never only in a dashboard.
