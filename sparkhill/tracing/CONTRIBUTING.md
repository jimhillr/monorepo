# Contributing to sparkhill_tracing

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd sparkhill/tracing
mise install
```

### Build

```bash
cargo build
```

### Test

```bash
cargo test
```

To run all CI checks (formatting, linting, build, and tests):

```bash
mise run ci
```

`sparkhill/blue_eel` uses this crate as a path dependency, so a change here
also runs the web app's checks.
