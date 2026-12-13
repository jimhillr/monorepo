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
2. checks its signature with the Workers runtime's WebCrypto against the
   key the tenant publishes at `<issuer>.well-known/jwks.json` (cached ten
   minutes per isolate, fetched again for an unknown key ID),
3. checks the issuer, the audience, the expiry and not-before (60 seconds
   of leeway),
4. and requires the policy's permission, when it names one. A Worker
   whose app keeps who may do what in its own schema (auth_sdk decision
   0002, such as Blue Eel's management app) sets `permission: None`, so
   Auth0 only says who the user is and the Worker checks the schema next.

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

`src/token.rs` holds every rule with no Workers code, so `cargo test`
checks each one natively. `src/webcrypto.rs` (wasm only) fetches the keys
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

## Development

```bash
mise run ci   # fmt, clippy, tests, and clippy and a build for wasm32
```
