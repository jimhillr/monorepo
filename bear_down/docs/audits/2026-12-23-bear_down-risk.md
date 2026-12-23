- Actor: bear_down
- Audit: risk
- Target: bear_down

# bear_down risk audit, 2026-12-23

Charter: "Make Bear Down useful to a fan of any team, every week of the
season." Through the risk lens (end users only): what Bear Down keeps
about a fan and where, how the page and its API are guarded, its headers
and dependencies, and whether its threat model and privacy text match the
code. Rules read: [security.md](../../../standards/docs/security.md),
[product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md),
[design_system decision 0001](../../../design_system/docs/decisions/0001-privacy-and-consent.md).

## Since last look

The bear_down actor's first risk audit; the last risk look at Bear Down
was the risk actor's on 2026-11-29
([2026-11-29-risk-risk.md](2026-11-29-risk-risk.md)). Much better since:
all four of its findings are fixed. Fan notes no longer reach the public
`feedback-data` branch (`feedback.sh` drops blob9 and exports counts
only), the privacy text now names the telemetry host, the IP, Turnstile
and Web Analytics, the threat model covers feedback (BEAR-T4 to T6), and
the summary escapes nothing because it holds no text. Since then the page
gained a consent banner (experiment and measurement need consent, DNT and
GPC count as no), and the live Worker moved to `api.bear-down.jimhillr.com`
behind Turnstile site passes, with Workers Logs off. One thing got worse:
the live scoreboard's daily cap is now a switch any script can flip for
every fan (finding 1).

## Scope

- Page: `web/src/main.rs` (consent, A/B id, exposures, `post`),
  `web/src/feedback.rs`, `web/src/sitepass.rs` use, `web/public/_headers`,
  `web/public/stale.js`, the static pages' escaping (`cli/src/prerender.rs`
  `escape`, `injuries_page.rs`, `places/`).
- Live Worker: `live/wrangler.toml`, `live/src/glue.rs`, `routes.rs`,
  `gate.rs`, `budget.rs`, `glue/odds.rs`, and `pay/gate` (`turnstile.rs`,
  `pass.rs`): pass minting, HMAC check, audience, rate limits, CORS.
- Docs: `docs/threat.toml` (reviewed 2026-12-21), `docs/privacy.toml`,
  the user guide's Privacy section, decision 0015 point 7.
- Downstream: `telemetry/wrangler.toml`, the feedback export
  (`.github/workflows/telemetry-feedback-export.yml`,
  `standards/scripts/feedback.sh`), the deploy token's scopes in
  `infra/docs/secrets.toml`, the zone rate limit in
  `infra/src/stacks/rate_limit.rs`.
- Live, read only, normal use: `GET https://bear-down.jimhillr.com/`
  and its places (all 200; `/privacy` 404, expected), and
  `api.bear-down.jimhillr.com/version.json` and `/infoz`. Headers on the
  wire match `_headers` and `routes.rs` exactly.
- Dependencies: `cargo audit` 0.23 on `Cargo.lock` (388 crates) and
  `live/Cargo.lock`: no vulnerabilities. `npm audit` on
  `web/package-lock.json`: 0.

## Findings

1. **A script can pause live scores for every fan for the rest of the
   day.** The scoreboard serves at most 30,000 requests a UTC day
   (`live/src/budget.rs`), counted for everyone together. The only
   per-caller limits are 12 calls a minute per site pass and the zone
   rule's 20 requests in 10 seconds per IP. Turnstile is invisible, and
   each solve mints a 15-minute pass, so one IP holding ten passes
   reaches 120 calls a minute and spends the cap in about four hours; a
   few IPs do it in under one, on a Sunday. Every fan then sees "paused
   until midnight". BEAR-T7 already says the cap "protects the account
   from Bear Down's own fans, not from abuse", but the zone rule it
   relies on for abuse limits the rate, not the total. The cap's premise
   is also stale: decision 0015 sized it against Workers Free's 100,000
   requests a day, and the account has been on Workers Paid since
   2026-12-15 (`standards/radar/limits.toml`: no daily cap, 10 million a
   month). Real fans alone reach it too: at one ask every 15 seconds,
   30,000 is about 125 fan-hours a day.
   Fixed the same day: 300,000 a day and 3,000 per client
   ([decision 0015 amendment](../decisions/0015-live-data-apart-from-the-simulation.md#amendment-2026-12-23-the-cap-on-workers-paid)).
2. **No Permissions-Policy or Cross-Origin-Opener-Policy.** The page runs
   two third-party scripts with full page access (Turnstile and the Web
   Analytics beacon) and needs no camera, microphone, location, payment
   or USB. Blue Eel sends both headers; Bear Down sends only the five
   rule 3 requires. BEAR-T2 names the beacon but not Turnstile, which
   also has `script-src` and `frame-src` in the CSP.
   [permissions-policy-and-coop-headers.md](../../issues/permissions-policy-and-coop-headers.md)

## Smaller notes

- Done well: no cookies and no sign-in; the A/B id is stored only with
  `experiment` consent and deleted when consent goes, and only the arm
  is sent; exposures need `measurement` consent and never go under DNT
  or GPC; feedback carries no id. The site pass is HMAC-SHA-256 with
  keys made by and kept in the Durable Object, rotated daily, checked
  for audience, scope, expiry and lifetime; `siteverify` is sent no
  `remoteip` (a test checks it); CORS is the site's origin only; odds
  routes take a team from a fixed list and an alphanumeric key of at
  most 64 characters; static pages escape vendor text (player names,
  injuries); the odds Container runs distroless as non-root from
  digest-pinned images.
- `pin-project-lite` 0.2.18 in `Cargo.lock` is yanked (SEC-003 warning);
  `cargo update -p pin-project-lite` should clear it. The nightly
  dependency audit will flag it, so not filed.
- `live/Cargo.lock` carries `chrono` (RUSTSEC-2026-0543, unmaintained,
  no fix) through workers-rs; ignored in `live/osv-scanner.toml` until
  2027-03-01 with a reason. Fine.
- No Web Analytics beacon appeared in the HTML fetched from
  `bear-down.jimhillr.com` today, though infra turns it on and the
  privacy text names it. Either Cloudflare injects it only for some
  clients or it isn't running; the text erring toward saying more is
  harmless. Worth a look by whoever next touches `web_apps()`.
- The site's HTML answers `Access-Control-Allow-Origin: *` (Pages'
  default). Everything on it is public, so no risk.
- `/infoz` on the API host is public and says the seat, the cap and the
  current odds key. Nothing secret.

## Already tracked

- **The privacy text says the feedback service never stores the IP, but
  it does.** `docs/privacy.toml` and the guide promise "never stored",
  while `telemetry/wrangler.toml` keeps `[observability]` on with
  invocation logs, which keep `cf-connecting-ip` for days. Tracked as
  priority since 2026-12-12:
  [risk/issues/worker-invocation-logs-keep-ips.md](../../../risk/issues/worker-invocation-logs-keep-ips.md).
  Raised with the coordinator under AUD-006 today, since it makes Bear
  Down's privacy promise untrue now.
- The shared deploy token (`CLOUDFLARE_API_TOKEN`, used by every
  project's deploy step and by the feedback export) has Account
  Analytics Read, so it can read fans' raw notes in Analytics Engine:
  per-project tokens, [iam/issues/deploy-token-retire-shared.md](../../../iam/issues/deploy-token-retire-shared.md)
  ([iam decision 0002](../../../iam/docs/decisions/0002-deploy-token-per-project.md)).
  The export should get its own read-only token then.
- Votes still go to the shared telemetry Worker on a `jim-hill-r`
  workers.dev host:
  [user-feedback-phase-7-quickvote.md](../../issues/user-feedback-phase-7-quickvote.md)
  and [telemetry/issues/workers-dev-off-telemetry-host.md](../../../telemetry/issues/workers-dev-off-telemetry-host.md).
- Privacy links go to the guide until the app serves `/privacy`:
  [privacy-note-becomes-link.md](../../issues/privacy-note-becomes-link.md).
- No way for a fan to reach us about their data yet:
  [getting-help-reach-us.md](../../issues/getting-help-reach-us.md).

## Not checked

- `jimhillr-bear-down.pages.dev` (the old address): the audit sandbox
  can't reach it. It serves the same deployment and `_headers`.
- Turnstile and the pass flow end to end in a browser, and any call
  that needs a pass: the audit made no requests beyond normal page
  loads and public health routes.
- Analytics Engine contents and Workers Logs settings in the dashboard
  (no token in an audit thread).
- The odds Container image itself (built in CI; the seat reads `off`
  on `/infoz` today).
