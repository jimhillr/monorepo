# Contributing to bear_down

## Getting Started

bear_down uses mise, not Cast. `mise.toml` here covers the whole Cargo
workspace with the shared Rust tasks, and `web/mise.toml` adds the Dioxus
tooling for the web app. Both include a task file from `standards/tasks/`.

- Install the toolchain: `mise install` (here, and in `web/` for `dx`)
- Format check, lint, build and test everything: `mise run ci`
- Run only the tests: `mise run test`
- Serve the site locally: `mise run dev` (runs `dx serve` in `web/`)
- Release bundle of the site: `mise run release` in `web/`

When you change the `dioxus` version in `Cargo.lock`, change
`cargo:dioxus-cli` in `web/mise.toml` to match.

When a change moves a published number (the Elo parameters, the betting
line's divisor, the simulator), set `MODEL_VERSION` in `core/src/lib.rs` to
that day and rerun `bear_down backtest` (from this folder: `cargo run
--release -p bear_down_cli -- backtest`), which rewrites
`docs/model-scorecard.md` and `docs/model-scorecard.json`. The published
record keeps the version with every prediction (BEAR-016), so a change of
method is never hidden.

See "Dev commands" in the root `AGENTS.md` for the current task runner.

## Recording decisions

Decisions that shape the project go in `docs/decisions/` as numbered files
(`NNNN-short-title.md`) with Context, Decision and Consequences sections. To
change a decision, add a new record that supersedes the old one and mark the
old one `Superseded by NNNN` instead of rewriting it.

## Changing how the picks are made

Read "Changing how the picks are made" in [AGENTS.md](AGENTS.md) first. A
change to the picks is a change to one set of axioms, lemmas and proofs, and
is judged by what it does to the whole method (Jim, 2026-12-29).
