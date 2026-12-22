# auth_sdk/edge_flags

`auth_sdk_edge_flags`: edge flags for our prerendered sites ([standards
decision 0018, amendment of 2026-12-12](../../standards/docs/decisions/0018-feature-flags.md#amendment-edge-flags-for-unreleased-features-on-our-sites-jim-2026-12-12)).
A developer ships a part of a page dark, sees it on the live site alone,
and turns it on for everyone when it's ready, with no JavaScript in the
page. A shared-plane library, not a service: each site's Worker compiles
its own copy, and no request passes through anything shared.

## How it works

1. **A site declares its flags in code** as `Flag { key, description,
   default }` and marks each flagged part of a page with
   `data-flag="<key>"` when it prerenders it.
2. **Each flag is `off`, `preview` or `on`.** The live states sit in the
   site's own Workers KV namespace (`jimhillr-<project>-flags`) as one
   JSON object under the key `flags`, such as `{"sponsor": "preview"}`,
   read through the `FlagStore` trait (the `kv` module is the KV seat).
   A Worker reads them at most once a minute per isolate (`Cache`).
3. **It fails closed to code defaults.** A KV error, a missing or
   malformed value, or a word that isn't a state leaves the flag at its
   code default; a key the site never declared is never shown.
4. **A previewer is someone Cloudflare Access lets in** at the site's
   `/preview` path. Access sets the `CF_Authorization` cookie for the
   host; `webcrypto::verify` checks that JWT (issuer, audience, expiry,
   RS256 signature against the team's keys, cached ten minutes).
5. **`strip` removes every flagged element** the visitor shouldn't see,
   children and all, with Cloudflare's `lol_html` rewriter. If it fails,
   the Worker serves an error, never the page unchanged.

`src/flags.rs`, `src/rewrite.rs` and `src/access.rs` have no Workers code,
so `cargo test` checks every rule natively: off, preview, on, a KV
failure, bad values, undeclared keys, the cache, and every Access claim.
RS256 is classical-only because Cloudflare Access offers no post-quantum
signing; the Workers that use it list it in their threat models.

## Sign-in at the edge

[auth_sdk decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md)
item 3: a site with a flag signs people in with the shared jimhillr
account in its edge Worker, so it can show one person their own flags
and persona, still with no JavaScript in the page (WEB-201). `signin`
holds every rule as plain Rust; `edge` (wasm only) is the Worker glue.

- **`/signin`** keeps a random `state` and PKCE verifier in a ten-minute
  `__Host-jimhillr-signin` cookie and sends the browser to Auth0 with the
  `S256` challenge and the product API as `audience`. `?back=/path`
  returns there afterwards (a path on the site only).
- **`/auth/callback`** checks `state` against that cookie before anything
  else, swaps the code for a token with the verifier (a public client:
  no secret), and sets `__Host-jimhillr-session`: the API's access token,
  `HttpOnly`, `Secure`, `SameSite=Lax`, never over an hour.
- **`/signout`** clears both cookies and ends the Auth0 session.
- **On a flagged page** `edge::flags` asks the product API's
  `GET /v1/flags` over the service binding with that token; anything but
  a good answer is the signed-out view, the site's own defaults.
  `edge::for_one_person` sends `Cache-Control: private, no-store` and
  drops `ETag` and `Last-Modified`; `rewrite::banner` shows the persona
  banner with a **Sign out** link.

```rust
let config = signin::Config {
    issuer: "https://account.jimhillr.com".into(),
    client_id: env.var("AUTH0_CLIENT_ID")?.to_string(), // public
    origin: "https://www.jimhillr.com".into(),
    audience: "https://api.www.jimhillr.com".into(),
};
if let Some(response) = edge::route(&req, &config).await? {
    return Ok(response);
}
let answer = edge::flags(&env.service("API")?, req.headers().get("cookie")?.as_deref()).await;
```

Each site's Auth0 application is declared in infra's `auth0` stack
(`edge_sign_ins()` in `infra/src/stacks/mod.rs`): one callback, its own
`/auth/callback`, and its home page after sign-out. `signin::PATHS` are
the paths the generated `run_worker_first` adds while the site declares
a flag ([edge flags phase 1b](../../standards/issues/edge-flags-1b-generated-routes.md)),
so a site with no flags still runs no Worker. Threats AUTH-T13 (login
CSRF) and AUTH-T14 (cookie theft) in [the threat model](../docs/threat.toml).

## Used by

- [`jimhillr/www/worker`](../../jimhillr/www/worker/README.md), the
  jimhillr site's edge Worker (flag `sponsor`).
- [`pane/cloudflare`](../../pane/cloudflare/README.md), for the Access
  check on `/api/*` only (`access` and `webcrypto::verify`).
- `me`, next (standards/issues/edge-flags-2-personal-site.md).

## Development

```bash
mise run ci   # fmt, clippy, tests, and clippy and a build for wasm32
```
