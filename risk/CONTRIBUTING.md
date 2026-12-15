# Contributing to risk

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd risk
mise install
```

### Build

```bash
mise run build
```

### Test

```bash
mise run test   # unit tests for both crates
mise run ci     # fmt, clippy, build and tests, as CI runs them
```

`mise run //:audit` from the repo root checks the repo standards, this
project's README, CONTRIBUTING and user guide included.

### Run

```bash
cargo run -p risk_cli -- check
```

## Adding a rule

Put the rule in `model/src/rules.rs` as a pure function over parsed files,
give it a `Code` in `model/src/finding.rs`, add a unit test that shows it
firing and not firing, and add it to the table in
`standards/docs/security.md`.

## Changing the docs

- Decisions go in `docs/decisions/`, plans in `docs/plans/`, and work items
  as one file each in `issues/` (human tasks in the root `issues/human/`).
- Follow the root AGENTS.md: "risk" means only risk to end users.
