# Cookbook risk audit, 2026-12-19

- Actor: cookbook
- Audit: risk
- Target: cookbook

Charter: "Make the cookbook a site Jim and his wife enjoy curating and
readers enjoy using, on its way to a book and a promotion." Risk here
means risk to end users ([glossary](../../../standards/docs/glossary.md)):
today the readers of `cookbook.jimhillr.com`, and the two curators once
the management app lets them sign in.

## Since last look

The cookbook actor hasn't run `risk` before; the last risk look was the
risk actor's [2026-11-29 report](2026-11-29-risk-risk.md). Since then,
better on the whole:

- **Fixed:** the lockfile is committed (`cookbook/Cargo.lock`, the old
  `commit-cargo-lock` issue is gone); sign-in now uses
  `redirect_url_for_origin` and returns readers to their page
  (`web/src/main.rs`, `web/src/auth.rs`), so its issue
  `sign-in-never-completes` is done and this patch deletes it; recipe
  safety checks (COOK-016, `core/src/safety/`) fail CI on a diet tag an
  ingredient contradicts and on raw meat with no safe temperature, and
  recipe pages show allergens, a "treat them as a guide" note and a "Not
  yet kitchen-tested" mark, so the adversarial review's AR-04 and AR-05
  issue files (`dietary-tags-contradict-ingredients`,
  `safe-temperatures-and-allergens`) are done and this patch deletes them.
- **Same:** the other six findings from 2026-11-29 are still open and
  unworked (listed under Already tracked).
- **Worse:** fixing sign-in made two things real that were theory before.
  A signed-in reader's name or email now reaches PostHog's recordings
  (finding 1), and the public Login now creates real accounts in the
  shared tenant for a site that gives signed-in readers nothing (see
  Already tracked, `remove-public-sign-in`).
- **New code:** the management Worker (`manage_worker/`) now checks
  curator tokens server-side, and it does so well (finding 3 is about
  headers only); the threat model's MFA claim for curators is no longer
  true (finding 2).

## Scope

Read in full:

- Public site: `web/src/main.rs` (sign-in wiring, CSP and its tests),
  `web/src/auth.rs`, `web/index.html`, `web/public/_headers`,
  `web/public/posthog.js`, `web/src/components/recipe.rs` and `home.rs`;
  `design_system/dioxus/src/account.rs` (`AccountButton`) as Cookbook
  renders it.
- Management app: `manage/src/main.rs` and `session.rs`,
  `manage/public/_headers`, `manage_worker/src/lib.rs` and `api.rs`,
  `manage_worker/wrangler.toml`, and `auth_sdk/token_check/src/webcrypto.rs`
  (JWKS fetch and cache).
- Content safety: `core/src/safety/` (diet tags, allergens, safe
  temperatures, the wheat and other-gluten word lists).
- IaC: the Cookbook client, the `Username-Password-Authentication`
  connection, Guardian and the two Actions in `infra/out/auth0/main.tf.json`;
  `infra/src/stacks/mod.rs` and `zones.rs` for Cookbook's hosts.
- `docs/threat.toml` and every open issue in `cookbook/issues/`.
- Rules: `standards/docs/security.md`, `standards/docs/audits.md`.
- Dependency scans, read-only: `cargo audit` 0.23.0 on `Cargo.lock` (465
  crates) and `manage_worker/Cargo.lock` (84 crates); `npm audit
  --package-lock-only` on `web/package-lock.json` (0 found).

## Findings

1. **Session replay records a signed-in reader's name or email
   (priority).** `AccountButton` renders the account name (name, username
   or email) as text in `.ds-account-name` inside a closed `details`,
   which rrweb still snapshots, and in the summary's `aria-label`.
   `posthog.js` masks text only for `[data-ph-mask]`, and nothing in the
   app sets it. So every recording of a signed-in reader on the production
   host who hasn't turned on Do Not Track or Global Privacy Control sends
   their account name, for Auth0 database users their email, to PostHog in
   the US. The home page's privacy note doesn't mention it. It likely
   touches only Jim and testers today; the coordinator was told under
   AUD-006. Fixed by
   [PR 1718](https://github.com/jimhillr/monorepo/pull/1718), so no issue file.
2. **The threat model says curators must use MFA; they can't.** COOK-T5
   cites the `require-mfa-for-managers` Action, which now has
   `MFA_ON = false`, with Guardian's policy `never`, since paid factors
   were switched off on the free plan. No curator can sign in yet
   (`CLIENT_ID` is empty in `manage/src/main.rs`), so nobody is exposed.
   But the next step, `manage-auth0-spa-client`, would open the
   management app, and later its content writes, to a password alone. The
   `/api/me` notes also say "the Auth0 subject only", while the
   `verified-email-for-managers` Action now puts the curator's email in
   the token. Issue:
   [risk-model-claims-curator-mfa](../../issues/risk-model-claims-curator-mfa.md).
3. **The management API's answers have no security headers.**
   `manage/public/_headers` applies only to static assets, and the
   Worker sets just `content-type` and `cache-control: no-store` on
   `/api/*`, so there is no `nosniff`, HSTS, `Referrer-Policy` or
   `X-Robots-Tag` there. Low impact while the API returns only the
   caller's own subject. Fix it before the editor's write routes land. Issue:
   [manage-api-security-headers](../../issues/manage-api-security-headers.md).

None of the three puts many users at risk right now: finding 1 needs a
reader who signed in on a site that offers nothing signed in, and findings
2 and 3 are on an app nobody can sign in to yet.

## Smaller notes

- The token check is sound: RS256 with a key ID only, issuer, audience,
  expiry and `manage:cookbook` checked in the Worker, the refusal reason
  logged without the token, `/api/me` returning only `sub`, no CORS
  headers, `preview_urls = false`. The management app keeps the token in
  memory and signs out of Auth0 too.
- Recipe text is still safe to render: no links in the content format and
  no `dangerous_inner_html` anywhere in `web` or `manage`.
- The diet-tag word lists are careful (hoisin, teriyaki, soy sauce,
  panko, tortillas and "or" alternatives all count). Oats count as
  gluten, which is the cautious choice.
- `ecdsa` 0.17.0 in `Cargo.lock` is yanked. It comes through
  `openidconnect` 4 (p256, p384) like the rsa advisory, so it belongs to
  that issue's upgrade.
- One PostHog project key is still Cookbook's alone (no other product uses
  `phc_CraD...`), so the "one key per product" note from last time holds.
- The CSP still allows Cloudflare Web Analytics' hosts; whether its beacon
  loads is still unconfirmed (see Not checked).

## Already tracked

- Sign-in code and console lines reaching PostHog on the callback load:
  [sign-in-code-reaches-analytics](../../issues/sign-in-code-reaches-analytics.md)
  (`posthog.js` is unchanged since 2026-11-29).
- Too little said about replay, and consent:
  [session-replay-privacy-page-and-consent](../../issues/session-replay-privacy-page-and-consent.md)
  and [posthog-behind-consent](../../issues/posthog-behind-consent.md).
- Public sign-in that collects accounts for nothing: now that sign-in
  works, each Login creates a real account in the shared tenant
  (`disable_signup = false` on `Username-Password-Authentication`).
  [remove-public-sign-in](../../issues/remove-public-sign-in.md) waits for
  the management app and asks Jim first; it is worth asking him now.
  Tenant-wide sign-up:
  [auth0-public-sign-up-collects-accounts](../../../cahokia/issues/auth0-public-sign-up-collects-accounts.md).
- Preview hosts and localhost in the production client's callbacks (still
  in `infra/out/auth0/main.tf.json`):
  [auth0-callbacks-trust-previews-and-localhost](../../issues/auth0-callbacks-trust-previews-and-localhost.md).
- The stale threat model summary ("No stored user data", no PostHog
  threat):
  [threat-model-refresh-for-replay-and-accounts](../../issues/threat-model-refresh-for-replay-and-accounts.md).
- No `Permissions-Policy` or COOP header:
  [permissions-policy-and-coop-headers](../../issues/permissions-policy-and-coop-headers.md).
- The management Worker answering on workers.dev too:
  retired with the app when it folds into Cookbook ([one-app-with-authz](../../issues/one-app-with-authz.md)).
- A free second factor for managers:
  [second-factor-on-auth0-free](../../../auth_sdk/issues/second-factor-on-auth0-free.md).
- Advisories: rsa 0.9.10 (RUSTSEC-2023-0071, through `openidconnect`),
  fixed 2026-12-27 by [auth_sdk decision 0010](../../../auth_sdk/docs/decisions/0010-our-own-id-token-check.md);
  chrono unmaintained (RUSTSEC-2026-0543), in
  [cahokia's advisories issue](../../../cahokia/issues/untracked-dependency-advisories-2026-11-29.md).

## Not checked

- **The live site, the management Worker, Auth0 and PostHog.** This
  sandbox's network policy refuses `cookbook.jimhillr.com`,
  `jimhillr-cookbook.pages.dev`, `cookbook-manage.jimhillr.com` and the
  workers.dev host, so real response headers, `/version.json`, whether
  the Web Analytics beacon loads, and a real recording weren't seen.
  Finding 1 comes from reading the code and how rrweb records the DOM;
  confirm it in one recording of a signed-in visit.
- PostHog's retention, IP capture and access settings, which only its
  dashboard shows.
- Git hooks and `mise run //:audit`: the harvest runs `issues --check` and
  the audit on the patch.
