# Contributing to blue_eel

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd sparkhill/blue_eel
mise install
```

This installs the tools pinned in `mise.toml`:
- Rust stable, with rustfmt, clippy and the `wasm32-unknown-unknown` target
- Dioxus CLI (`dx`) 0.7.10, matching the app's `dioxus` in `Cargo.lock`
- Node 24, for the Playwright end-to-end tests in `e2e/`

### Build

To build the project:

```bash
cargo build
```

To run the development server with hot reload on <http://localhost:8080>:

```bash
mise run dev
```

### Test

To run the Rust unit tests and then the Playwright tests:

```bash
mise run test
```

Use `cargo test` for only the Rust tests.

To run all CI checks (formatting, linting, build, and tests):

```bash
mise run ci
```
