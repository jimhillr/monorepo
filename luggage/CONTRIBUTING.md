# Contributing to luggage

Luggage is off hold for phases 0 and 1 of its
[architecture plan](docs/plans/2026-12-architecture.md#phases) only, at
low priority (Jim, 2026-12-08). Read the plan, the
[decisions](docs/decisions/) and the [threat model](docs/threat.md)
before changing anything, and pick work from [issues/](issues/README.md).
No real person's data goes into luggage before phase 0's public review.

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd luggage
mise install
```

### Build

```bash
mise run build
```

### Test

```bash
mise run test
```

To run every CI check (formatting, linting, build and tests), as CI runs
them:

```bash
mise run ci
```
