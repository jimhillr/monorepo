# Auth SDK

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/auth_sdk.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

## auth_sdk

Generic library for producing auth flows in applications.

Currently targeting auth0 API's, but is designed to be as generic as possible in order to make porting to other oauth providers reasonable.

## Platform Support

What works today:
- **Web (WebAssembly)**: `web::WebAuthProvider`, the full browser redirect flow,
  and `flags`, the per-user flags reader ([below](#flags-in-the-browser)).
- **Desktop and mobile (native)**: `native::NativeAuthClient`, the platform-free
  half of RFC 8252 sign-in. `begin_login()` gives the authorize URL to open in
  the system browser, and `complete_login()` finishes from the callback URL
  (a loopback `http://127.0.0.1:<port>/callback` or a custom URL scheme).
- **Desktop**: `native::loopback::sign_in` does the whole sign-in. It binds
  `127.0.0.1` on the first free port of `LoopbackConfig::ports` (default
  53682 to 53685, each an Allowed Callback URL on the Auth0 native app,
  since Auth0 has no wildcard ports), opens the system browser, waits for
  one `GET /callback` (five minutes by default) and finishes the sign-in.
  `LoopbackConfig::ask` says what to ask for: scopes, an API's audience, how
  old a sign-in may be, and whether to ask for the password again. With
  `sign_out_browser` the browser is signed out of Auth0 once the app has its
  tokens; the app then needs `http://127.0.0.1:<port>/signed-in` for each
  port in its Allowed Logout URLs. Blue Eel's app uses both. Leave the
  `webbrowser` crate's `hardened` feature off: with it an app that also
  opens `mailto:` links no longer can. `open_system_browser` refuses
  anything but `http` and `https` itself.
- **Phones and tablets**: `native::app_link::sign_in_with` does the whole
  sign-in through an address of the app's own (`com.example.app://callback`).
  The app gives it two things: a way to open the system's browser, and each
  address the system opens the app with. It passes over any address that
  doesn't carry this sign-in's `state`, since any app or page can open one,
  and it can sign the browser out as above. The address must be an Allowed
  Callback URL and, for signing the browser out, `AppLink::signed_in` an
  Allowed Logout URL. Blue Eel's Android app uses it
  (`sparkhill/blue_eel/src/native/app_link.rs`).

Both share `flow`, which holds every security check (PKCE, `state`, a required
ID token and its nonce), so it is tested natively with `cargo test`. The
web-specific dependencies (like `web-sys`) are only included when compiling
for WebAssembly targets.

## Security Features

The auth SDK implements multiple layers of security for OAuth2/OIDC flows:

- **PKCE (Proof Key for Code Exchange)**: Protects against authorization code interception attacks
- **CSRF Protection**: Uses state parameter validation to prevent cross-site request forgery
- **Nonce Validation**: Validates ID token nonce to prevent replay attacks (OIDC). A token response without an ID token is rejected, so this check can't be skipped
- **ID token check**: `src/id_token.rs` checks the signature (RS256 only), issuer, audience and expiry before anyone counts as signed in ([decision 0010](docs/decisions/0010-our-own-id-token-check.md))
- **Callback Check**: A native callback must be to the configured redirect URI (scheme, host, port and path), and an `error` response becomes `AuthError::AuthorizationDenied`
- **SSRF Protection**: Disables HTTP redirects on non-wasm32 targets to prevent server-side request forgery

## Configuration

The `ProviderConfig` struct supports two configuration modes:

### Auth0 (Recommended for Auth0 tenants)
Build the config from the tenant domain. `ProviderConfig::auth0` derives the
issuer (with the trailing slash Auth0 publishes), authorize and token URLs, so
they can't drift apart:
```rust
use auth_sdk::provider::ProviderConfig;

let config = ProviderConfig::auth0(
    "your-tenant.us.auth0.com", // an https:// prefix or trailing slash is fine too
    "your_client_id",
    "https://example.com/",
)?;
```
`auth_sdk::auth0::Auth0Urls::from_domain` gives the URLs on their own, and
`Auth0Urls::origin()` the `https://<domain>` form a CSP `connect-src` needs.
A domain with another scheme, a path, a port or a query is a `ConfigError`.

### OAuth2 Mode
Explicitly specify authentication endpoints:
```rust
ProviderConfig {
    client_id: "your_client_id".to_string(),
    auth_url: "https://example.com/authorize".to_string(),
    token_url: "https://example.com/token".to_string(),
    redirect_url: "https://example.com/callback".to_string(),
    issuer_url: None,
}
```

### OIDC Discovery Mode (Recommended)
Provide an issuer URL for automatic endpoint discovery:
```rust
ProviderConfig {
    client_id: "your_client_id".to_string(),
    auth_url: "https://example.com/authorize".to_string(), // Used as fallback
    token_url: "https://example.com/token".to_string(), // Used as fallback
    redirect_url: "https://example.com/callback".to_string(),
    issuer_url: Some("https://example.com/".to_string()), // Enable OIDC discovery
}
```

An app with a router reads the page's query with `web::fetch_query_from_browser` before the router starts and passes it to `WebAuthProvider::with_query`: Dioxus' router rewrites `/?code=...` to `/`, so `WebAuthProvider::new` would miss the sign-in (`cookbook/web/src/main.rs` shows how).

To open signed in when the person already is, from any app
([decision 0011](docs/decisions/0011-open-signed-in.md)), read
`web::silent::remembered()` once as the app starts. When it is true, call
`web::silent::resume(config, audience)`, which gives the signed-in provider or
`None`, never an error to show; keep anything off the page that may not run
beside a token. The policy needs the sign-in page in `frame-src`. When it is
false, ask the provider nothing (`cahokia/web/src/account.rs` shows how).

When `issuer_url` is provided, the WebAuthProvider will automatically fetch the OIDC discovery document from `{issuer_url}/.well-known/openid-configuration` and use the discovered endpoints. The provider metadata is cached for the lifetime of the WebAuthProvider instance.

**Important**: The issuer URL must match exactly (including trailing slashes) with the `issuer` field returned in the OIDC discovery document. For Auth0 domains, the issuer URL includes a trailing slash (e.g., `https://your-domain.auth0.com/`).

## User Information

The SDK automatically extracts user information from the ID token claims returned during authentication. The `user()` method on the `AuthProvider` trait returns a `User` struct containing standard OIDC claims:

- `sub` (subject) - Unique user identifier (required)
- `name` - Full name (optional)
- `email` - Email address (optional)
- `email_verified` - Email verification status (optional)
- `picture` - Profile picture URL (optional)
- `preferred_username` - Preferred username (optional)

This approach eliminates the need for separate API calls to fetch user information, as recommended by OIDC best practices. The user information is extracted directly from the validated ID token claims during the authentication flow.

## Flags in the browser

`auth_sdk::flags` reads an app's per-user flags and persona from
`GET /v1/flags` on its product's API host
([decision 0007](docs/decisions/0007-per-user-flags-and-personas.md)
item 2), the answer `auth_sdk_authz::flags::api::body` writes, so an app
rendered in the browser gets the same choices as the edge.

```rust
// build.rs: the list from authz/flags.toml, or none without the file
let text = std::fs::read_to_string("authz/flags.toml").ok();
let code = auth_sdk_authz::flags::codegen::rust_for(text.as_deref())?;
std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR")?).join("flags.rs"), code)?;
println!("cargo::rerun-if-changed=authz/flags.toml");

// the app
mod flags { include!(concat!(env!("OUT_DIR"), "/flags.rs")); }
let choices = flags::READER.load("https://api.bear-down.jimhillr.com", token).await;
if choices.is("sponsor", "on") { /* show it */ }
```

- **Zero flags, zero calls.** With no flags declared, `READER` is
  `NoFlags`, whose `load` gives no choices and calls nothing, so the
  request code is never built into the app (standards decision 0018
  amendment of 2026-12-13, item 4).
- **Once per session.** `ApiReader::load` keeps the answer for the token
  it was read with; another token (sign-in, sign-out) reads again, and
  `forget()` drops it after the persona switcher turns a persona on or off.
- **Fails closed.** A failed request, a non-2xx status or an answer of the
  wrong shape gives every flag its code default for the session; an
  unknown choice gives that flag its default; undeclared flags are ignored.
- **Tested natively** in `src/flags/tests.rs`: the parse against the API
  Worker's own `body`, the fallbacks, the session hold, and the generated
  zero-flags and two-flags lists in `src/flags/testdata/`.

## Documentation

- [Role check](authz/README.md) - `auth_sdk_authz`, the SpiceDB-style permission check from decision 0001
- [People and access page](access_ui/README.md) - `auth_sdk_access_ui`, the page every management app mounts to give people access (decision 0002)
- [User guide](docs/user/README.md) - for admins giving people access, and developers adding sign-in

- [Native sign-in plan](docs/plans/2026-11-native-sign-in.md) - desktop and mobile sign-in, in phases
- [Our own ID token check](docs/decisions/0010-our-own-id-token-check.md) - why `auth_sdk` checks ID tokens itself instead of through the `openidconnect` crate, whose [research](docs/oauth2_vs_openidconnect_research.md) it replaces
