# Contributing to blueeel

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd blueeel
mise install
```

This will automatically install:
- Rust (stable, with rustfmt, clippy and the `wasm32-unknown-unknown` target)
- Dioxus CLI (`dx`) 0.6, the latest 0.6.x, matching the `dioxus` 0.6 dependency

### Build

To build the project:

```bash
cargo build
```

To run the development server:

```bash
dx serve
```

### Test

To run Rust unit tests:

```bash
cargo test
```

To run all CI checks (formatting, linting, build, and tests):

```bash
mise run ci
```
