# auth_sdk/token_check

`auth_sdk_token_check`: the Auth0 access-token check every management app
Worker shares (decision 0018 gives each project its own management app).
A shared-plane library, not a service: each Worker compiles its own copy,
and no request passes through anything shared.

## What it checks

A Worker names its tenant, API and permission in a `Policy` and calls
`auth_sdk_token_check::check(&policy, authorization_header)`. The check:

1. accepts only an RS256 JWT with a key ID (`none` and HMAC are refused
   before any key is looked up),
2. refuses a token with another issuer or audience, or outside its
   lifetime (60 seconds of leeway), before any key is fetched for it,
3. checks its signature with the Workers runtime's WebCrypto against the
   key the tenant publishes at `<issuer>.well-known/jwks.json` (cached ten
   minutes per isolate),
4. checks the issuer, audience and lifetime again, now signed,
5. and requires the policy's permission, when it names one. A Worker
   whose app keeps who may do what in its own schema (auth_sdk decision
   0002, such as Blue Eel's management app) sets `permission: None`, so
   Auth0 only says who the user is and the Worker checks the schema next.

What a caller sends never decides how often the tenant is asked for its
keys (`src/keys.rs`, PERF-107, PERF-401, PERF-402). Per isolate, an
unknown key ID causes at most one fetch a minute, so a new Auth0 signing
key works within a minute; a failed fetch with no keys to fall back on is
retried after five seconds; and a fetch gives up after three seconds.

It answers the `User` (the Auth0 user ID, and `email` when the token
carries one) or a `Rejection`: a token
problem is `401` (sign in again), a missing permission `403`, and keys it
can't fetch `503`. `Rejection::reason()` never echoes the token; a Worker
may word `NoPermission` for its own users, as Cookbook's does.

`User.email` comes only from the namespaced `EMAIL_CLAIM`
(`https://jimhillr.com/email`), which the `verified-email-for-managers`
Post-Login Action in `infra`'s auth0 stack sets for a management API's
audience and only when Auth0 says the email is verified (auth_sdk
decision 0002, item 5). A plain `email` claim is ignored, a blank one is
`None`, and a Worker never takes an email from a request body instead.

`src/token.rs` and `src/keys.rs` hold every rule with no Workers code, so
`cargo test` checks each one natively. `src/webcrypto.rs` (wasm only) fetches the keys
and does the signature maths, so no RSA crate and none of its advisories
(RUSTSEC-2023-0071) come in. RS256 is classical-only because Auth0 offers
no post-quantum signing; the Workers that use it list it as an exception
in their threat models.

## Used by

- [`cookbook/manage_worker`](../../cookbook/manage_worker/README.md), with
  `manage:cookbook`. Its `tests/e2e.rs` runs this check for real under
  `wrangler dev` with tokens it signs.
- Blue Eel's management app Worker, next, with `manage:blue_eel`
  ([plan](../../sparkhill/docs/plans/2026-12-blue-eel-management-app.md)).

## Test identities (tests only)

The `test-identities` feature is the test token signer of
[decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md)
item 8, so an app's tests run it as each of its personas under
`wrangler dev` with local D1. Put it under `[dev-dependencies]` only:

```toml
[dev-dependencies]
auth_sdk_token_check = { path = "../../auth_sdk/token_check", features = ["test-identities"] }
```

- `TestTenant::start(dir, port)` makes an RS256 key with `openssl` in
  `dir`, serves its JWKS on `127.0.0.1` and signs tokens; pass
  `tenant.issuer()` to the Worker as `AUTH0_ISSUER`, so it runs the same
  `check` it runs in production. No RSA crate comes in.
- `Account::new(name, audience)` is a synthetic account: `sub`
  `test|<name>`, email `<name>@test.invalid`, and the
  `https://jimhillr.com/synthetic` claim. `admin_grant(type)` is the
  relationship that makes it the app's admin in `AUTHZ_RELATIONSHIPS`.
- `as_persona(&tenant, &app, key)` takes a tester's steps through the
  app's own routes (ask for access, approved at `tester` by the admin,
  `POST /api/personas` to start the persona) and checks
  `GET /v1/flags` answers it as on. It calls only loopback `http://`
  URLs (PERF-201).
- The `test-tenant` binary (`serve`, `token`, `persona`) is the same code
  for Playwright; `playwright/persona.ts` wraps it as the
  `as_persona("<key>")` fixture.

It never ships: the build fails with the feature on for wasm32 (any
Worker or browser bundle) or in any optimized build (every release,
native apps included), so only debug test builds on the host hold it.
Its key ID is `jimhillr-test-identities-signer`. How to write the tests, and rule
PER-006 (a tagged test per persona), are in
[test personas](../../standards/docs/testing.md#test-personas).

## Development

```bash
mise run ci   # fmt, clippy, tests, and clippy and a build for wasm32
```
