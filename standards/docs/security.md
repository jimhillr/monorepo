# Security

The security rules every project follows, and the checks that enforce them.
Each project's own security design is its threat model,
[`docs/threat.toml`](#threat-models), checked by `risk check`. Why each
rule exists, and the later phases (drift detection, the PR security summary,
the weekly live check), are in the
[threat check plan](../../risk/docs/plans/2026-11-threat-check.md). How to report a
vulnerability is in the root [SECURITY.md](../../SECURITY.md). The bug bounty
is owned by the risk domain: [risk decision 0001](../../risk/docs/decisions/0001-bug-bounty-program.md).

## Rules

1. **No non-public data on a public surface.** Anything that isn't public
   (personal data, Jim-only dashboards, money, repo state) is served only
   behind sign-in or Cloudflare Access. Pages preview URLs count as public
   surfaces too: a project whose production site is behind Access has its
   previews behind Access as well.
2. **Sign-in is Auth0 authorization code with PKCE.** No client secret in a
   web, desktop or mobile build. Servers verify tokens for issuer, audience,
   expiry and algorithm. Callback URLs are only on our own hosts, plus
   `localhost` for development.
3. **Every public web surface sends security headers:** a
   `Content-Security-Policy`, `X-Content-Type-Options: nosniff`, a
   `Referrer-Policy`, `frame-ancestors` in the CSP (or `X-Frame-Options`) and
   `Strict-Transport-Security`, from a committed `_headers` file or the
   Worker.
4. **Secrets live in GitHub repository secrets or Worker secrets, never in
   files.** Each has the narrowest scope that works (a read-only token where
   reading is enough). Local copies go in `.env` or `.dev.vars`, which git
   ignores; commit a public `<name>.example` instead.
5. **Workflows are least-privilege.** `permissions` are set per workflow or
   job, read-only by default. Secrets go only to jobs that never run PR code.
   Every action is pinned to a full commit SHA with its version in a
   comment (Dependabot's `github-actions` entry bumps both), and
   `actions/checkout` sets `persist-credentials: false` unless the job
   pushes. See [Workflows](#workflows).
6. **Post-quantum cryptography wherever it is feasible (Jim, 2026-12-04).**
   "We should always use post quantum encryption whenever feasible." TLS
   we control negotiates TLS 1.3 with a hybrid post-quantum group
   (X25519MLKEM768): Rust uses `rustls` with the `aws-lc-rs` provider and
   `prefer-post-quantum`, not `ring`. Following the Rust Foundation's
   recommendations (2026-12-04), native Rust builds use `rustls` 0.23.48
   or later, `ureq` 3.6.0 or later, `openssl-sys` 0.9.110 or later against
   OpenSSL 3.5+, the `aws-lc-rs` features of `quinn` and `rcgen`, no
   `ring` and no `native-tls`; the minimums and their reasons are in
   [risk/docs/rust-post-quantum.md](../../risk/docs/rust-post-quantum.md)
   and checked as PQC-101 to PQC-106. New signing, encryption and hashing
   we choose uses ML-DSA, ML-KEM, 256-bit symmetric keys and SHA-384 or
   stronger. A classical-only use that can't move yet (a vendor such as
   Auth0 or GitHub picks the algorithm) is recorded as an exception with a
   reason and review date in the cryptography inventory, and the count of
   classical uses only goes down. Owned by the risk domain:
   [risk decision 0002](../../risk/docs/decisions/0002-post-quantum-cryptography.md),
   with the bill of materials and inventory tooling in its
   [plan](../../risk/docs/plans/2026-12-sbom-and-crypto-inventory.md).
7. **Every live system needs just-in-time, zero trust access (Jim,
   2026-12-07).** "Any live system requires just in time access via zero
   trust." Nobody, person or machine, holds standing access to a live
   system (a deployed service, its data, DNS, a vendor account or a
   forge's settings or `main`). Machines get a credential minted per job
   that expires within hours (forge OIDC or secret management); people
   reach operator pages through Cloudflare Access with short sessions,
   and a page that changes a live system asks for an approval that
   expires. No new long-lived token is added; existing ones are issue
   files that only go down. Owned by the risk domain:
   [risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md),
   built by the [zero-trust plan](../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md).
8. **Agents change live systems only through IaC (Jim, 2026-12-07).**
   "No agent can ever write to a live system without using IaC." An
   agent never writes to a live system by hand (a vendor write API, a
   `wrangler` deploy, secret or remote D1 command, a connector write
   action, a dashboard). The change goes in a pull request and is applied
   by automation from `main`: `infra` for settings, Push Main CI/CD for
   code. Reading to debug is fine. The only exception is a
   [break-glass procedure](../../reliability/docs/plans/2026-12-break-glass-dr.md)
   that Jim starts. Same decision as rule 7.
9. **Credentials are minted, short-lived and easy to rotate (Jim,
   2026-12-07).** "Secrets and credentials are excluded from the IaC
   rule, but we should state that we should minimize the number of human
   processes to build root credentials and use IaC and secret management designs to
   mint new credentials as much as possible making credential lifetimes
   as short as possible and rotation as simple as possible." People make
   only the bootstrap root credentials no automation can, and that count
   only goes down; every other credential is minted by Infra Mint or the
   secret management, never pasted in by hand; lifetimes are per job or
   session where the vendor allows, else the shortest it offers; and
   rotating one is re-running its mint. Rule 3 of
   [risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md).
10. **Every side effect is declared and checked (Jim, 2026-12-16).** "I'd
    like to explore tooling to ensure we don't have undesired side-effects
    ever leaking from our code. This would help us find injected exploits
    missed during code review." Rust code reaches the network, files,
    processes, the environment or JavaScript only where it says so: an API
    on the shared effect list ([`standards/effects/clippy.toml`](../effects/clippy.toml))
    fails clippy unless the item that calls it carries
    `#[expect(clippy::disallowed_methods, reason = "...")]` (or
    `disallowed_types`), and a PR that adds one is labeled `needs-human`, so
    a person approves every new effect. Dependencies and build scripts get
    the same treatment in the later layers of the
    [side-effect guards plan](../../risk/docs/plans/2026-12-side-effect-guards.md).
11. **Never redirect to sign-in on its own; every app has a landing page
    (Jim, 2026-12-20).** "Based on the phishing results we should add a
    standard to never automatically redirect. Every app should have a
    landing page with a login button if not already auth'ed." Chrome
    flagged jimhillr.com as deceptive on 2026-12-20, most likely because
    pane, secrets and the merger sent every visitor straight to a login
    page on another domain (Cloudflare Access), which is how phishing
    pages behave. So:
    - Every app's root URL answers `200` on its own host with a landing
      page: what the app is, who it is for, and a **Sign in** button. A
      visitor who is already signed in gets the app, not the landing page.
    - Sign-in starts only from a person's click on that button (or on a
      sign-in button inside the app). Nothing sends a signed-out browser to
      a sign-in page on its own: no `3xx` to Auth0 or
      `*.cloudflareaccess.com`, no `<meta http-equiv="refresh">`, no script
      that calls `login()` on load.
    - A signed-out visit to a deep link shows the landing page (or the same
      sign-in prompt in the page), on our host, and returns to that link
      after sign-in.
    - Behind Cloudflare Access, Access protects the app's own paths
      (`protect_path`, such as `/app` or `/admin`), never the whole host,
      so `/` stays public and serves the landing page; its Sign in button
      links to the protected path. Access answers a signed-out request
      under a protected path before our code runs, so links we hand people
      (in a thread, an email, an approval card) point at the landing page
      with the target in a `next` parameter (a path on the same host only,
      so it is never an open redirect), never straight into the
      protected path. The landing page shows only public content (rule 1):
      no names, counts or state from behind sign-in.
    - APIs are not apps: a signed-out API call answers `401` or `403`,
      never a redirect.

    Decision [0051](decisions/0051-no-automatic-sign-in-redirect.md).
12. **Public health answers say live or degraded, never why (Jim,
    2026-12-28).** "When it comes to secrets we shouldn't give clues to
    hackers on how to exploit us. We should merely say live or degraded.
    Not why." A path anyone can read (`/livez`, `/readyz`, `/startupz`,
    `/healthz`, `/infoz`, a `/health`, or any other answer a stranger can
    get) says `live` with a `200` or `degraded` with a `503`, and nothing
    about the cause: no secret, setting, binding or vendor by name, whether
    set or missing, no list of checks or `?verbose`, no counts of failures
    and no error text. `/infoz` adds only what was deployed and what another
    program needs to read. The cause goes where only Jim can read it: the
    product's admin page behind sign-in, pane behind Access, or the Worker's
    own log line. A caller refused because a secret is missing hears
    `unavailable`; the log names the secret. The code is public, so this
    hides what is wrong now, not what is checked. Each service has a test
    that its answer names none of its checks.

## Checks

| Code | What fails | Where it runs | Since |
| --- | --- | --- | --- |
| SEC-001 | A secret in a commit: gitleaks' default rules plus ours in [`.gitleaks.toml`](../../.gitleaks.toml) (PostHog personal keys, Auth0 client secrets). | Pre-commit (the staged diff), pre-push (the pushed commits), PR CI (the **Secret scan** job over the PR's commits, part of **CI result**) and `chores creds push` for a change of documents only, which gets no PR CI, through [`standards/scripts/secrets-check.sh`](../scripts/secrets-check.sh). Weekly, every commit on every branch and tag, on our [job runner](../../operate/job_runner/README.md), with the same gitleaks and rules; pane's Secrets in history light shows it. | Phase 1, as an error |
| SEC-002 | `.gitignore` doesn't ignore `.env`, `.dev.vars`, `*.pem`, `*.key`, `*.p12`, `*.jks` or `*.keystore`, or a tracked file is one of them (`*.example` files are allowed). | `//:audit`, through [`standards/scripts/security-check.sh`](../scripts/security-check.sh). | Phase 1, as an error |
| SEC-007 | A workflow, shared script or shared task file runs `git push` other than `evals.sh store`'s push of eval results to the `evals-results` branch, `coverage.sh store`'s push of coverage results to the `coverage-results` branch, and `evals.sh triage`'s push (or delete) of the `evals-triage` branch, which PR triage opens a reviewed pull request from, so CI never writes `main`. No workflow writes `main`: the gate coordinator, the merger Worker on Cloudflare, lands every change itself (forge decision 0007; the `Gate Land` workflow and `chores land` were removed on 2026-12-12). | `//:audit`, through `security-check.sh`. | Phase 1, as an error |
| SEC-006 | A tracked `Cargo.lock` or `package-lock.json` has no entry in `.github/dependabot.yml`, or an entry's directory doesn't exist or has no lockfile (a Cargo workspace has one entry, at its root), or an entry has no `cooldown` of at least 7 days (`default-days: 7`). | `//:audit`, through `security-check.sh`. | Phase 1, as an error |
| SEC-008 | A deploy task (`deploy` or `deploy:*` in a shared task file in `standards/tasks/` or a project's `mise.toml`) builds: it runs `cargo`, `worker-build`, `dx` or another build tool, `mise run`s or depends on a task that isn't a deploy task, or runs `wrangler deploy` from a config that still has `[build]` (wrangler 4 always runs it, so a deploy writes `.wrangler.deploy.toml` without it). Deploy tasks run with the Cloudflare token set, and a dependency's build script or proc macro could read it; `mise run release` builds first in a step with no secrets ([side-effect guards plan](../../risk/docs/plans/2026-12-side-effect-guards.md#layer-3-build-time-code-cant-reach-secrets-deploy-split-sandbox), layer 3). | `//:audit`, through `chores secret-builds`. | 2026-12-19, as an error |
| SEC-009 | A workflow step that holds a stored secret (any `secrets.*` but the job's own `GITHUB_TOKEN`, in its step, job or workflow `env`) builds the same way. The steps still to fix are in [`standards/secret-builds.toml`](../secret-builds.toml), which only shrinks. A build inside a script the step calls isn't seen. | `//:audit`, through `chores secret-builds`. | 2026-12-19, as an error |
| SEC-010 | A Rust project (a folder with a tracked `Cargo.lock`) not listed in [`standards/effects/baseline.toml`](../effects/baseline.toml) has a `clippy.toml` without the effect list, or one that differs from [`standards/effects/clippy.toml`](../effects/clippy.toml) (every `clippy.toml` inside it too, since clippy reads only the nearest); or the baseline names a folder that isn't a project, or one that carries the list. The baseline only shrinks. Clippy itself (`disallowed_methods`, `disallowed_types`, under CI's `-D warnings`) then fails each undeclared effect (rule 10). | `//:audit`, through `chores effects`; clippy in each project's `ci`. | 2026-12-19, as an error |
| SEC-011 | In a checked project, an effect is declared some other way than `#[expect(clippy::disallowed_methods \| disallowed_types, reason = "...")]` on the item: with `allow` (stays quiet once the effect goes), with no reason, crate- or module-wide with `#![...]`, or a `Cargo.toml`, `mise.toml` or shared task file that sets the two lints' level. | `//:audit`, through `chores effects`. | 2026-12-19, as an error |
| SEC-003 | A `Cargo.lock` has a RustSec advisory (vulnerable, unsound, yanked, or an unmaintained direct dependency) or a crate from a source other than crates.io or this repo. Config: [`standards/deny.toml`](../deny.toml), or a project's own `deny.toml`. Licenses are the license audit's job ([licenses.md](licenses.md)). | The hooks and PR CI (**Dependency audit**) for the lockfiles a change touches, through [`standards/scripts/deps-check.sh`](../scripts/deps-check.sh) (by hand over all of them: `all-dependency-audit.yml`), and daily every package in every lockfile against OSV on the [job engine](../../operate/job_engine/README.md), with a light on pane. | Phase 1, as a warning |
| SEC-004 | A `package-lock.json` has a high or critical advisory in a production dependency (`npm audit --omit=dev --audit-level=high`). | Same as SEC-003. | Phase 1, as a warning |
| SEC-005 | A workflow has a medium or high [zizmor](https://docs.zizmor.sh/audits/) finding: `pull_request_target` or `workflow_run` running PR code, template injection into `run:`, secrets reaching PR code, broad permissions or app tokens, credentials persisted by `actions/checkout`, or an action not pinned to a commit. Offline, with our ignores in [`.github/zizmor.yml`](../../.github/zizmor.yml). | The hooks and PR CI (**Workflow audit**, as annotations on the lines) for the workflows a change touches (every workflow when `.github/zizmor.yml` changed), through [`standards/scripts/workflows-check.sh`](../scripts/workflows-check.sh), and daily over all of them on `main`, with the same version and flags, on the [job runner](../../operate/job_runner/README.md), with a light on pane. | Phase 3, as a warning |
| PQC-101 to PQC-106 | A `Cargo.lock` has `rustls` older than 0.23.48 or on `ring`, another crate on `ring`, `ureq` older than 3.6.0, `openssl-sys` older than 0.9.110, or `native-tls` ([rules](../../risk/docs/rust-post-quantum.md)). | `//:audit` over every lockfile, through `chores pqc-deps`. | 2026-12-07, as a warning until [rustls-off-ring](../../risk/docs/issues/rustls-off-ring.md) is done |
| THR-* | A project's [threat model](#threat-models) is missing, breaks a rule above, or has drifted from its code (THR-004). | `//:audit` (and so the hooks and PR CI, for the affected projects), through `chores threat-check` ([chores](../../chores/README.md)). | Phase 2 (THR-004 phase 3), as warnings, except THR-015, an error since 2026-12-23, and THR-002, an error since 2026-12-24 |
| Live | What is deployed doesn't match the threat models (see [Live check](#live-check)). | Weekly, the `public-surfaces` job of our [job engine](../../operate/job_engine/README.md). | Phase 3, as an error |

CodeQL scans our own code (not dependencies): JavaScript/TypeScript and
GitHub Actions on every PR, and Rust weekly, in
`.github/workflows/all-codeql.yml` ([decision 0008](decisions/0008-codeql-rust-weekly.md)).

PR CI also writes a [security summary](#pr-security-summary) and labels the
PR. SEC-003 to SEC-005 and THR-001 to THR-008 and THR-010 to THR-014 become errors in phase 4; see
the plan.

All of these read only repo files, except that gitleaks, cargo-deny and
zizmor have to be installed (cargo-deny also fetches the RustSec advisory database).
`secrets-check.sh` takes it from `PATH`, or runs the pinned version through
`mise exec`. Where neither works (cloud sandboxes can't download GitHub
releases) the hooks print `warning[SEC-001]` and carry on, and PR CI runs the
scan. For a change of documents only there is no PR CI, so `chores creds push`
scans it and refuses to push without gitleaks. Say in the PR that secrets weren't scanned locally. To install it in a
sandbox anyway, `go install github.com/zricethezav/gitleaks/v8@v8.30.1` works
through the Go module proxy. zizmor comes from `PATH` or `mise exec` the same
way; in a sandbox, `cargo install zizmor --version 1.33.1 --locked` works
(a few minutes).

## Workflows

**A zizmor finding (SEC-005).** Fix it the way the finding's help link
says: pin the action (`uses: owner/repo@<40-character SHA> # vX.Y.Z`, the
SHA of that release's tag), add `persist-credentials: false` to the
checkout, pass `${{ ... }}` values to `run:` through `env:` and quote the
variable, or narrow `permissions` to the job that needs them. If it is safe
as it is (a job that has to push with the checkout's token), add an ignore
for that file and rule to [`.github/zizmor.yml`](../../.github/zizmor.yml)
with a comment saying why. A PR that adds an ignore gets `needs-human`. The
findings left are in
`infra/issues/threat-check-zizmor-infra-findings.md`.

## PR security summary

PR CI's **Security summary** job runs `threat summary --base origin/main`
and writes what the PR does to the repo's security files to the job
summary. Security files are each project's `docs/threat.toml` and `docs/risks/`
(compared as one model, so moving an entry between them changes nothing), `_headers`
and `wrangler` configs, the workflows, `.gitleaksignore`, `.gitleaks.toml`,
`deny.toml` files and `.github/zizmor.yml`. It also lists which of SEC-003
to SEC-005 run for the PR. The job sets labels with its `GITHUB_TOKEN`:

- `security` when a security file changed (and takes it off again when none
  does any more).
- `needs-human` when the PR **weakens** security, so PR triage waits for Jim
  instead of merging on green checks. That is: a new reachable surface, a
  surface or its previews made more public (`none`, then
  `cloudflare-access` or `token`, then `auth0`, then `public`), its data made
  more sensitive, a surface that stops naming its headers, a new secret, any
  change to `[auth]`, a deleted or unparseable threat model, a workflow
  gaining a `write` permission (or `write-all`) or starting to use
  `pull_request_target` or `workflow_run`, or a new gitleaks, advisory or
  zizmor exception. The job never removes `needs-human`.

The same job runs `chores effects --base origin/main`, which adds a **Side
effects** table: each effect site the PR adds or removes (an
`#[expect(clippy::disallowed_*)]` with its reason, or a new `extern "C"`
block, which can import any JavaScript API), and the lines it adds in
projects still in the effect baseline that name an effectful API (a
warning to look closely, no label). It labels the PR `needs-human` when it
adds an effect site or weakens the check (an entry off the effect list, a
project back in the baseline, a `clippy.toml` losing its list, a manifest
setting the lints' level). An attacker can write the `expect` line too;
the label, not the lint, is what makes a person look (rule 10).

Permission changes are counted per scope, so moving a `write` grant from the
workflow to two jobs reads as widening; say so in the PR when it happens.

## Secrets

**Not a secret.** When gitleaks flags something that isn't a secret (a test
fixture, a public Auth0 client ID), add its fingerprint (printed with the
finding) to [`.gitleaksignore`](../../.gitleaksignore), under a comment
saying why it is safe. Build test fixtures at runtime instead where you can,
so there is nothing to ignore. A PR that adds an ignore line gets the
`needs-human` label.

**A real secret that reached GitHub.** The repo is public, so the secret is
already out: rewriting history doesn't help. Instead:

1. Remove it from the code and load it from a secret instead.
2. Add a human task in `issues/human/` to revoke and replace
   it, naming the service and the secret (never its value).
3. Once it is revoked, add its fingerprint to `.gitleaksignore` with the date
   it was revoked, so the weekly full-history scan passes again.

A secret caught by the pre-commit hook never left your machine: just remove
it from the change.

## Dependencies

Dependabot opens weekly version bumps for every lockfile. Every entry has a
7-day `cooldown` (`default-days: 7`, SEC-006): a release is bumped only once
it is a week old, so a poisoned upstream release has time to be found and
pulled before the reviewer bot can approve a patch or minor bump with no
person (adversarial review AR-03). Security updates ignore cooldown and open
at once.

**An advisory (SEC-003, SEC-004).** Update the crate or package if you can
(`cargo update -p <crate>`, `npm audit fix`). If you can't now, add a
fix issue file in `issues/` naming the advisory IDs. If it doesn't affect
us, or no fix exists, add it to the `ignore` list of the project's
`deny.toml` (copy `standards/deny.toml` to start one) with a reason and a
review date. A PR that adds an ignore gets the `needs-human` label. The
advisories found on 2026-11-26 are `issues/threat-check-advisories-*.md`. When a project
adds a `Cargo.lock` or `package-lock.json`, add its entry to
`.github/dependabot.yml` in the same PR (SEC-006 fails until you do). Pinned
dependencies from `AGENTS.md` are listed under that entry's `ignore`, so
Dependabot never opens a bump for them.

## Threat models

Every project keeps **`docs/threat.toml`**: what it exposes, who can reach
it, what data it holds, which secrets it uses, how sign-in works, and its
main threats with their mitigations. A library or local tool still has one,
with `access = "none"` surfaces, so a missing file always means "not assessed
yet", never "safe". Prose and diagrams can go in an optional
`docs/threat.md`, which the check ignores. Update the file in any PR that
adds or changes a site, Worker, secret or sign-in, and set `reviewed` to the
day you last checked it against the code.

```toml
reviewed = "2026-11-27"           # YYYY-MM-DD
summary = "Public recipe site; Auth0 sign-in only to edit."
notes = "optional"

# Everything someone outside the repo can reach.
[[surface]]
name = "site"                     # unique in the file
kind = "pages"                    # pages | worker | api | desktop | mobile | cli | library
url = "https://jimhillr-cookbook.pages.dev"   # optional
worker = "jimhillr-cookbook-api"  # optional, worker and api only: the Worker's name when no url is on its workers.dev address
access = "public"                 # public | auth0 | cloudflare-access | token (a machine's shared secret) | none (not deployed)
data = "public"                   # public | personal | private (Jim-only) | secret
previews = "public"               # pages only, and required there: what preview URLs expose
headers = "cookbook/web/public/_headers"      # repo-relative; required when public and web
notes = "optional"

# Every route a worker or api surface answers (THR-010). access and data
# default to the surface's.
[[surface.endpoint]]
path = "/api/me"                  # starts with /; * matches one or more segments
methods = ["GET", "HEAD"]         # empty means any
access = "auth0"                  # optional
data = "personal"                 # optional
notes = "optional"

# Names, never values.
[[secret]]
name = "CLOUDFLARE_API_TOKEN"
where = "github"                  # github | worker | auth0 | local
used_by = ["push-main.yml deploy step"]
scope = "Pages edit on one account; no Billing, no DNS"
setting = "cloudflare-api-token-scopes"       # its id in standards/settings.toml

[auth]                            # only when people sign in
provider = "Auth0"
flow = "authorization-code-pkce"  # | authorization-code | client-credentials (servers only)
audience = "https://cookbook/api"
callbacks = ["https://jimhillr-cookbook.pages.dev/callback", "http://localhost:8080/callback"]
setting = "auth0-cookbook-app"    # optional, its id in standards/settings.toml

# The main threats, STRIDE-tagged. Short: the deep review keeps the long form.
[[threat]]
id = "COOK-T1"                    # unique in the file
stride = "spoofing"               # spoofing | tampering | repudiation | information-disclosure
                                  # | denial-of-service | elevation-of-privilege
what = "Someone edits recipes without signing in."
mitigation = "The Worker verifies the Auth0 JWT (issuer, audience, expiry, RS256) on every write."
surface = "edit API"              # optional; without it the threat covers every surface
eval = "COOK-E12"                 # optional: an eval in evals.toml that proves it
covers = ["raw-html"]             # optional: detector ids this threat accounts for (THR-004)
```

`risk check` (the [`risk`](../../risk/) project) reads only repo files
and reports:

| Code | Warns when |
| --- | --- |
| THR-001 | A project (a top-level directory with a `mise.toml`) has no `docs/threat.toml`. |
| THR-002 | The file doesn't parse, has an unknown field or value, sets `previews` on a surface that isn't on Pages, or a file in `docs/risks/` is in the wrong place, isn't named by its ID, or names a surface the model doesn't have. **An error**: it fails the audit, because the live check and the public surfaces inventory can't use a model they can't read. |
| THR-003 | A `public` surface holds data that isn't `public` (rule 1), or a Pages surface doesn't say what its previews expose or they are more open than production. |
| THR-004 | **Drift:** the project's files show something the file doesn't account for, found by the shared detectors (see "Drift" below): a Pages site or Worker with no surface of that kind, a `DEPLOY_URL` host no surface's `url` is on, a stored-data binding while every reachable surface says `data = "public"`, a `wrangler secret put X` with no `[[secret]]` `X`, a sign-in library with no `[auth]`, or a risky construct no `[[threat]]` `covers`. Also a `covers` naming a detector that doesn't exist. |
| THR-005 | A secret has no `scope`, no `setting`, or a `setting` that isn't in `standards/settings.toml`; or a workflow named after the project (`<project>.yml` or `<project>-*.yml`, `_` written `-`) reads a `secrets.X` the file doesn't list (rule 4). |
| THR-006 | `[auth]` breaks rule 2: a provider other than Auth0, the `implicit` or `password` flow, a flow that needs a client secret in a project with a `pages`, `desktop` or `mobile` surface, a callback off our hosts (this file's surface URLs or a `jimhillr-*` Pages project, plus `localhost`) or over plain `http`, or an unknown `setting`. A native app's own URL scheme is allowed. |
| THR-007 | A `public` `pages`, `worker` or `api` surface has no `headers`, the file doesn't exist, or it doesn't set every header in rule 3. |
| THR-008 | A surface whose `access` isn't `none` has no `[[threat]]` covering it, a threat has no `mitigation`, or names a surface the file doesn't list. |
| THR-009 | `reviewed` is more than 180 days old. Always a warning. |
| THR-010 | A reachable `worker` or `api` surface lists no `[[surface.endpoint]]`, or an endpoint path doesn't start with `/` (THR-002). |
| THR-011 | An endpoint answers with `access = "public"` but serves data that isn't `public` (rule 1, one route at a time). |
| THR-012 | A host the IaC makes public (a Worker's workers.dev, a route or custom domain, a Pages project, a DNS record in an `infra` stack) is on no surface's `url` (see [Public surfaces](#public-surfaces)). |
| THR-013 | A Worker's `wrangler.toml` doesn't set `workers_dev` explicitly, or doesn't set `preview_urls = false`: Cloudflare's defaults are open, and each uploaded version stays callable on its own public URL with today's secrets. |
| THR-014 | `risk/docs/security.txt` has no `Contact`, or one that isn't on our own domain (never a personal inbox or a git host), not exactly one `Expires` (RFC 3339, not past, at most a year out), or no `Policy` on our own domain; or a project that deploys static files (a Pages project or a Worker with `[assets]`) has no `# affected-by:` line naming that file (see [security.txt](#securitytxt)). |
| THR-015 | A risk ID, surface or secret is listed twice, or a file in `docs/risks/` repeats a route its surface already has. **An error**: it fails the audit, because two changes picked the same ID. |

Run it with `cargo run --quiet --manifest-path chores/Cargo.toml --
threat-check` (every project, or `--projects a,b`); the audit passes it the affected projects in the hooks
and PR CI.

### One file per entry

Add a new entry as **its own file** in `docs/risks/`, not at the end of
`docs/threat.toml`, so two PRs that each add one don't edit the same lines
(the reasons are those of
[decision 0054](decisions/0054-one-file-per-requirement.md), which does this
for requirements). `risk check`, the PR security summary, the live check and
the public surfaces inventory read both places as one risk model, in every
project.

| File | Holds |
| --- | --- |
| `docs/threat.toml` | `reviewed`, `summary`, `[[secret]]`, `[auth]` and the entries that haven't moved yet. Still required. |
| `docs/risks/<ID>.toml` | One risk: the fields of a `[[threat]]`. The file is named by its `id`. |
| `docs/risks/surfaces/<name>.toml` | One surface: the fields of a `[[surface]]`. Its own endpoints are `[[endpoint]]` tables, or files of their own. |
| `docs/risks/endpoints/<name>.toml` | One route: the fields of a `[[surface.endpoint]]`, plus `surface`, the `name` of the surface that answers it, in either place. |

```toml
# cookbook/docs/risks/COOK-T9.toml
id = "COOK-T9"
stride = "tampering"
what = "Someone changes another cook's list."
mitigation = "Every write checks the list's owner."
surface = "edit API"
```

```toml
# cookbook/docs/risks/endpoints/api-lists.toml
surface = "edit API"
path = "/api/lists"
methods = ["GET", "POST"]
data = "personal"
```

For a new risk take the next free ID in both places. Two open PRs that
pick the same ID add the same file, so the gate refuses the second until it
takes another ID. An ID, surface or route that is in both places is an error
(THR-015). Adding a file needs no edit to `docs/threat.toml`; change
`reviewed` only when you checked the whole model. The entries still in
`docs/threat.toml` stay there until
[their to-do](../../risk/issues/move-risk-entries-to-files.md) moves them.

### Drift

THR-004 keeps the file true to the code. It reuses the cost check's
detectors in [`standards/radar/detectors.toml`](../radar/detectors.toml)
(one engine reads each project's tracked files for both checks, the same
way, see [cost.md](cost.md#detectors)): a detector's `threat` field says
what a match implies here.

| `threat` | Detectors | The file needs |
| --- | --- | --- |
| `pages` | a `wrangler.toml` with `pages_build_output_dir` | a `kind = "pages"` surface |
| `worker` | a `wrangler.toml` with `main` | a `worker` or `api` surface |
| `url` | `DEPLOY_URL = "https://..."` in a `mise.toml` | a surface whose `url` is on that host |
| `storage` | `d1_databases`, `kv_namespaces`, `r2_buckets` bindings | a reachable surface whose `data` isn't `public`, or a `[[threat]]` that `covers` the detector and says why the data is public |
| `secret` | `wrangler secret put X`, `wrangler pages secret put X` | a `[[secret]]` named `X` |
| `auth` | an `@auth0/` package or `auth0` crate | an `[auth]` table |
| `risk` | `cors-any-origin` (`Access-Control-Allow-Origin: *`), `raw-html` (`dangerouslySetInnerHTML`, `dangerous_inner_html`, `innerHTML =`, `new Function(`) | a `[[threat]]` with `covers = ["<detector id>"]` whose mitigation says why it is safe |

Secrets a workflow passes are THR-005's job. A false match (a test that
stubs a CORS reply, say) goes in `[[exempt]]` in `detectors.toml` with a
reason, like any other detector.

## Live check

The `public-surfaces` job of our own [job engine](../../operate/job_engine/README.md)
also asks each live site whether it answers as its threat model says, when
[its weekly run](#public-surfaces) has listed the account. The rules are
`risk_model`'s `check_live`; anything they find is in the report's
`mismatches`, and the "Threats: public surfaces" light turns red and names
the first few.

- **Unclaimed deployments.** Every Pages project and Worker a
  `wrangler.toml` defines must be claimed by a surface: a Pages project when
  a surface's `url` is on `<name>.pages.dev` or one of its custom domains, a
  Worker when a surface's `url` is on `<name>.<account>.workers.dev` or its
  `worker` is the Worker's name (a private Worker, or one only on a custom
  domain, has no workers.dev address). Claim it in the owning project's
  `docs/threat.toml`. One that no `wrangler.toml` defines (a stray such as
  `pane-dbc.pages.dev`) is the inventory's finding, so it is named once.
- **Access.** Each reachable web surface's `url` (globs skipped) and the
  newest preview of each claimed Pages project are requested once, without
  following redirects. A `cloudflare-access` surface (or preview) must
  redirect to `*.cloudflareaccess.com`; an `auth0` or `token` API must
  answer `401` or `403`, so its `url` names a route that needs the token
  (`/api/me`), not a public landing route; a `public` one must answer below `400` and not
  redirect to Access. Rule 11 changes the first: once
  [risk/issues/live-check-landing-pages.md](../../risk/issues/live-check-landing-pages.md)
  is done, a `cloudflare-access` surface's `/` must answer `200` (its
  landing page), only its protected paths redirect to Access, and any app
  whose `/` redirects to another host fails.
- **Headers.** A public surface that answers `2xx` must send every header
  in rule 3.
- **security.txt** (THR-014). Each `public` surface whose `url` is a whole
  site (no path) has its `/.well-known/security.txt` requested too: it must
  answer `200` with a file that passes THR-014, or redirect to another
  `security.txt` on our own domains (`jimhillr.com` to `www`). Within 30
  days of `Expires` it fails with a reminder: bump `Expires` in
  `risk/docs/security.txt`; the `affected-by` lines redeploy every site.

Requests send the `jimhillr-threat-live` user agent and
`x-jimhillr-synthetic: 1`, so analytics can leave them out, and no
credential. A site that doesn't answer within 10 seconds is asked once
more, then reported as not answering.

## security.txt

Every site serves `/.well-known/security.txt`
([RFC 9116](https://www.rfc-editor.org/rfc/rfc9116)), so a security
report has a home we own once the repository is private and GitHub's
private vulnerability reporting goes with it
([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md)).
There is one source, [risk/docs/security.txt](../../risk/docs/security.txt):
`Contact` is `security@jimhillr.com` (never a personal inbox), `Policy` is
<https://www.jimhillr.com/security> (the `www` site's page), and `Expires`
is at most a year out. The shared deploy tasks
(`standards/tasks/cloudflare-pages.toml`, `cloudflare-worker-assets.toml`,
`bevy-game.toml`) copy it into the static output beside `version.json`, so
the text can't drift between sites, and each deploying project names it on
an `# affected-by:` line, so a change redeploys them all. THR-014 checks
the file and those lines in the audit; the [live check](#live-check) checks
what each site answers. API-only Workers and hosts behind Access don't
serve it yet ([to-do](../../risk/issues/security-txt-api-and-access-hosts.md)),
and mail to `security@` waits on the inbox Email Worker
([to-do](../../design_system/issues/privacy-inbox-worker.md)).

## Public surfaces

Jim, 2026-12-09: "With our architecture moving to deny by default ... we
should inventory every public domain and its API surface and audit that
those surfaces are within the safety of our risk and privacy standards",
and "create a process to have it run and be a part of our badges /
dashboard."

**Deny by default.** Nothing is public unless the IaC makes it public and a
threat model claims it. Every host a `wrangler.toml` or an `infra` stack
exposes is on some surface's `url` (THR-012), every route a Worker or API
answers is a `[[surface.endpoint]]` with its access and data (THR-010,
THR-011), and a Worker sets `workers_dev` and `preview_urls = false`
itself rather than taking Cloudflare's open defaults (THR-013). An internal
route that only another Worker calls uses a service binding, not a public
URL.

**The inventory** is generated, never committed:

```bash
cargo run --quiet --manifest-path risk/Cargo.toml -p risk_cli -- surfaces
# JSON, for pane or a script; --strict exits 1 on any finding.
cargo run --quiet --manifest-path risk/Cargo.toml -p risk_cli -- surfaces --json
```

It lists every public host (each `wrangler.toml`, the `infra` stacks'
`main.tf.json`) with the project and surface that claim it, every endpoint
from the threat models, and the domain names held
([infra/docs/domains/](../../infra/docs/domains/README.md)). THR-010 to
THR-013 also run in `threat check`, so the audit warns on a change that
opens something without claiming it.

**The weekly run.** The `public-surfaces` job of our own
[job engine](../../operate/job_engine/README.md) compares the live account
with that inventory once a week (Jim, 2026-12-09: "More like once a week"),
the day after a change on `main` to a `wrangler.toml`, a threat model, the
`infra` output or a domain file, and whenever someone presses **Run now** on
pane. With its own read-only Cloudflare token it reads each Worker's
workers.dev and preview URL settings, each Pages project's domains and the
Access applications. It finds a live Worker or Pages project no
`wrangler.toml` defines (only a warning in the report when
`standards/resources.toml` keeps or retires it), a Worker with workers.dev
or preview URLs on that its `wrangler.toml` turns off or leaves to the
default, a custom domain no IaC defines, and an Access application no
`infra` stack defines (rule 8), besides THR-012 and THR-013. The same run then
asks each live site what it answers ([Live check](#live-check)). The inventory
and what it found go to `reports/public-surfaces.json` in operate's private
bucket, and the "Threats: public surfaces" light on pane's Health page is
red and names the first few findings, or says what couldn't be read. A
finding is fixed in the owning project like any audit finding, and an audit
of what the surfaces expose is recorded in `risk/docs/audits/`
([first audit](../../risk/docs/audits/2026-12-09-public-surfaces.md)).

## GitHub security settings

GitHub's own code security is the server-side net behind the checks above:
push protection rejects a push with a known secret before it reaches any
branch (our hooks can be skipped, and PR CI runs only after the push),
secret scanning also reads issues and PR comments, Dependabot alerts fire
as soon as an advisory is published against a dependency that hasn't
changed, and private vulnerability reporting lets outsiders report a hole
without a public issue. All are free on this public repo, and none was on
by default.

The `github` stack in `infra` holds secret scanning, push protection,
Dependabot alerts and security updates. Private vulnerability reporting has
no OpenTofu resource, so Jim set it by hand
([runbook](runbooks/github-code-security.md)), and the weekly
[infra drift check](../../operate/docs/runbooks/infra-drift.md) turns its
light red if it is ever turned off.
