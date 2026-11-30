# Contributing to forge/commit

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd forge/commit
mise install
```

### Build and test

```bash
mise run ci
```

### Build for the Worker

```bash
cargo build --target wasm32-unknown-unknown
```

Any change to the bytes changes every SHA the gate makes, so it needs the
`matches_git_commit_tree` test to keep passing.
