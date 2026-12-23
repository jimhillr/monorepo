# Contributing to forge/lfs_worker

## Getting Started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd forge/lfs_worker
mise install
```

### Build and test

```bash
mise run ci
```

`ci` checks formatting, runs clippy natively and for wasm32, builds the
Worker for wasm32 and runs the unit tests: who each door lets in
(`src/doors.rs`), the CI token rules (`src/oidc.rs`) and the status paths
(`src/status.rs`). The batch API itself, and a real `git lfs push` and
`git lfs fetch` against it, are tested in [forge/lfs](../lfs/CONTRIBUTING.md).

### Run it locally

```bash
mise run dev
```

`wrangler dev` serves the Worker with a local R2 bucket. Without
`ACCESS_TEAM` and `ACCESS_AUD`, `/jim` answers 503, and `/ci` needs a real
CI token, so locally only the status paths answer; the live check is
[lfs-worker-live-check](../issues/lfs-worker-live-check.md).
