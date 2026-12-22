# Contributing to forge/lfs

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd forge/lfs
mise install
```

### Build and test

```bash
mise run ci
```

`ci` runs the unit tests and `memory_store_round_trip`, a real `git lfs
push` and `git lfs fetch` through the batch API (skipped when `git lfs` is
not installed).

### Test against Garage

```bash
mise run test:garage
```

Starts Garage (pinned by digest in `tests/git_lfs.rs`) in Docker, checks
that Garage refuses an upload whose bytes don't hash to its object ID, then
pushes and fetches a 3 MB LFS file through the S3 backend. Run it after any
change to `src/s3/`.

### Build for a Worker

```bash
cargo build --target wasm32-unknown-unknown --features r2
```
