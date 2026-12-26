- Actor: blueeel
- Audit: risk
- Target: sparkhill

# Blue Eel: end-user risk (2026-12-05)

## Since last look

This actor's earlier looks were a live-ux walk of sparkhill and a
requirements-reality audit of blueeel (2026-11-29) and a user-docs audit
this morning (in the inbox). This is its first risk audit; no risk audit
of sparkhill has run before. `blueeel/` itself is not deployed (its threat
model says so), so the target is sparkhill, which serves the live Blue Eel
app and the Spark Hill website.

## Scope

Through the lens of the people at risk, mostly children learning to write
and the adults with them: what Blue Eel keeps and where
(`webapp/src/settings.rs`, `progress.rs`), every `document::eval` call and
what reaches it, URL parameters, both `_headers` files and their CSPs,
`docs/threat.toml`, Web Analytics in `infra/src/stacks/mod.rs`,
dependency scans (read-only `cargo audit` on a lockfile generated in a
scratch copy of `webapp`, and on `website/Cargo.lock`; `npm audit` on both
`package-lock.json` files), `.github/dependabot.yml`, and the Pages
deployment list for Blue Eel's Pages project as it was then (read-only API).

## Findings

### 1. The live app is built from unlocked dependencies

`sparkhill/webapp/.gitignore` ignores `Cargo.lock`, and the crate is not in
a workspace, so each deploy resolves its 188 crates afresh. Dependabot has
only an npm entry for `/sparkhill/webapp`, and SEC-003 and SEC-006 start
from tracked lockfiles, so nothing ever audits the Rust that ships to
children's devices. A scan of today's resolution is clean (`cargo audit`:
no advisories), which is luck rather than control. `blueeel/` ignores its
lockfile too.
Issues: `webapp/commit-cargo-lock` (priority; closed 2026-12-19, `blue_eel` tracks its `Cargo.lock`),
[audit-deployable-crates-have-lockfiles](../../../chores/issues/audit-deployable-crates-have-lockfiles.md).

### 2. The CSP allows eval because the app runs on it

`script-src` has `'unsafe-eval'` (and `'unsafe-inline'`, already tracked)
because about 20 `document::eval` calls send JavaScript source built with
`format!`. Every value spliced in is quoted with `serde_json`, and tests
cover it (`keys_are_quoted_safely_in_javascript`; the settings test that
saves a name containing `'); alert(1); ('`). URL input is filtered to known
letters and words (`known_expressions`) before it reaches eval. So no
injection today, but the CSP gives no second line of defence.
Issue: [blue-eel-csp-without-eval](../../issues/blue-eel-csp-without-eval.md) (was `webapp/drop-unsafe-eval`).

### 3. A learner's name and progress can not be removed

Names typed as **Student** and each name's progress stay in `localStorage`
for good; the only way out is clearing site data. On shared classroom
tablets that keeps children's names on the device, and typing another
child's name opens their progress.
Fixed 2026-12-20: **Forget this learner** in Practice settings ([forget.rs](../../blue_eel/src/forget.rs)); was issue `blue-eel-forget-a-learner-on-device` (before that `webapp/forget-a-learner`).

### 4. The threat model is out of date

SPK-T1 relies on `github-main-ruleset`, but the gate writes `main`, and
this week `main` was force-pushed by the GitLab mirror and #1095 deployed
without merging. The summary says "no outside service", but the website
allows Cloudflare Web Analytics and links to Nextdoor. No threat covers
learner data on shared devices or the CSP's `unsafe-*` sources.
Fixed 2026-12-19: SPK-T1 now names the gate, the deploy guard and break-glass,
the summary names the outside services, and SPK-T17 to SPK-T19 cover
learner data on shared devices, the website's inline script and its
analytics and outside links (Blue Eel's `unsafe-eval` is SPK-T15).

## Smaller notes

- Neither site sends `Permissions-Policy` or `Cross-Origin-Opener-Policy`.
  Fixed 2026-12-19: both `_headers` files now send them.
- Good: Blue Eel has no Web Analytics site in `infra` (`sparkhill_webapp`
  has no `.web_analytics()`), `connect-src 'self'`, `Referrer-Policy:
  no-referrer`, no cookies, and the no-request smoke test runs in cd.
- `website/Cargo.lock`: `cargo audit` reports only allowed warnings
  (chrono, paste and pin-utils unmaintained; pin-project-lite 0.2.16
  yanked). `npm audit` finds nothing in either project.
- Every past production deployment stays reachable at its own hash URL
  (25 listed, back to 2026-11-28), so an old build stays public after a
  fix. Pages behavior; worth a line in the threat model.
- Nightly CD failed for `sparkhill/cloudflare` (the website) on
  2026-12-04 ([run](https://github.com/jimhillr/monorepo/actions/runs/47407149278)); push deploys still land.

## Already tracked

- Dropping `'unsafe-inline'` with Dioxus 0.7:
  [webapp-dioxus-0-7-for-design-system](../../issues/webapp-dioxus-0-7-for-design-system.md).
- Keeping Blue Eel analytics-free:
  [blue-eel-no-analytics-guard](../../issues/blue-eel-no-analytics-guard.md),
  [blue-eel-analytics-free-in-requirements](../../issues/blue-eel-analytics-free-in-requirements.md).

## Not checked

- The live site: pages.dev is blocked from the audit sandbox, so headers
  were read from `_headers` and the cd results, not fetched.
- Licences of dependencies (SEC-003 doesn't check them yet).
- The Nextdoor link target and the website's content.
