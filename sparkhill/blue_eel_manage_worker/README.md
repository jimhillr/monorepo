# sparkhill/blue_eel_manage_worker

`jimhillr-blue-eel-manage`: the Cloudflare Worker behind Blue Eel's
[management app](../blue_eel_manage/README.md). It serves the app's
Dioxus build (`../blue_eel_manage/dist/public`) as Workers static assets,
which are free and unlimited, and `run_worker_first` sends only `/api/*`
to the Rust code. Wrangler creates the Worker on its first deploy, at
<https://jimhillr-blue-eel-manage.jim-hill-r.workers.dev>.

## The check on every call

Every `/api` route but `/api/health` checks two things
([sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md)):

1. **Who the adult is.** Their Auth0 access token
   (`Authorization: Bearer <token>`), with the shared
   [`auth_sdk_token_check`](../../auth_sdk/token_check/README.md): an
   RS256 signature checked with WebCrypto against the tenant's published
   keys, then the issuer, the audience (`AUTH0_ISSUER` and
   `AUTH0_AUDIENCE` in `wrangler.toml`) and the lifetime. Auth0 holds no
   Blue Eel role or permission, so the policy names none.
2. **What they may do.** [`auth_sdk_authz`](../../auth_sdk/authz/README.md)
   checks `tune` and `appoint` on `blue_eel:main` against
   [`../authz/schema.zed`](../authz/schema.zed), compiled in, and the
   relationships in the `AUTHZ_RELATIONSHIPS` secret, which the deploy
   opens from the admin's sealed grant
   ([`../authz/grants/`](../authz/grants/), [runbook](../../standards/docs/runbooks/authz-keys.md)). With no
   secret nobody gets in; a secret that doesn't match the schema answers
   `503`, never a quiet yes. Appointed experts come from D1 with the
   Experts page ([phase 3c](../issues/blue-eel-manage-3c-experts-page.md)).

A token problem answers `401` (sign in again), someone not appointed
`403`, and keys or relationships it can't read `503`. It logs the reason,
never the token or who asked.

## Routes

| Route | Needs | Answers |
| --- | --- | --- |
| `GET /api/health` | nothing | `{"status":"ok"}` |
| `GET /api/me` | `tune` | `{"sub":"<Auth0 user ID>","tune":true,"appoint":<bool>}` |

## Development

```bash
mise run ci        # fmt, clippy (native and wasm), tests, and tests/e2e.rs
mise run deploy    # builds ../blue_eel_manage, then wrangler deploy
```

`tests/e2e.rs` builds the Worker with worker-build and runs it under
`wrangler dev` against a stand-in tenant (a JWKS served by the test, with
keys made by `openssl`) and stand-in relationships for an admin and an
expert. It checks that only their correctly signed, unexpired tokens for
the right API get a `200`, each with what they may do, and that a
signed-in adult nobody appointed gets a `403`.
