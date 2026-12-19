# Contributing to auth_sdk/edge_flags

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd auth_sdk/edge_flags
mise install
mise run ci
```

## Rules

- Keep every flag, rewrite and Access rule in `src/flags.rs`,
  `src/rewrite.rs` or `src/access.rs`, with a test, and free of Workers
  code. `src/webcrypto.rs` and `src/kv.rs` only talk to the runtime.
- Fail closed: anything unexpected hides a flagged part, never shows it.
- Never log, echo or store an Access JWT.
- No RSA or JWT crate: WebCrypto does the maths.
- A change here changes every site's edge Worker and pane's Access check:
  run `mise run ci` in `jimhillr/www/worker` and `pane/cloudflare` too
  before opening the PR.
