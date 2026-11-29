# Contributing to merger

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd forge/merger
mise install
```

### Build and test

```bash
mise run ci
```

### Try it locally

Put a read-only token in `.dev.vars` as `MERGE_TOKEN=...` (git ignores the
file), keep `DRY_RUN = "1"`, then run:

```bash
wrangler dev --test-scheduled
curl "http://localhost:8787/__scheduled?cron=*/5+*+*+*+*"
```
