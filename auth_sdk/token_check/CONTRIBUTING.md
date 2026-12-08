# Contributing to auth_sdk/token_check

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd auth_sdk/token_check
mise install
mise run ci
```

## Rules

- Keep every token rule in `src/token.rs`, with a test, and free of Workers
  code. `src/webcrypto.rs` only fetches keys and does the signature maths.
- Never log, echo or store a token.
- No RSA or JWT crate: WebCrypto does the maths.
- A change here changes every management app Worker: run
  `cookbook/manage_worker`'s `mise run ci`, whose end-to-end test signs
  real tokens, before opening the PR.
