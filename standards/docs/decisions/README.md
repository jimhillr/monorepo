# Decisions

Repo-wide decisions, one per file: the context, what was decided, and what
follows from it. Records are numbered and never rewritten. A later record can
supersede an earlier one.

**New decisions go in the project that owns them**, in its own
`docs/decisions/` folder, numbered within that project from `0001` and cited
with its name ("deploy 0001"). Don't add them to this table. This log takes a
new number only for a truly repo-wide standard
([plan](../plans/2026-11-docs-in-their-domains.md)). Every project with a
`docs/decisions/` folder has its own log there, for example
[bear_down](../../../bear_down/docs/decisions/README.md),
[deploy](../../../deploy/docs/decisions/) and
[forge](../../../forge/docs/decisions/).

Every new record has a `## Cost at scale` section: the decision's cost as
implemented across all current projects, and at 5x and 100x as many
(Jim, 2026-11-28; ["Cost at scale"](../cost.md#cost-at-scale-plans-and-decisions)).

Earlier repo-wide decisions about the move to mise are listed in
[../mise.md](../mise.md#decisions).

| # | Decision | Status |
| --- | --- | --- |
| [0001](0001-deploy-feedback-loop.md) | Preview builds, recorded smoke UAT and real-user review on free tiers | Accepted |
| [0002](0002-human-issues.md) | Manual tasks for a human live in HUMAN_ISSUES.md, with a weekly digest | Accepted (file layout superseded by 0006) |
| [0003](0003-eval-engine.md) | Evaluate product requirements at every stage (CI, CD, observability, chaos, judge, human) on free tiers | Accepted |
| [0004](0004-database-engine.md) | Files first, committed SQLite next, D1 when a hosted database is needed | Accepted |
| [0005](0005-browser-testing.md) | Keep Playwright, but run it on a browser we already have | Accepted |
| [0006](0006-one-file-per-issue.md) | One file per issue in `issues/` folders, with a generated list | Accepted |
| [0007](0007-infrastructure-as-code.md) | Infrastructure as code: Rust synthesizes Terraform JSON, OpenTofu applies it | Accepted (state location changed by 0009) |
| [0008](0008-codeql-rust-weekly.md) | Keep the custom CodeQL workflow and add a weekly Rust scan | Accepted |
| [0009](0009-opentofu-state-http-backend.md) | OpenTofu state in a Cloudflare Worker with D1 | Accepted |
| [0010](0010-credential-second-approval.md) | A second approval for credential changes: a GitHub environment only Jim can approve | Accepted |
| [0011](0011-mint-secrets-by-workflow.md) | Mint infra secrets with a workflow, outside OpenTofu | Accepted |
| [0012](0012-revenue-and-http-402.md) | Revenue: a public financial ledger and GitHub Sponsors first, HTTP 402 (x402) staged | Accepted |
| [0013](0013-credit-window-scheduler.md) | Start work by the Claude usage window, checked every hour | Superseded by genai decision 0001 |
| [0014](0014-faster-pr-approvals.md) | Faster PR approvals: an Approve page in pane, one approval per stack, a `jimhillr-reviewer` account for low-impact PRs and post-merge acknowledgement | Accepted |
| [0015](0015-code-quality-process.md) | A standing code quality process: one standard, a ratchet, triage into issues | Accepted |
| [0016](0016-holding-and-handling-money.md) | Holding and handling money: a separate free account, accounting books in the repo, a merchant of record for card sales | Accepted |
| [0017](0017-user-docs.md) | Every project has a user guide, checked by the audit with a shrinking baseline | Accepted |
| [0018](0018-feature-flags.md) | Feature flags: our own flags Worker on D1, with a management app per project (pane for platform work) where app managers set modes per user without git | Accepted |
| [0019](0019-review-roles.md) | Review roles: who may approve what, as a matrix of domains (cost, threat, requirements, credentials...) and project planes (tiers in its original text), in one file | Accepted |
| [0020](0020-user-feedback-and-support.md) | User feedback, support and in-app user guides as platform libraries: each product its own endpoint, data and inbox | Accepted |
| [0021](0021-tenant-scoped-product-data.md) | Product runtime data in one shared D1 database, in tenant-scoped tables with per-tenant budgets and a one-command move out | Accepted |
| [0022](0022-project-metadata-and-product-docs.md) | Project metadata in one file per project, and a mission, vision and roadmaps in every product | Accepted |
| 0024 | Internal sign-in: moved before merging to pane as its [decision 0001](../../../pane/docs/decisions/0001-internal-sign-in.md) | Moved |
| [0025](0025-review-deck-demo-videos.md) | Narrated, captioned demo videos in the review decks, recorded from a script with Playwright, Kokoro and ffmpeg | Proposed |
| [0026](0026-project-isolation.md) | Every project is independent; anything live it shares has a migration guide in the project, checked per project | Accepted |
| [0027](0027-one-jimhillr-account.md) | One jimhillr account: every product signs in to one shared Auth0 user pool, branded jimhillr | Accepted |
| [0028](0028-web-checks.md) | Check SEO, agent readiness and web performance with Lighthouse CI on the runner's Chrome, a Rust site check and real-user Core Web Vitals | Proposed |
| [0029](0029-product-promotion-path.md) | Every project starts on a jimhillr.com subdomain; a product earns its own domain through promotion gates in every domain of concern and a review deck Jim approves | Accepted |
| [0039](0039-sdlc-phases.md) | One set of SDLC phases for every project, recorded in its own `project.toml` and entered through phase gates; replaces decision 0029's stages | Proposed |
| [0040](0040-ci-speed-and-full-suite.md) | CI under 10 minutes and never over 30, unit tests never trimmed, the full suite on every landing on main and before every deploy | Proposed |
| [0041](0041-fuzz-testing.md) | Fuzz parsers and evaluators weekly with cargo-fuzz, and turn every finding into a named unit test | Accepted |
| [0042](0042-power-of-ten.md) | Adopt the Power of 10 rules as P10 rules mapped to Rust, enforced through clippy configuration and review, with exceptions recorded in the code | Accepted |
| [0043](0043-project-subdomains.md) | Any deployed app may have a `<project>.jimhillr.com` host, added by PR as a `Host` in infra's zones.rs and never by hand | Accepted |
| [0044](0044-one-app-per-product.md) | One app per product: every role's pages inside it, gated by the Worker's authorization; the management app folds in | Accepted |
| [0045](0045-deterministic-project-reviews.md) | Project reviews: a deterministic weekly facts report, and an AI check only on request | Proposed |
| [0046](0046-y2038-time-safety.md) | Keep every time in 64 bits, tested past 2038, with one date library (TIME rules) | Accepted |
| [0048](0048-every-name-can-change.md) | Every name can change: fixed-name resources are named by a random ID with a record of what they are for, and a project renames in one PR | Proposed |
| [0047](0047-cloudflare-r2-artifacts.md) | Use Cloudflare R2 for build artifacts, prebuilt tools, and game downloads within a 5 GB / 5-bucket budget | Accepted |
| [0049](0049-formal-verification-with-kani.md) | Prove risk-critical code with Kani, starting at 5% of its functions per crate, on PRs and weekly | Accepted |
| [0051](0051-no-automatic-sign-in-redirect.md) | Never redirect to sign-in on its own; every app has a landing page with a Sign in button | Accepted |
| [0052](0052-search-presence-and-reputation.md) | Watch search presence and site reputation with Search Console, Bing Webmaster Tools and a daily job | Proposed |
| [0053](0053-e2e-ui-testing.md) | Keep Playwright for what needs a browser, test the rest in Rust; one browser matrix and shared config; rustwright on Hold | Proposed |
| [0054](0054-one-file-per-requirement.md) | One file per requirement, `<project>/docs/requirements/<ID>.md`, moved by a checked split | Proposed |
| [0055](0055-each-product-stands-on-its-own.md) | Each product stands on its own: its own name on sign-in, privacy, feedback, sponsorship, mail and admin, from shared libraries; pane shows only counts | Proposed |
| [0056](0056-account-ids-not-emails.md) | Databases refer to people by account ID; an email lives only on an open request or invitation, and is erased when it closes (PID rules) | Proposed |
| [0057](0057-everyone-on-the-newest-agreement.md) | Everyone is on the newest agreement: products keep the version each person agreed to and ask again when it changes | Proposed |
| [0031](0031-jimhillr-com.md) | Every web app lands on a jimhillr.com subdomain, with DNS on a free Cloudflare zone | Accepted |
| 0023 | Observability: moved before merging to the operate domain as its [decision 0002](../../../operate/docs/decisions/0002-observability.md) | Moved |
| 0032 | Performance testing: moved before merging to the performance domain as its [decision 0002](../../../performance/docs/decisions/0002-performance-testing.md) | Moved |
| 0030 | Backups and disaster recovery: moved before merging to the reliability domain as its [decision 0003](../../../reliability/docs/decisions/0003-backups-and-disaster-recovery.md) | Moved |
