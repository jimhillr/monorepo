# Contributing to auth_sdk/account_worker

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd auth_sdk/account_worker
mise install
mise run ci
```

The end-to-end test needs `openssl` and runs two Workers on this machine.

## Rules

- Write the row before doing anything about it, and only if its revision
  hasn't changed since it was read.
- The Auth0 user goes last. Nothing may delete it while a product still
  has rows.
- Never log an account ID, a token or the key.
- Changing `src/service/record.rs` needs a new file in `migrations/`; a
  test compares them.
