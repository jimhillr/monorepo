# Contributing to bogan

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd bogan
mise install
```

This installs the Rust toolchain (rustc, cargo, rustfmt, clippy).

### Build

bogan is a Cargo workspace. Today it holds `core`, the listing schema and
its rules:

```bash
cargo build
```

### Test

```bash
cargo test
```

The tests check every file in `listings/` too, so a listing that breaks a
rule fails here. To run everything CI checks (formatting, clippy, build,
tests):

```bash
mise run ci
```

bogan's crates start on the strict clippy profile (pedantic) as hard
lints, so there is no quality baseline to ratchet.

`mise run //:audit` from the repo root checks the repo standards, this
project's README and CONTRIBUTING included.

## Adding a listing

Add files under `listings/<seller-id>/` as [listings/README.md](listings/README.md)
describes, run `cargo test`, and follow the curator's checklist in
[docs/curation.md](docs/curation.md). Never commit proof files.

## Adding a design doc

Put new design docs, plans and decisions in `docs/`, as Markdown.
