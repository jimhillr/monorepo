# Contributing to forge

## Getting Started

### Install Toolchain

forge is a Rust project (the `forge` admin CLI and the gate Worker in
`gate/`). mise installs the Rust toolchain it pins (see the root AGENTS.md
"Dev commands"):

```bash
cd forge
mise install
```

### Build

```bash
mise run build
```

### Test

To run the project's CI task (fmt, clippy and tests), as CI runs it:

```bash
mise run ci
```

`mise run //:audit` from the repo root checks the repo standards, this
project's README, CONTRIBUTING and user guide included.

## Changing the docs

- Decisions go in `docs/decisions/`, plans in `docs/plans/`, and work items
  as one file each in `docs/issues/` (human tasks in `docs/issues/human/`).
- Follow the root AGENTS.md: "risk" means only risk to end users.
