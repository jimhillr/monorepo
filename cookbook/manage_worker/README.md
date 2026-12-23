# cookbook/manage_worker

`jimhillr-cookbook-manage`: the Cloudflare Worker behind the cookbook's
[management app](../manage/README.md). It serves the app's Dioxus build
(`../manage/dist/public`) as Workers static assets, which are free and
unlimited, and `run_worker_first` sends only `/api/*` to the Rust code.

## The curator check

Every `/api` route but `/api/health` needs a curator's Auth0 access token
(`Authorization: Bearer <token>`). The Worker:

1. accepts only an RS256 JWT with a key ID (`none` and HMAC are refused
   before any key is looked up),
2. checks its signature with the runtime's WebCrypto against the key the
   tenant publishes at `<issuer>.well-known/jwks.json` (cached ten minutes
   per isolate, fetched again for an unknown key ID),
3. checks the issuer, the audience (`AUTH0_ISSUER` and `AUTH0_AUDIENCE` in
   `wrangler.toml`), the expiry and not-before (60 seconds of leeway),
4. and requires the `manage:cookbook` permission, which only the
   `cookbook-manager` role holds.

A token problem answers `401` (sign in again), a missing permission `403`,
and keys it can't fetch `503`. It logs the reason, never the token. This
check, not the app's pages, is what keeps everyone but the curators out.

The check is the shared [`auth_sdk_token_check`](../../auth_sdk/token_check/README.md)
crate, which every management app Worker uses with its own `Policy`
(issuer, audience, permission); this Worker only words the 403 for its
curators.

## Routes

| Route | Needs | Answers |
| --- | --- | --- |
| `GET /api/health` | nothing | `{"status":"ok"}` |
| `GET /api/me` | a curator's token | `{"sub":"<Auth0 user ID>"}` |

Cookbook's `/curators` page (`../web/src/curators.rs`) calls these from its own
origin, `COOKBOOK_ORIGINS` in `wrangler.toml`: that origin gets CORS headers
and an answer to its preflight, and a browser on any other site gets a `403`.

## Development

```bash
mise run ci        # fmt, clippy (native and wasm), tests, and tests/e2e.rs
mise run deploy    # builds ../manage, then wrangler deploy
```

`tests/e2e.rs` builds the Worker with worker-build and runs it under
`wrangler dev` against a stand-in tenant: a JWKS served by the test, with
keys made by `openssl`, and tokens signed with them. It checks that only a
curator's correctly signed, unexpired token for the right API gets a `200`.
