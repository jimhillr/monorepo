# Contributing to auth_sdk/account

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd auth_sdk/account
mise install
mise run ci
```

## Rules

- `wire` is read by browsers and Workers deployed at different times: add
  optional fields, never rename one.
- A handler must be safe to call twice, and must never take what to do
  from the message itself.
- A change here changes the account service: run
  `auth_sdk/account_worker`'s `mise run ci`, which runs both halves in
  real Workers, before opening the PR.
