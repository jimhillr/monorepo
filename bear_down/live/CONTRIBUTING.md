# Contributing to bear_down/live

Bear Down's live scoreboard Worker ([README](README.md)). The rules live in
plain-Rust modules (`src/board.rs`, `budget.rs`, `crosscheck.rs`,
`schedule.rs`, `source.rs`) that `cargo test` checks natively; `src/glue.rs`
only connects them to the Workers runtime and builds for wasm alone.

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"). It
installs Rust with the wasm target, Node and wrangler:

```bash
cd bear_down/live
mise install
```

### Test

Formatting, clippy (native and wasm), the wasm build and the tests, as CI
runs them:

```bash
mise run ci
```

### Run it locally

`mise run dev` starts `wrangler dev`. Add `--var SOURCE:fixture` to serve
the recorded Sunday in `fixtures/` instead of "no source". The open
address is closed in production; `LEGACY_OPEN:true` opens it on your own
machine only, for the fixture:

```bash
wrangler dev --var SOURCE:fixture --var LEGACY_OPEN:true
curl -s localhost:8787/live/scoreboard.json
```

## Adding a score source

A seat is one adapter behind the `Source` trait in `src/source.rs`, with a
recorded reply in `fixtures/` and tests that read it. Add one only after Jim
signs off the vendor (bear_down decision 0015).
