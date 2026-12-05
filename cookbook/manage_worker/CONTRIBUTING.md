# Contributing to cookbook/manage_worker

## Getting Started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd cookbook/manage_worker
mise install
```

This installs Rust with the wasm32 target, wrangler and worker-build.
`tests/e2e.rs` also needs `openssl` on the PATH.

### Build and test

```bash
mise run ci      # fmt, clippy (native and wasm), cargo test, tests/e2e.rs
```

### Rules for this Worker

- Keep every token rule in `src/token.rs`, with a test, and free of Workers
  code. `src/webcrypto.rs` only does the signature maths and key fetch.
- Every new `/api` route needs a curator unless it is as harmless as
  `/api/health`: add it to `Route::needs_curator` and a test that a refused
  token never reaches it.
- Never log, echo or store a token. Log the rejection's reason only.
- No RSA or JWT crate: WebCrypto does the maths, so no `rsa` advisory
  (RUSTSEC-2023-0071) comes in.
- Free plan only: no `usage_model`, `[limits]` or logpush in
  `wrangler.toml`.
