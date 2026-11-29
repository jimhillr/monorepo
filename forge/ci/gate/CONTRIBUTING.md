# Contributing to forge/ci/gate

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd forge/ci/gate
mise install
```

### Build and test

```bash
mise run ci
```

### Try it against a real change

Read only. On GitLab, with any token that can read the project:

```bash
GATE_READ_TOKEN=... CI_API_V4_URL=https://gitlab.com/api/v4 \
CI_PROJECT_ID=jim.hill.r%2Fmonorepo CI_PROJECT_ROOT_NAMESPACE=jim.hill.r \
CI_COMMIT_SHA=<MR head sha> cargo run -- ../../../standards/reviewers.toml
```

On GitHub: `cargo run -- --github jimhillr/monorepo <PR head sha> ../../../standards/reviewers.toml`.

A change here is a forge (dev plane) change: it needs the dev plane's change-reviewer, and it only takes effect once it is on main, because the bootstrap builds the gate from main.
