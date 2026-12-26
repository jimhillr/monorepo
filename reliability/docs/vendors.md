# Vendor register

Every job an outside vendor does for us, with its three seats ([vendor-redundancy.md](vendor-redundancy.md), REL-101). First edition: 2026-11-29.

How to read it:

- **Seat states** are `named`, `designed`, `ready` and `on` (REL-104). "none" means no candidate yet.
- **Candidates are not approvals.** Any vendor here that isn't already approved in AGENTS.md needs Jim's sign-off before it is used.
- **Prices are estimates** unless a source is given. FluxCloud prices are worked out from the price list in [forge decision 0002](../../forge/docs/decisions/0002-hosting-direction-flux-oxide.md). Other vendors' free plans are as last known and are marked "unverified"; the first issue for each row checks them against the vendor's page before anything is built.
- **Class** is the reliability class in [uptime.md](uptime.md): A (end users feel it), B (our own work stops), C (we lose convenience or history).

## Summary

| # | Dependency | Owner | Class | Port | SaaS A | SaaS B | Self-hosted | Shape |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Git hosting, review and CI runners | forge | B | git, plus `chores` for CI and the gate | GitHub: `on` (agent account being restored) | GitLab: `on` | Forgejo on FluxCloud: `designed` | One decides, all carry |
| 2 | Static site hosting | deploy | A | A folder of files keyed by commit SHA, plus a headers file | Cloudflare Pages: `on` | GitLab Pages or GitHub Pages: `named` | A static file server on FluxCloud: `named` | All serve |
| 3 | Compute for our services | deploy | A for product services, B for dev-plane ones | A Rust HTTP service core with a thin adapter per host | Cloudflare Workers: `on` | Fastly Compute, or a container host: `named` | The same service as a container on Flux: `named` | All serve when stateless |
| 4 | Service data | each service's domain, through `luggage` | A | `luggage` (typed, backend-agnostic persistence), SQL underneath | Cloudflare D1 and Durable Objects: `on` | Turso or Neon: `named` | SQLite with streaming replication on our own nodes: `named` | One decides, all carry |
| 5 | DNS | infra | A | A zone defined once in `infra` | Cloudflare DNS: `on` | A second DNS host: `named` | Authoritative DNS on our own nodes: `named` | All serve |
| 6 | DNS name registration | infra | A | None: a name lives at one registrar | Porkbun: `designed` for `jimhillr.com` and `eel.education` (both at AWS Route 53 until the transfer, infra decision 0001; [plan](../../infra/docs/plans/2026-12-move-domains-off-aws.md)) | Exception: Cloudflare Registrar named as the transfer target only | Exception: not possible | Exception |
| 7 | Sign-in | `auth_sdk` | A | OIDC | Auth0: `on` | Zitadel Cloud: `designed`, off and holding no user data ([auth_sdk decision 0004](../../auth_sdk/docs/decisions/0004-backup-sign-in-vendor.md) , Logto Cloud runner-up) | An OIDC server on our own nodes: `named` (selection backlogged: [issue](../../auth_sdk/issues/self-hosted-sign-in-selection.md)) | Accept any |
| 8 | Product analytics and session replay | each product | C | An event call in our own code | PostHog (US): `on` for Cookbook | Cloudflare Web Analytics and our telemetry Worker: `named` | Self-hosted analytics: `named` | All serve |
| 9 | Logs, metrics and uptime probes | operate | B | OTLP for telemetry, HTTP probes of `/livez` and `/readyz` | Cloudflare (Workers logs, Analytics Engine, the watchdog Worker): `on` | Probes run from forge CI schedules: `named` | A probe and log service on FluxCloud: `named` | All serve |
| 10 | Paging | operate | B | `send(page)` in the watchdog: a key, a level, words and a link ([operate decision 0005](../../operate/docs/decisions/0005-three-alarm-levels.md)) | Web Push to pane on the phone, carried by the browser maker's free push service: `designed` | PagerDuty Free: `named`, needed before the first high page, Jim to approve | ntfy on FluxCloud: `named` | All serve for high pages, the first that answers for low |
| 11 | Secret storage and secret management | secrets | B | Names and scopes in `secrets.toml`, values minted by Infra Mint | GitHub secrets and Cloudflare secrets: `on` | GitLab CI variables: `on` | A secrets server on our own hardware only: `named` | All serve (each host holds its own copy) |
| 12 | OpenTofu state | infra | B | OpenTofu's HTTP backend | `tofu_state` on Cloudflare Workers and D1: `on` | GitLab-managed OpenTofu state: `named` | `tofu_state` as a container: `named` | One decides, all carry |
| 13 | Backup storage | reliability (backups) | A | The S3 API, with age-encrypted objects | Cloudflare R2 with a bucket lock, key only in Secrets Store: `designed` (decided 2026-11-28, [decision 0004](decisions/0004-backups-in-r2-with-a-key-nobody-holds.md), not yet on) | A second object store with object lock and its own key: `named`, must be on before any product writes user data to D1 ([issue](issues/backups-second-seat.md)) | An S3-compatible store on FluxCloud: `named` | All serve |
| 14 | AI coding agents | standards | B | `AGENTS.md`, Agent Skills and `chores` | Claude Code: `on` | A second coding agent: `named` | Open-weight models: `named` | Accept any |
| 15 | Housing data for homer | homer | C | Homer's own fetch trait | RapidAPI (Zillow data), free plan: `on` | Exception: every alternative costs money | Exception: the data is the vendor's | Exception |
| 16 | Payments | cost | A once live | The `pay_core` `Seat` port (hosted checkout with attribution, settled receipts) and HTTP 402 | Stripe: `designed` (cost decision 0001, accepted 2026-12-06; `on` once the portal takes its first payment) | Polar: `named` | BTCPay Server on FluxCloud: `named` | Accept any |
| 17 | Rented compute for self-hosted seats | reliability | Follows what runs on it | A container image and a tunnel | FluxCloud: `designed` (approved 2026-11-28) | A plain VPS host: `named` | Our own FluxNodes, then Oxide: `named` | All serve |
| 18 | Just-in-time access to live systems | risk (secrets builds it) | B, and A for anything that guards users' data | A signed, short-lived identity token (OIDC/JWT) checked by `secrets_access` | Cloudflare Access: `on` for pane and secret management's admin pages | Tailscale or Pomerium Zero: `named` | Pomerium Core on FluxCloud: `named` | Accept any |
| 19 | Authorization (who may do what in an app) | `auth_sdk` | A | A SpiceDB schema and relationships, and `check(subject, permission, resource)` in `auth_sdk_authz` | AuthZed Cloud (managed SpiceDB): `named` | Permit.io: `named` | Our `auth_sdk_authz` engine in each product's Worker: `designed` (auth_sdk decisions 0001 and 0002); SpiceDB on FluxCloud: `named` | One decides, all carry |
| 20 | Live NFL scores for Bear Down | bear_down | A while games are on | The `Source` trait and the `bear-down-live/1` file ([bear_down/live](../../bear_down/live/README.md)) | BALLDONTLIE, free plan: `designed` (signed off by Jim 2026-12-12; [bear_down decision 0015](../../bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md)) | TheSportsDB Small Business, $20 a month: `named` | Finals from nflverse in the build and the kickoff clock in the page: `on` | One shown, the page falls back |
| 21 | Browser check before a product API gives a site pass | each product with an API ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)) | A while scores are shown | `siteverify` in `pay_gate::turnstile`: a token in, a yes for the site and action out | Cloudflare Turnstile, free: `designed` for Bear Down (widget by Infra Mint) | hCaptcha or Friendly Captcha free plans: `named` (unverified) | A sign-in pass (`auth_sdk` token) for products with sign-in: `named`; for an anonymous page, the page shows no live data | One decides, the page falls back |
| 22 | Sign-in email (verification links, password resets) | `auth_sdk`, `infra` | A | SMTP from Auth0, From `sign-in@jimhillr.com` with SPF, DKIM and DMARC on our own domain | Cloudflare Email Service on Workers Paid: `on` (Jim picked it 2026-12-15, [Workers Paid](../../standards/docs/runbooks/turn-on-workers-paid.md) on the same day) | Resend free (3,000 a month, 100 a day, unverified): `named`; Auth0's built-in test sender is today's fallback, but Gmail flags it | A mail server on FluxCloud: `named` (mail from a new IP lands in spam) | One sends at a time |
| 23 | Compute for Bear Down's odds | bear_down | A while games are on (a late final leaves older odds on a working page) | The `bear_down` binary: the inputs key decides whether to simulate, and the 32 guides go to D1 as `bear_down_core::odds` rows ([bear_down decision 0019](../../bear_down/docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 7) | GitHub Actions free runner, started by the game-day schedule and Weekly CD: `on` | Cloudflare Containers on Workers Paid, started by Bear Down's live Worker on each final: `on` (turned on 2026-12-21, live from the first deploy after Infra Mint grants Containers Write; [plan](../../bear_down/docs/plans/2026-12-odds-compute-on-final.md)) | A runner on FluxCloud: `named` | One computes; the inputs key stops repeats |
| 24 | Site reputation (is any of our hosts flagged as phishing or malware) | standards ([web.md](../../standards/docs/web.md) WEB-503, [decision 0052](../../standards/docs/decisions/0052-search-presence-and-reputation.md)) | A (a flag puts a warning in front of every user of the domain) | `chores search` asks each seat about every host and reports one verdict per host | Cloudflare URL Scanner, free plan: `designed` | Google Web Risk Lookup API (free to 100,000 lookups a month, needs a Google Cloud billing account): `named`, Jim to approve | Our own phishing-pattern probe in `chores search` (WEB-505): `designed` | All serve. Search presence itself (Search Console, Bing Webmaster Tools) is an exception: each is the only view of its own engine |
| 25 | Image model for picture book art (Psy-Ents version 4) | psy_ents | C | The `ImageSeat` trait in `psy_ents/cli`: an item (prompt, reference pictures, picture to edit) out, one picture back ([psy_ents decision 0002](../../psy_ents/docs/decisions/0002-v4-ai-art-pipeline.md)) | Flow with Nano Banana, run by Jim on his Google AI Pro plan: `designed` | The Gemini app with the same model, run by Jim: `named` | FLUX.2 klein 4B or Qwen-Image-Edit 2511 (Apache 2.0) on a rented GPU, called by the pipeline: `named`, off | One paints each picture; the run record names the seat |
| 26 | Linux steps for scheduled jobs and, later, CI and deploys | operate | B | The `job-runner` binary: `POST /run {step, sha, inputs}` runs one step from the allow-list on a read-only checkout and answers its exit code and log ([off-Actions plan](../../operate/docs/plans/2026-12-off-github-actions.md), "Linux steps for the job engine") | GitHub Actions runners (today's workflows): `on` until each job moves | Cloudflare Containers on Workers Paid, started by the job runner Worker (`operate/job_runner`): `designed` (`on` from its first deploy) | The same image on a FluxCloud runner: `named` | One runs each step |

## Notes on each

### 1. Git hosting, review and CI runners

The model for the rest. Designed in [two forges, no primary](../../forge/docs/plans/2026-11-two-forges-no-primary.md): a coordinator on Cloudflare orders merges, the gate job builds one deterministic commit, and both forges get the same SHA. Forgejo on FluxCloud is the third seat at about $5 to $8 a month (forge decision 0002). Catch-up is a fast-forward push. GitHub-only features (CodeQL, Dependabot) stay on where free, and nothing relies on them (forge decision 0001).

The second seat already paid for itself: when GitHub suspended the agent account on 2026-11-28, work moved to GitLab.

### 2. Static site hosting

The easiest win and the next one to build. A site is a folder of files built once from a commit, so every seat can serve the same artifact.

- **SaaS B:** GitLab Pages or GitHub Pages. Both come with vendors we already use and are free for public projects (limits unverified). Cost: $0 now, at 5x and at 100x for sites of our size.
- **Self-hosted:** a small static file server in a container on FluxCloud. About $1 a month now by FluxCloud's price list (0.1 core, 100 MB, 1 GB, which is under the $0.99 minimum), about $1 to $3 at 5x, and it moves to our own nodes at 100x.
- **What has to be solved:** security headers. Our sites set a strict Content Security Policy through Cloudflare's `_headers` file, and as far as we know neither forge's Pages product lets a site set response headers (to be checked). A seat that can't send the headers fails the port's conformance suite, so either the policy moves into a `<meta>` tag where that is allowed, or the forges' Pages are ruled out and a different SaaS B is named.
- **The switch is DNS** (row 5): which seats a hostname points at.

### 3. Compute for our services

The hardest row, and the one where a Cloudflare account problem would hurt most: pane's API, the telemetry Worker, `tofu_state`, the merger and gate coordinator, secret management and the feature flags service all run on Workers.

- **Port:** write each service as a plain Rust HTTP service (a request in, a response out, with storage and time passed in), and keep the Workers bindings in a thin adapter. The same core then builds for Workers, for another Wasm host and as a native container.
- **SaaS B candidates:** Fastly Compute, which runs Rust compiled to Wasm, or a container host that runs the same image as the self-hosted seat. Free plans unverified. Any of them is a new vendor.
- **Self-hosted:** the native build in a container on Flux, behind a tunnel. About $1 to $2 a month for each small service on FluxCloud now.
- **Limits:** a service that holds secrets (secret management, the gate) can't run on shared FluxCloud nodes (REL-110). The gate coordinator is a serializer, so only one copy may decide at a time. Its second seat is a standby that takes over by a switch, and until then merges fail closed, which the forge plan already accepts.

### 4. Service data

- **Today:** D1 has one primary in one region, with read replicas in every region when a Worker uses the Sessions API. A Durable Object lives in one location chosen when it is created and doesn't move ([Cloudflare docs](https://developers.cloudflare.com/durable-objects/reference/data-location/), checked 2026-11-29).
- **Port:** `luggage`, which exists to make persistence typed and backend-agnostic. Products use it instead of D1 calls.
- **SaaS B candidates:** Turso (SQLite-compatible, so the closest fit; on Hold in the tech radar today) or Neon (Postgres; in Assess). Free plans unverified.
- **Self-hosted:** SQLite with streaming replication, on nodes we own, because it holds end-user data.
- **Shape:** one writer. The second seat follows the first from an export or a change stream, and a switch promotes it. Until a follower exists, the nightly encrypted export of the backups plan is the catch-up path, so up to a day of writes can be lost.

### 5. DNS

Everything hangs off it, including the switch for rows 2 and 3.

- **Port:** the zone is defined once in `infra` and rendered to each DNS host.
- **SaaS B candidates:** Squarespace's own DNS (already approved, comes with the name), or a free DNS host such as deSEC or Hurricane Electric (unverified).
- **Self-hosted:** an authoritative server such as Hickory DNS (Rust) on nodes we own with fixed addresses. Years away.
- **What has to be solved first:** records that Cloudflare proxies only work while Cloudflare answers for the zone. Running two DNS hosts at once means the second one answers with the other seats' addresses. Whether the free plan allows that setup is the first thing to check ([issue](issues/dns-second-seat-research.md)).

### 6. DNS name registration

A name is registered in one place, so there are no parallel seats, and running our own registrar would need ICANN accreditation. `jimhillr.com` and `eel.education` are at AWS (Route 53) and move to Porkbun ([infra decision 0001](../../infra/docs/decisions/0001-domain-registrar.md)), chosen because it accepts any nameservers: switching DNS hosts, or adding a second one (row 5), is then a nameserver change, never a transfer. What we do instead of seats: registrar lock and auto-renew on, a hardware key on the account, recovery codes stored (the account recovery runbook in the backups plan), and Cloudflare Registrar named as the transfer target. Cloudflare Registrar would lock DNS to Cloudflare, which is why it is the fallback.

### 7. Sign-in

- **Port:** OIDC. `auth_sdk` already verifies tokens; it changes to trust a list of issuers, one per seat that is on.
- **Our own user id.** Decision 0018 keys modes by Auth0's `sub`. For a second issuer to work, each product keeps its own user id with the issuers' `sub` values linked to it by verified email. That change is worth making before there are many users.
- **SaaS B:** Zitadel Cloud, off and holding no user data until a migration starts, with Logto Cloud as runner-up; the comparison, the migration plan and the export and fallout design are [auth_sdk decision 0004](../../auth_sdk/docs/decisions/0004-backup-sign-in-vendor.md) and the [Auth0 user export runbook](../../auth_sdk/docs/runbooks/auth0-user-export.md). Cloudflare Access sits in front of the management apps with the active seat as its login.
- **Self-hosted:** an OIDC server on nodes we own because it holds user accounts; Rauthy and Kanidm are candidates, the pick is backlogged ([issue](../../auth_sdk/issues/self-hosted-sign-in-selection.md)).
- Auth0 is defined in `infra`, so a second issuer is a second stack from the same definition of apps and roles.

### 8. Product analytics and session replay

Class C: if it is down we lose some history and no user notices. Blue Eel has none. SaaS B without a new vendor is Cloudflare Web Analytics plus our own telemetry Worker, with no replay. Self-hosting PostHog needs a machine far above our budget (roughly 4 cores and 16 GB), so the self-hosted seat stays `named`.

### 9. Logs, metrics and uptime probes

The watcher must not fail with what it watches (REL-203). Today the watchdog is a Worker watching Workers. The cheap second seat is a probe that runs from each forge's CI schedule every few minutes, which costs $0 on GitHub's public-repo minutes and is dispatched by the coordinator like any other schedule. Self-hosted: a small probe service such as Gatus, and later a log store such as OpenObserve (Rust), on FluxCloud at about $1 to $5 a month.

### 10. Paging

Three levels, set by each product beside its checks ([operate decision 0005](../../operate/docs/decisions/0005-three-alarm-levels.md)). Low pages need only the first seat. The first high page waits for a second seat and a watcher outside Cloudflare.

- **SaaS A:** Web Push. $0 now, at 5x and at 100x, with no account.
- **SaaS B:** PagerDuty Free (5 users, about 100 texts and calls a month, unverified on its own site). $0 now and at 5x; about $21 to $25 a person a month at 100x, once several people share the duty. Pushover ($4.99 once, needs a card) is the runner-up. A new vendor either way.
- **Self-hosted:** an ntfy server in a container on FluxCloud, about $1 a month when on.

### 11. Secret storage and secret management

Each forge already holds its own copy of each secret, minted by Infra Mint, so two seats are on. Secret management itself runs only on Cloudflare (row 3). A self-hosted secrets server is only ever for hardware we own.

### 12. OpenTofu state

State holds no secrets (IAC-002), which makes a second copy safe. GitLab offers an HTTP state backend for free (unverified), which could follow `tofu_state` after every apply. One writer at a time, under deploy's `infra` lease.

### 13. Backup storage

Backups are age-encrypted before upload, so any seat may hold them, including shared FluxCloud nodes. Writing each backup to every seat that is on is the whole design. Candidates: Backblaze B2 for SaaS B (10 GB free, unverified, a new vendor) and Garage (Rust, S3-compatible) on FluxCloud for self-hosted at about $1 to $2 a month for 40 GB.

### 14. AI coding agents

Almost all work here is done by Claude Code, on one account, and an account-level action on it would stop everything, as GitHub's did. The port is already mostly open: `AGENTS.md`, the Agent Skills format and `chores` are not tied to one agent. What is tied to Claude is the coordination: threads, scheduled tasks and the project memory. The forge plan already moves schedules into our own coordinator. A second agent would cost about $20 a month or more, which is over today's budget, so SaaS B stays `named` with the trigger "the Claude account is limited for more than a day". Self-hosted open-weight models need hardware far beyond the budget.

### 15. Housing data for homer

Homer may only use RapidAPI's free plan. Every alternative found costs money (tech radar, Hold). What we do instead: manual entry. The person types the house's facts and homer still scores them. No Zillow data is kept beyond test fixtures, as Zillow's terms and [homer decision 0001](../../homer/docs/decisions/0001-web-ui-data-source.md) require.

### 16. Payments

Not live. [Cost decision 0001](../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md) (proposed 2026-12-06) replaces GitHub Sponsors with our own sponsorship portal: Stripe first, Polar as the second SaaS seat, and BTCPay Server (non-custodial, Bitcoin and Lightning) as the self-hosted seat, since nobody can self-host a card network. pane turns seats on and off by PR to `sponsor/seats.toml`. HTTP 402 facilitators have their own seats (Coinbase CDP, Stripe machine payments, a self-hosted x402 facilitator kept off while it would need a hot wallet). Cost: $0 fixed now, at 5x and at 100x; fees only from money received; BTCPay about $5 to $10 a month on FluxCloud when on.

### 17. Rented compute for self-hosted seats

"Self-hosted" on FluxCloud is still rented from one company. It counts as the self-hosted seat because the software is ours to move: the same container runs on a plain VPS (the fallback in forge decision 0002) and on our own FluxNodes. The seat becomes fully ours in years 1 to 3 of that decision.

### 18. Just-in-time access to live systems

Every live system is reached only through just-in-time, zero trust access ([risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md)). The port is the identity token, so a seat is a verifier configuration in the `secrets_access` crate ([zero-trust plan](../../secrets/docs/plans/2026-12-zero-trust-dev-plane.md)), not a rewrite.

- **SaaS A:** Cloudflare Access on the Zero Trust Free plan, 50 users. $0 now, at 5x and at 100x while operators stay under 50 people (seats count people, not projects).
- **SaaS B:** Tailscale or Pomerium Zero, free personal tiers as last known (unverified). A new vendor either way: Jim's sign-off first.
- **Self-hosted:** Pomerium Core (open source) in a container on FluxCloud, about $1 to $2 a month when turned on. It guards secrets-holding services, so it can't share nodes with untrusted work (REL-110).

### 19. Authorization

Auth0 (row 7) says who someone is; this row says what they may do. [auth_sdk decision 0002](../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md) gives every app one pattern: the admin is a sealed grant in the repo, and the admin appoints the app's other levels, stored in the app's own D1 tenant. The engine is a library, not a service, so the self-hosted seat is the one that runs first, on whatever compute and data seats rows 3 and 4 give it.

- **SaaS A:** AuthZed Cloud, managed SpiceDB. Free under 1 million requests or 1 million relationships, then usage-based from about $2 an hour (unverified). Our schema and relationships load unchanged. $0 now and at 5x; at 100x $0 while under the free limits.
- **SaaS B:** Permit.io. Free to 1,000 monthly active users and 2,000 role assignments, then from about $150 a month (unverified). Needs a small adapter from our schema to its resource roles. $0 now and at 5x; likely paid at 100x.
- **Self-hosted:** our `auth_sdk_authz` in each Worker ($0), with SpiceDB in a container on FluxCloud (about $2 to $5 a month with its datastore) as the fallback when a schema needs arrows or caveats.
- **Triggers** to turn a hosted seat on are in auth_sdk decision 0001: schema features the subset lacks, more relationships than a Worker reads quickly, or a promoted product that wants a hosted service. Any of them is a new vendor and needs Jim's sign-off.

### 20. Live NFL scores for Bear Down

Chosen from a first-hand read of each vendor's own terms on 2026-12-12 (the survey is in Bear Down's [real-time plan](../../bear_down/docs/plans/2026-12-real-time.md#live-score-sources)). ESPN and NFL.com are not seats: their terms forbid automated collection and commercial use. One Durable Object polls the shown seat, so its cost doesn't grow with fans: $0 now, at 5x and at 100x on BALLDONTLIE's free plan, or $9.99 a month for its 60-a-minute plan if ever needed. TheSportsDB (Small Business, $20 a month) is the named second seat. The self-hosted seat is what the page always does without a live feed.

### 21. Browser check before a site pass

- **SaaS A:** Cloudflare Turnstile, on the account we already have. Free: 20 widgets, 10 hostnames each, unlimited checks; -e now and at 5x (one widget covers up to 10 product hosts), Enterprise is quoted at 100x ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md), Cost at scale).
- **SaaS B:** hCaptcha or Friendly Captcha on a free plan (unverified), behind the same `siteverify`-shaped check; neither is approved.
- **Self-hosted:** none can tell a browser from a script without a vendor; a product with sign-in mints the pass from its own `auth_sdk` token instead, and an anonymous page without a check shows no live data.

### 22. Sign-in email

- **SaaS A:** Cloudflare Email Service, on the account we already have, reached by Auth0 over SMTP on `smtp.mx.cloudflare.net:465` with an Email Sending token that Infra Mint writes straight into Auth0 ([runbook](../../standards/docs/runbooks/auth0-email-provider.md)). It needs Workers Paid: $5 a month with 3,000 emails included, then $0.35 per 1,000. That is $5 a month now and at 5x, and about $5 to $6 at 100x (about 2,500 learners and guardians, sparkhill decision 0006), held by the $10 budget in [cost/budgets/cloudflare.toml](../../cost/budgets/cloudflare.toml).
- **SaaS B:** Resend free, or any SMTP vendor Auth0 can reach; switching changes only the provider settings and the token in Infra Mint. Not approved.
- **Self-hosted:** a mail server on FluxCloud. Mail from a fresh IP lands in spam for weeks, so this seat stays named only.

### 23. Compute for Bear Down's odds

Odds are computed only when an input changes and kept in Bear Down's own D1 database, so the seats share one port and one key: whichever seat runs first writes the key, and the others find nothing new. The work is set by games, not fans: about 30 computations in a game-heavy month.

- **SaaS A:** a free GitHub Actions runner on this public repository, writing D1 with the deploy token. $0 now, at 5x and at 100x while the repository is public. Its clock is the weak spot: GitHub started 1 of 10 scheduled game-day runs on 2026-12-13, 8 hours late.
- **SaaS B:** a Cloudflare Container started by the live Worker's `Oddsmaker` Durable Object when a game goes final ([plan](../../bear_down/docs/plans/2026-12-odds-compute-on-final.md)). It holds no credential: it returns the rows and the Durable Object writes them through its D1 binding. It needs Workers Paid, already on for row 22, and uses about 56 of the 375 included vCPU-minutes and 10.5 of the 25 included GiB-hours a month: $0 more now, at 5x and at 100x. Jim approved Workers Paid for it on 2026-12-19, and chose it over a plain Worker.
- **Self-hosted:** the same `bear_down` binary on a FluxCloud runner, started by the same Durable Object over a tunnel. About $1 a month when on; named only.

### 26. Linux steps for scheduled jobs

Jobs that need an operating system (gitleaks over history, OpenTofu, later the PR checks and deploys) leave GitHub Actions before the repository goes private ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md)). The port is one image per step set, built from `operate/job_runner/container`, with no shell: whichever seat runs it gets the same step and the same log.

- **SaaS A:** GitHub Actions runners, where these jobs run today. $0 while the repository is public; on a private repository the 2,000 free minutes a month don't fit, which is why the jobs move.
- **SaaS B:** a Cloudflare Container started by the job runner Worker's `Runner` Durable Object, one at a time, destroyed after each step. It needs Workers Paid, already on for rows 22 and 23; the daily self-test uses about 4 of the 375 included vCPU-minutes a month. $0 more now and at 5x; about $5 to $10 a month at 100x (the plan's Cost at scale). Jim chose it on 2026-12-20.
- **Self-hosted:** the same image on a FluxCloud runner, reached over a tunnel. About $1 a month when on; named only.

## What turning seats on would cost

| | Now | 5x | 100x |
| --- | --- | --- | --- |
| Every SaaS B seat that uses a vendor we already have (rows 1, 2, 9, 11, 12) | $0 | $0 | $0, with GitLab CI minutes the limit to watch |
| SaaS B seats that need a new vendor (rows 3, 4, 5, 7, 13) on free plans | $0 if the free plans are as believed | $0 to $25 a month | Needs pricing for each; likely $100 a month or more |
| Every self-hosted seat that may run on FluxCloud today (rows 1, 2, 9, 13) | About $10 to $15 a month | About $30 to $60 a month | Our own nodes are cheaper than renting at this point (forge decision 0002's $100 a month trigger) |
| Self-hosted seats that need our own nodes (rows 3, 4, 5, 7, 11) | Not available | Not available | Hardware of $500 to $1,500 a node plus colocation |

All of these are off until Jim turns them on, and none is in the ledger until it is actually paid.
