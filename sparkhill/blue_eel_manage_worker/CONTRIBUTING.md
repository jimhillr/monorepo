# Contributing to sparkhill/blue_eel_manage_worker

## Getting Started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd sparkhill/blue_eel_manage_worker
mise install
```

This installs Rust with the wasm32 target, wrangler and worker-build.
`tests/e2e.rs` also needs `openssl` on the PATH.

### Build and test

```bash
mise run ci      # fmt, clippy (native and wasm), cargo test, tests/e2e.rs
```

### Rules for this Worker

- Token rules live in the shared
  [`auth_sdk_token_check`](../../auth_sdk/token_check/CONTRIBUTING.md)
  crate, and the permission check in
  [`auth_sdk_authz`](../../auth_sdk/authz/README.md); change them there,
  never here.
- Code asks for permissions (`tune`, `appoint`), never a role name. A new
  role is a change to `../authz/schema.zed` and its `examples.txt`.
- Every new `/api` route needs a signed-in user and a permission unless it
  is as harmless as `/api/health`: add it to `Route::needs_user` and a
  test that a refused token never reaches it.
- Never log, echo or store a token, and never log who asked.
- Free plan only: no `usage_model`, `[limits]` or logpush in
  `wrangler.toml`.
