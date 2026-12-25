# Contributing to sparkhill/blue_eel_cloudflare

This project only builds the Blue Eel web app's release, which
[`sparkhill/blue_eel_manage_worker`](../blue_eel_manage_worker/README.md) deploys. Change the app itself in
[`sparkhill/blue_eel`](../blue_eel/CONTRIBUTING.md); change this project's headers, site files and
mise config, or its config tests, here.

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"). It
installs Rust and Node:

```bash
cd sparkhill/blue_eel_cloudflare
mise install
```

### Build

To build the release:

```bash
mise run release
```

This project deploys nothing: `../blue_eel_manage_worker`'s deploy, in CI on
pushes to `main`, uploads what this builds.

### Test

To run the config tests in `tests/`, with formatting and linting, as CI
runs them:

```bash
mise run ci
```
