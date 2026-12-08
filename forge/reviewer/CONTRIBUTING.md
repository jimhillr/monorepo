# Contributing to forge/reviewer

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root [AGENTS.md](../../AGENTS.md) "Dev commands"):

```bash
cd forge/reviewer
mise install
```

### Build and Test

```bash
mise run ci
```

The pure policy, webhook parsing, signature verification, and JWT helpers run
natively with `cargo test`. The Cloudflare Workers runtime glue compiles under
`--target wasm32-unknown-unknown`.

### Try It Locally

Create `.dev.vars` (git-ignored) with test values for `GITHUB_APP_KEY` and
`GITHUB_WEBHOOK_SECRET`, plus `DRY_RUN = "1"` (since [`wrangler.toml`](wrangler.toml)
runs live with `DRY_RUN = "0"`), then run:

```bash
mise run dev
curl http://localhost:8787/health
```
