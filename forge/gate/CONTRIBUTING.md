# Contributing to forge/gate

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"). It installs Rust with the `wasm32-unknown-unknown` target, Node, wrangler and worker-build:

```bash
cd forge/gate
mise install
```

### Build

Run the gate locally with `wrangler dev`, a local D1 and the sandbox token (`GITLAB_FORGE_SANDBOX_TOKEN`):

```bash
mise run dev
```

### Test

`mise run ci` runs fmt, clippy, the build and the tests. The rules (`reviewers`, `policy`, `gitlab`, `budget`) are plain Rust and test natively. A test fails if the CI job's `GATE_APPROVERS` drift from `../reviewers.toml`.

## Deploying

Don't. The gate is local only until forge phase 2, which needs Jim's approval as a credential change (decision 0010). `mise run deploy` deploys nothing and says so.
