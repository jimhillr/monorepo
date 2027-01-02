# Cahokia risk audit, 2026-11-29

- Actor: cahokia
- Audit: risk
- Target: cahokia

Charter: "Keep family data in Cahokia private and the tree easy to
explore." Risk here means risk to end users: their privacy and data,
security and CVEs ([glossary](../../../standards/docs/glossary.md)).

## Since last look

First look. No earlier report from this actor exists in
`cahokia/docs/audits/` or the audit inbox, so there is nothing to compare
against. The next run should start from the issues below.

## Scope

Read in full:

- `web/src/main.rs` (sign-in wiring, CSP, routes), `web/public/_headers`,
  `web/tests/headers.rs`, `web/tests/csp.spec.ts`,
  `web/tests/auth-config.spec.ts`.
- `auth_sdk/src/web.rs`, `redirect.rs` and the loopback listener in
  `native/loopback.rs`, as Cahokia uses them.
- `desktop/src/auth.rs` and `mobile/src/auth.rs` (native sign-in),
  `mobile/ios/Info.plist`.
- `docs/threat.toml`, `docs/requirements.md`, `evals.toml`,
  `docs/user/README.md`, `core/src/sample.rs`.
- The Auth0 application as IaC: `infra/src/stacks/mod.rs` and the
  synthesized `infra/out/auth0/main.tf.json`; the `auth0-*` entries in
  `standards/settings.toml`; `standards/docs/runbooks/auth0-tenant.md`.
- Rules: `standards/docs/security.md`, `standards/docs/web.md`,
  `standards/docs/product-lifecycle.md`.
- Dependency scans, read-only: `cargo audit` (cargo-audit 0.23.0, advisory
  database of 2026-11-29) on `cahokia/Cargo.lock`, with `cargo tree` to
  see which crates reach the wasm build, and `npm audit` on
  `web/package-lock.json`.

## Findings

1. **Auth0 trusts every preview host and localhost in production.** The
   `cahokia` Auth0 client allows callbacks, web origins and logout URLs on
   `https://*.jimhillr-cahokia.pages.dev` and `http://localhost:8080`
   (`infra/out/auth0/main.tf.json`). Any preview built from an unreviewed
   branch can receive a real user's sign-in and renew it silently, and any
   program on the user's computer listening on 8080 can collect tokens.
   No preview is deployed today, so the wildcard buys nothing.
   Issue: [auth0-callbacks-trust-previews-and-localhost](../../issues/auth0-callbacks-trust-previews-and-localhost.md).
2. **Family data has no privacy requirements yet.** Nothing says who may
   see a tree, how living people are protected, or how a family exports
   and deletes its data, and the next big step is storing real trees.
   Genealogy data names living people with birth years, which are common
   identity-check answers. Issue (priority):
   [family-data-privacy-requirements](../../issues/family-data-privacy-requirements.md).
3. **The web app has no Sign out and never shows who is signed in.**
   `WebNavbar` shows Login before and after sign-in. The Auth0 session
   cookie stays, so on a shared computer the next person is signed in as
   the last. Desktop and iOS already get this right. Issue:
   [web-sign-out-and-signed-in-state](../../web/issues/web-sign-out-and-signed-in-state.md)
   (depends on `auth_sdk/issues/web-provider-todo-panics.md`).
4. **Public sign-up may collect accounts for a sign-in that does
   nothing.** Infra manages only the applications, not the connection, so
   Auth0's default (sign-up allowed) probably holds: emails and passwords
   with no purpose, no privacy note and no deletion path. Not confirmed
   against the tenant (see Not checked). Issue:
   [auth0-public-sign-up-collects-accounts](../../issues/auth0-public-sign-up-collects-accounts.md).
5. **Cahokia and Cookbook share one Auth0 tenant.** One user pool and one
   single sign-on session across two products that AGENTS.md treats as
   separate companies, on a `dev-` tenant. Issue:
   [separate-auth0-tenant-per-product](../../issues/separate-auth0-tenant-per-product.md).
6. **The threat model is stale.** "No stored user data"; native sign-in
   still a TODO; native callbacks missing from `[auth]` and from infra;
   CAH-T1 relies on the GitHub ruleset; CAH-T3 claims a test that checks
   only the redirect builder; no information-disclosure threat. Issue:
   [threat-model-refresh-after-native-sign-in](../../issues/threat-model-refresh-after-native-sign-in.md).
7. **Planned analytics and session replay would see family data and the
   sign-in code.** The PostHog issue masks only inputs, so replay would
   record every name in the tree, and both PostHog and the Web Analytics
   beacon report the callback URL with `code` and `state` before
   `auth_sdk` strips them. Issue:
   [keep-family-data-out-of-analytics-and-replay](../../issues/keep-family-data-out-of-analytics-and-replay.md).
8. **The CSP eval can't catch a new third-party host.** The tests check
   that wanted sources are present, not that nothing else is, and
   CAHO-004's text leaves out the Cloudflare Insights hosts the policy
   allows (though nothing loads the beacon). The test now
   compares the whole policy (2027-01-01); the requirement's words are left:
   [csp-requirement-names-web-analytics](../../web/issues/csp-requirement-names-web-analytics.md).
9. **Dependency advisories no issue tracks yet.** In the shipped wasm:
   anyhow 1.0.100 (RUSTSEC-2026-0190, unsound, fixed in 1.0.103) and
   chrono 0.4.41 (RUSTSEC-2026-0543, unmaintained). In the desktop and dev
   stack: tokio 1.48.0 (RUSTSEC-2026-0386), memmap2 0.9.9
   (RUSTSEC-2026-0186), rustix 1.0.7 (RUSTSEC-2026-0486). quinn-udp
   0.5.13 (RUSTSEC-2026-0538) is in the lockfile but not built. `npm
   audit` found nothing (dev dependencies only). Issue:
   [untracked-dependency-advisories-2026-11-29](../../issues/untracked-dependency-advisories-2026-11-29.md).
10. **No Permissions-Policy or Cross-Origin-Opener-Policy.** Rule 3's five
    headers are sent; these two cheap ones are not. Closed
    2027-01-01: `web/public/_headers` sends both.

None of these puts end users at risk right now (AUD-006): Cahokia stores
no family data yet, and the sign-in leads nowhere.

## Smaller notes

- The navbar shows the raw error, `Authentication Error: {err}`, which can
  include discovery URLs and library messages. Desktop's `error_message`
  pattern (short text for users, the detail to the log) would suit the
  web too.
- `auth_sdk::redirect::safe_return_path` doesn't reject tabs or newlines,
  which browsers strip (`/\t/evil.example` becomes `//evil.example`).
  Cahokia isn't exposed, since `return_route` parses the path into a
  `Route` instead of navigating to it, but another app calling
  `location.assign` with it would be. Worth a test in `auth_sdk`.
- The `auth0-cahokia-app` settings check in `standards/settings.toml`
  lists the root and localhost callbacks but not the wildcard, so a
  person checking it wouldn't notice the wildcard either way.
- Native sign-in looks right: the loopback listener binds `127.0.0.1`
  only, on a fixed port list; `state` is checked before the exchange on
  desktop and iOS; PKCE everywhere; sessions live only in memory; no
  token, code or claim reaches a log line.
- The web flow is sound as far as it goes: PKCE, state and nonce are
  checked, the code and state leave the address bar after the exchange,
  login state is in `sessionStorage` and removed afterwards, the access
  token stays in memory, and `Referrer-Policy: no-referrer` keeps the code
  out of referrers.
- The sample family in `core/src/sample.rs` is made up, as its comment
  and the user guide say; no real person's data is in the repo.
- Rendered names go through Dioxus text and attributes, which escape, and
  the CSP allows no inline script or style.

## Already tracked

- `WebAuthProvider`'s `todo!()` methods, including `logout`:
  `auth_sdk/issues/web-provider-todo-panics.md`.
- rsa 0.9 (RUSTSEC-2023-0071) and crypto-bigint 0.5 (RUSTSEC-2026-0387),
  through openidconnect: `auth_sdk/issues/threat-check-advisories-openidconnect.md`.
- glib 0.18 unsound (RUSTSEC-2024-0429) and rsa 0.9.10:
  glib is in the to-do of finding 9. Its rand 0.8.5 part is
  done (the lockfile has 0.8.8).
- No `noindex` on preview URLs: `pane/issues/web-standard-private-noindex.md`.
- An orphan check of Auth0 URLs:
  `infra/issues/resource-cleanup-phase-4-auth0-check.md`.

## Not checked

- **The live site and the Auth0 tenant.** This sandbox's network policy
  refuses both `jimhillr-cahokia.pages.dev` and
  `dev-jdadpn4pckxevrv5.us.auth0.com`, so the real response headers, the
  Universal Login page (whether sign-up is offered) and the tenant's
  brute-force and breached-password settings weren't seen. Finding 4
  says how to confirm them read-only.
- The tenant's dashboard-only settings (connections, attack protection,
  MFA), which no read-only credential here can reach.
- The native client's real Allowed Callback URLs, which live only in the
  Auth0 dashboard.
- Git hooks and `mise run //:audit`: `mise` isn't installed in this
  sandbox. The harvest runs `issues --check` and the audit on the patch.
