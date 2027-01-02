# Glossary

Words that mean something specific in this repo. Agents read this before
writing plans, decisions, PR descriptions, issues or user-facing text, and
use each term only in the sense given here.

Each entry has the same three lines:

- **Means:** what the word means here.
- **Not:** what it is easy to confuse it with, or the word to use instead.
- **Source:** where the rule comes from.

Add a term when Jim gives a word a specific meaning, or when two docs use a
word in different senses. Keep entries short and link the source; the
source holds the full rule. Terms are in alphabetical order.

## Agent actor

- **Means:** a standing agent role with one lens (a product, a domain,
  the planes, a kind or a kind of visitor), listed in `standards/actors.toml`, that keeps
  auditing the projects in its scope and files what would improve them.
  Each run is a fresh thread; its reports are its memory.
- **Not:** a standing thread or session, a reviewer role
  (`<domain>-reviewer` approves changes; an actor only files issues), or
  a machine identity such as `jimhillr-agt`.
- **Source:** Jim, 2026-11-29; [actors.md](actors.md),
  [decision 0036](decisions/0036-audits-for-spare-credits.md).

## Alarm level

- **Means:** how much a failing check matters. **High** pages Jim at any
  hour, **low** pages him Monday to Friday 9:00 to 17:00, and a **warning**
  is only a light on pane. The product that owns the check sets its level.
- **Not:** an incident's severity (SEV1 to SEV3), though each severity maps
  to a level, nor the priority of an issue file.
- **Source:** Jim, 2026-12-24;
  [operate decision 0005](../../operate/docs/decisions/0005-three-alarm-levels.md).
## App

- **Means:** a UI: something a person opens and uses, such as the Blue Eel
  web app in `sparkhill/blue_eel` or a project's management app. One project
  can hold several apps.
- **Not:** a running service (see **Service**), and not a project or a
  product. It is also a kind in `docs/project.toml` (Jim, 2026-11-28:
  "Yes, app is a kind"). A product usually has at least one app.
- **Source:** Jim, 2026-11-28 ("let's use app to mean a UI, a service to
  mean a running service").

## App manager

- **Means:** a non-engineer, signed in with Auth0, who chooses which
  features an app has turned on for its users, in that project's
  management app.
- **Not:** a developer (Jim and the agents, who add features in code), and not
  anyone with infrastructure or dashboard rights.
- **Source:** [decision 0018](decisions/0018-feature-flags.md).

## athenaeum

- **Means:** the project that stores reference material (docs, blog posts,
  patterns, third-party content with its owner credited) so agents and
  people understand our coding stance.
- **Not:** the rules themselves (those are in `standards/docs/`), and never
  content that ships in a product.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Third-party content in
  athenaeum"), [athenaeum/CONTRIBUTING.md](../../athenaeum/CONTRIBUTING.md).

## Attention tags

- **Means:** the closed set of tags at the top of every PR description
  (`## Attention`), one each for requirements, cost, risk and docs,
  written by `chores badges`. Red (`must-requirement-changed`) and
  `cost-changed` send the PR to human review.
- **Not:** GitHub or GitLab labels (`needs-human`, `cost`, `human-review`),
  which are set by workflows, and not free-form tags: an unknown tag fails
  PR-001.
- **Source:** [pull-requests.md](pull-requests.md) ("Pull request
  descriptions"). They were named `threat-risk-*` until
  2026-12-12; the checks still accept those names (see **Threat**).

## Audit

- **Means:** a deep, read-only review from the catalog in
  [audits.md](audits.md), run by an agent actor, that leaves issue files and a report in the
  audit inbox, landed by one harvest MR a day. It uses credits the forge
  write budgets leave idle.
- **Not:** `mise run //:audit`, the standards check every commit runs;
  nor a code review or deep project review, which keep their own skills
  and MRs.
- **Source:** Jim, 2026-11-29;
  [decision 0036](decisions/0036-audits-for-spare-credits.md).

## Build, deploy, operate

- **Means:** the three stages a change goes through, each its own domain:
  **build** (from a branch to a merge: CI, merge checks and the merge
  gate, on the forge), **deploy** (from the merge until the change is live
  and verified) and **operate** (everything after that: logs, monitoring,
  alerts, paging and incidents).
- **Not:** the `build` and `deploy` tasks that `mise run` runs in a
  project, which are steps inside these domains.
- **Source:** Jim, 2026-11-28 ("so we have build, deploy, operate").

## `chores`

- **Means:** the Rust admin CLI of deterministic commands for routine agent
  work (pick the next issue, write a PR body, write an issue file), so
  tokens go only to novel work.
- **Not:** a place for one-off scripts or new `.sh` files; routine work you
  notice gets a new `chores` command.
- **Source:** [chores/README.md](../../chores/README.md),
  [baked skills plan](../../chores/docs/plans/2026-11-baked-skills.md).

## Credit window

- **Means:** a Claude usage window: the five-hour window or the seven-day
  window. The hourly "Weekly credit pacer" starts threads so the
  seven-day window is used up in about 6 days; the five-hour window is
  only a hard stop.
- **Not:** a budget in money; the money budget for Claude Code is $25 a
  month. The overage pause always wins over the credit window.
- **Source:** [genai decision 0001](../../genai/docs/decisions/0001-weekly-credit-pacing.md),
  which replaced [decision 0013](decisions/0013-credit-window-scheduler.md)'s five-hour rule.

## Credential level

- **Means:** how much a token can do: **read** (plans, status, reports),
  **write** (everyday applies, scoped so it can't change credentials) and
  **credential** (can create or change credentials, held only in the
  `infra-credentials` environment and applied after Jim's second
  approval). Minting the credentials themselves sits above these, with its
  own `minting-reviewer`.
- **Not:** a "tier". Older text said tier (renamed 2026-12-23 in decision
  0010, the secrets plan and the deploy credential-level issue); read it
  as credential level. A project's layer of the stack is its **plane**.
- **Source:** [decision 0010](decisions/0010-credential-second-approval.md),
  [decision 0011](decisions/0011-mint-secrets-by-workflow.md).

## Decision (record)

- **Means:** a numbered Markdown file in a `decisions/` folder that records
  a choice, its options with cost, and who decided. Repo-wide ones live in
  `standards/docs/decisions/`; a project's live in `<project>/docs/decisions/`
  and are numbered on their own.
- **Not:** a plan (how we'll do it, in `plans/`), and never a Claude
  artifact or chat message.
- **Source:** [decisions/README.md](decisions/README.md),
  [AGENTS.md](../../AGENTS.md) ("Plans, decisions and retros live in the
  repo").

## Deploy (domain)

- **Means:** the dev-plane domain that owns everything from a merge until
  the change is **live and verified**: building, promoting, releasing,
  smoke checks and automatic rollback of what landed on `main`.
- **Not:** the operate domain, which owns everything after that: logs,
  monitoring and paging (Jim, 2026-11-28: "Deploy ends at live and
  verified"). Also not `mise run deploy` (the per-project task CI runs) or
  a product's "deploy project" (its Pages project or Worker).
- **Source:** [deploy decision 0001](../../deploy/docs/decisions/0001-deploy-domain.md).

## Deploy, deliver, distribute

- **Means:** the three steps of CD, each of which can stop without the
  others. **Deploy** puts a version of a target in production (`p1` or
  `p2`) where it takes no customer traffic and can be checked; a change
  that puts data integrity, privacy or security at hazard is rehearsed
  in staging (`s1`) on generated data first.
  **Deliver** shifts customer traffic onto it (a `switch`, a `canary` or
  a `hold`). **Distribute** decides which people see new behavior in
  code that is already delivered, by moving a flag through its stages
  (`off`, `people`, `cohort`, `percent`, `everyone`).
- **Not:** one step called "deploy" or "release". Deliver splits
  requests and never picks people; picking people is distribute. A
  feature is released when its flag reaches `everyone`.
- **Source:** Jim, 2026-12-24;
  [deploy decision 0004](../../deploy/docs/decisions/0004-deploy-deliver-distribute.md).

## Docs-only

- **Means:** the attention tag for a PR in which every changed file is
  docs, plans included. The `docs-reviewer` (Jim for now) reviews it.
- **Not:** a way to hide other tags: a docs-only PR still shows any red or
  orange tag.
- **Source:** [pull-requests.md](pull-requests.md),
  [decision 0019](decisions/0019-review-roles.md).

## Domain

- **Means:** an area of responsibility: risk, cost, deploy, secrets,
  forge, requirements, docs and so on. A domain has its owners, its
  rules and (where it reviews changes) a `<domain>-reviewer` role, and its
  docs live in its own folder. Review domains (decision 0019) and the
  "domains of concern" a product passes a promotion gate in are this same
  sense.
- **List:** every domain, its owner and whether pane shows a scorecard
  for it are in [jimhillr/docs/concepts.md](../../jimhillr/docs/concepts.md),
  generated from the `Domain` enum (jimhillr decision 0001).
- **Not:** a DNS name. Always write **DNS domain** (or hostname) for
  something like `jimhillr.com`, as in "a promoted product gets its own
  DNS domain". Not a plane or a kind either: the deploy domain is a
  dev-plane service.
- **Source:** Jim, 2026-11-28 (decision card: "Keep domain"),
  [decision 0019](decisions/0019-review-roles.md),
  [product-lifecycle.md](product-lifecycle.md).

## Door

- **Means:** an actor allowed past the deny-by-default rulesets on GitHub
  main, listed in `DOORS` in `infra/src/guard.rs`. Today the only door is
  the `jimhillr-gate` App. Opening a door is Jim's decision.
- **Not:** any bypass someone adds by hand in GitHub's settings; the next
  infra apply takes that off.
- **Source:** Jim, 2026-12-09 ("only open up doors with our controlled
  one"), [infra decision 0002](../../infra/docs/decisions/0002-deny-by-default-main.md).

## Downsides

- **Means:** the section in plans and decisions for what could go wrong
  with a choice (`## Downsides`).
- **Not:** `## Risks`. See **Risk**.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Risk means risk to end
  users").

## Edge flag

- **Means:** a switch on a live site, `off`, `preview` or `on`, that a
  Worker in front of the site reads at request time to show or remove a
  part of a page. `preview` shows it only to people signed in through
  Cloudflare Access (Jim). Developers use it to ship a feature dark and
  release it with no git.
- **Not:** a [feature](#feature) an app manager sets per user (decision
  0018's flags Worker), and not a build-time switch.
- **Source:** Jim, 2026-12-12 (chose edge flags for the sponsor buttons),
  [decision 0018 amendment](decisions/0018-feature-flags.md#amendment-edge-flags-for-unreleased-features-on-our-sites-jim-2026-12-12).

## Evals, requirements and verdicts

- **Means:** a project's requirements live in `docs/requirements/`, one file
  each (`docs/requirements.md` until the project is split); its
  evals (`evals.toml`) check them, and each requirement gets a verdict:
  `met`, `degraded`, `not met` or `unknown`. **Degraded** means it isn't
  failing in production, but its evidence is weak: an eval errors, is
  flaky, fails in `ci` or has gone stale. Anything not green becomes a
  `FIX` or `TODO` issue file. Evals are continuous, never a one-off
  project.
- **Not:** unit tests (`mise run test`). `degraded` replaces `at-risk`
  (Jim, 2026-11-28), which code still prints until it is renamed; never
  write "at risk" for a verdict.
- **Source:** [evals.md](evals.md),
  [issue](../../risk/issues/risk-term-code-names.md).

## Event hub

- **Means:** the dev-plane service in `operate` that keeps an ordered log
  of what our services say happened and sends each event to every
  subscription that asked for its type.
- **Not:** the job engine, which runs work on a schedule; a forge's
  webhooks; or product analytics.
- **Source:** Jim, 2026-12-23, [operate decision 0004](../../operate/docs/decisions/0004-event-hub.md).

## Failure domain

- **Means:** a set of things that go down together: one machine, one data
  center, one region, one account, one vendor, or us (our own change
  reaching everything).
- **Not:** a domain in the glossary's sense (an area of responsibility),
  and not a DNS domain.
- **Source:** [reliability/docs/uptime.md](../../reliability/docs/uptime.md)
  (REL-204).

## Feature

- **Means:** something an app can do that an app manager can turn on or
  off (or set to one of a fixed set of choices) for one user or for
  everyone. This is the word app managers, users and docs about them use.
- **Not:** "mode" (retired) or "feature flag". A flag is the technical
  detail of how a feature is switched (the `flags` crate and the
  `jimhillr-flags` Worker); say "flag" only in engineering text about that
  mechanism.
- **Source:** Jim, 2026-11-28 ("an app manager cares about what features
  are enabled. the flag is a technical detail on how that happens. So use
  features"), [decision 0018](decisions/0018-feature-flags.md) (still says
  mode).

## Financial ledger

- **Means:** the repo's public double-entry record of actual money
  movements (spend and revenue only), every cent attributed to one project.
  What Jim pays is owed back to him.
- **Not:** "the books" (don't call it that), and never budgets, estimates or
  assumed costs, which go in `docs/cost.toml`.
- **Source:** [money.md](money.md), [cost.md](cost.md) ("Accounting
  rules"), [decision 0016](decisions/0016-holding-and-handling-money.md).

## Fixed name

- **Means:** a name the vendor won't let us change in place once the
  thing exists, such as a D1 database, an R2 bucket or a Pages project.
  A fixed-name resource is named by a **resource ID**.
- **Not:** any name we choose; a binding, secret or repository name can
  be changed and is not a fixed name.
- **Source:** Jim, 2026-12-19,
  [name-mutability.md](name-mutability.md) (NAM-201).

## Focus (project)

- **Means:** a project Jim gave a usage target in
  `genai/priorities.toml`. `chores next-task` works focus projects first,
  highest target first.
- **Not:** "priority" on an issue (`priority: priority`), which orders
  work inside a project.
- **Source:** [genai decision 0002](../../genai/docs/decisions/0002-work-prioritization.md),
  [priorities.md](../../genai/docs/priorities.md).

## Forge

- **Means:** provider-agnostic source control:
  the dev-plane project that owns how our code is hosted, reviewed, merged,
  mirrored and backed up on any git host (GitLab, GitHub, self-hosted
  Forgejo).
- **Not:** a synonym for GitHub or any one host. Write processes so they
  work on every forge.
- **Source:** [forge/README.md](../../forge/README.md),
  [forge decision 0001](../../forge/docs/decisions/0001-provider-agnostic-processes.md).

## Free tiers

- **Means:** every service runs on its free plan, except Claude Code ($25 a
  month). When a limit is near, stop rather than pay.
- **Not:** a starting point to upgrade from; only Jim sets or raises a
  budget.
- **Source:** [free-tiers.md](free-tiers.md).

## Full suite

- **Means:** every test of every project: unit, integration, end-to-end
  (Playwright) and ci-stage evals, what Nightly CI runs. It runs on every
  landing on main and nightly, and passes before any deploy.
- **Not:** the tests of the projects a PR affects (what pull request CI
  runs), and not the `cd` evals that check a live deploy afterwards.
- **Source:** Jim, 2026-12-08 ("We basically just want the full suite to
  always run before a deploy"); [ci.md](ci.md),
  [decision 0040](decisions/0040-ci-speed-and-full-suite.md).

## Gate

- **Means:** any check that blocks progress until it passes: a merge
  gate, a phase gate (PH-1xx to PH-4xx, met before a project enters a
  phase), a promotion gate (one per domain of concern before a product gets
  its own DNS domain), the human review check (`chores gate`, PR-004), a plan
  guard. Name the gate you mean ("the promotion gates", "the human review
  gate").
- **Not:** one specific system. The merge gate service is called by its
  name, `jimhillr/gate`: the dev-plane Worker that takes webhooks from every
  forge, posts one commit status, enforces the write budgets and merges an
  approved, green change. Don't write "the gate" alone for it.
- **Source:** Jim, 2026-11-28 (decision card: "Gate = any blocking
  check"), [forge decision 0001](../../forge/docs/decisions/0001-provider-agnostic-processes.md),
  [product-lifecycle.md](product-lifecycle.md),
  [pull-requests.md](pull-requests.md).

## GenAI (domain)

- **Means:** the dev-plane domain that owns multi-vendor AI coding agent
  orchestration, thread count and concurrency rules, usage ceilings,
  vendor adapters (Claude, Gemini/Antigravity and future vendors) and
  agent skills.
- **Not:** one agent vendor (Claude or Gemini alone), a product-plane
  feature, or the merge gate's forge write budgets (which `forge` owns,
  though `genai` obeys them).
- **Source:** Jim, 2026-12-02; [genai/AGENTS.md](../../genai/AGENTS.md),
  [genai/docs/orchestration.md](../../genai/docs/orchestration.md).

## Graceful degradation

- **Means:** an app slowing its optional parts, then rate-limiting, as
  its capacity level on the [runway bar](#runway-bar) falls (not its
  money level), so it never meets a free
  limit or budget cap first, while its essentials (sign-in, data
  deletion and export, privacy, safety, the money page, saving your own
  work) never stop. The same for everyone: never keyed on sponsorship or
  IP address.
- **Not:** blocking people who don't pay, or an outage.
- **Source:** Jim, 2026-12-13,
  [design_system 0004](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md),
  rules in [degradation.md](../../design_system/docs/degradation.md).

## Human review

- **Means:** a PR with a red attention tag or a cost change waits, labelled
  `human-review`, until a human collaborator approves its head commit; that
  approval merges it.
- **Not:** `jimhillr-reviewer`, agent accounts (`-agt`) or bots, which never
  count, and not a CI check (it posts no status).
- **Source:** [AGENTS.md](../../AGENTS.md) ("Human review for red flags and
  cost"), [pull-requests.md](pull-requests.md).

## Human task

- **Means:** work only a person can do (accounts, dashboards, secrets,
  billing, sign-offs), one file each in an `issues/human/` folder, with
  `## Requirement`, `## Why it can't be automated` and a linked runbook.
- **Not:** a request left only in a chat thread, or an ordinary issue file.
  Agents don't work human tasks.
- **Source:** [AGENTS.md](../../AGENTS.md),
  [issue-management.md](issue-management.md) ("Human issues").

## IAM (domain)

- **Means:** identity and access management: the dev-plane domain that
  owns what every token and account may do on the systems we run
  (scopes, roles, permission groups, Access policies, App permissions,
  grants), the approval gate in pane for every change to them, and their
  regular reviews.
- **Not:** the secrets domain, which owns the values; or a product's own
  user roles, which the product owns. Not a vendor IAM service such as a
  cloud provider's.
- **Source:** Jim, 2026-12-12; [iam/AGENTS.md](../../iam/AGENTS.md),
  [iam decision 0001](../../iam/docs/decisions/0001-iam-domain.md).

## Incident

- **Means:** any unplanned event that stops or degrades something jimhillr
  runs or depends on, for end users or for us: a product outage, an
  exposure of end users' data, or a platform we build with failing (a
  forge account suspended, CI minutes gone, deploys stopped). Each one has
  a severity (SEV1 to SEV3), one commander, a record file in
  `operate/docs/incidents/`, a postmortem and follow-up issue files.
- **Not:** an alert (one failing check, which may open an incident), or
  the page that tells Jim about it (see **Alarm level**).
- **Source:** Jim, 2026-11-29 ("Today was technically our first incident.
  Github was suspended"); operate decision 0001.

## Infra Mint

- **Means:** the workflow that makes every infra secret except the
  bootstrap credentials and pipes each value straight into a secret store,
  so no one sees it.
- **Not:** OpenTofu, which never generates or copies a secret.
- **Source:** [decision 0011](decisions/0011-mint-secrets-by-workflow.md).

## Issue file

- **Means:** one Markdown file per piece of work in an `issues/` folder,
  `kind: todo` or `kind: fix`. Add a file to open it, delete it to close it.
- **Not:** a GitHub or GitLab issue, or an `ISSUES.md` file (retired).
- **Source:** [issue-management.md](issue-management.md),
  [decision 0006](decisions/0006-one-file-per-issue.md).

## `jimhillr`

- **Means:** the name for our own identifiers: headers, user agents,
  resource names, crates and folders (`x-jimhillr-synthetic`,
  `jimhillr-<project>` Pages projects). Also the repo-tooling project.
  Resource IDs shorten it to `jhr` ([name-mutability.md](name-mutability.md)
  NAM-208; Jim, 2026-12-19).
- **Not:** `monorepo`, which is never used in implementations. Prose may
  still call the repository a monorepo.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Name things jimhillr"),
  [naming.md](naming.md).

## Job engine

- **Means:** the dev-plane service in `operate` that runs deterministic
  scheduled jobs (checks, syncs, reports, rebuilds), each defined as a
  file in the repo and leaving a record of every run.
- **Not:** an agent scheduled task, or a forge's scheduled pipeline or
  workflow; neither may run deterministic scheduled work.
- **Source:** Jim, 2026-12-14, [operate decision 0003](../../operate/docs/decisions/0003-job-engine.md).

## Just-in-time access

- **Means:** access to a live system granted for one task, to one
  identity, for a short time, that expires on its own: a credential
  minted per job, or a session with an approval that expires. Reached
  through zero trust: every request proves who makes it with a signed,
  short-lived identity, whatever network it comes from.
- **Not:** standing access (a long-lived token, a dashboard login that
  never expires), or a trusted network or shared password.
- **Source:** Jim, 2026-12-07 ("any live system requires just in time
  access via zero trust"), rule 7 in [security.md](security.md#rules),
  [risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md).

## Kind

- **Means:** what a project (or a part of one) is, separate from its plane:
  **app** (a UI a person opens, such as a web or mobile app),
  **service** (something running: a Worker API, a scheduled job),
  **library** (code others import) or **tooling** (run by hand or by CI,
  such as `chores`). Set as `kind` in `docs/project.toml`.
- **Not:** "tool" (Jim: "change tool to tooling"), and not the plane.
  `auth_sdk` is a shared-plane library; `chores` is dev-plane tooling;
  the cookbook web UI is a product-plane app.
- **Source:** [planes.md](planes.md).

## Language tag

- **Means:** the BCP 47 tag that names a language, with a region where it
  matters: `en-US`, `en-GB`, `es-MX`, `pl`. We name languages this way in
  docs, code, config and file paths (`locales/en-US/`).
- **Not:** a phrase such as "American English" or "US Spanish". A language
  picker people see still shows each language by its own name
  ("Español").
- **Source:** Jim, 2026-12-08 ("For any internationalization we should try
  to use the standard language abbreviations");
  [spelling.md](spelling.md).

## Lifecycle (resource)

- **Means:** the environment a resource serves, as a code: `p`
  production, `s` staging, `d` dev or `l` local, plus a rank where lower
  is more critical (`p1` primary production, `p2` a canary or A/B arm).
  It is part of a **resource ID**.
- **Not:** an SDLC **phase** (`building`, `live` and so on), which belongs
  to a project, not a resource.
- **Source:** Jim, 2026-12-19,
  [name-mutability.md](name-mutability.md#lifecycles) (NAM-209 to
  NAM-212).

## Live system

- **Means:** anything deployed or hosted that serves people or runs our
  work: Workers, Pages projects and their data, DNS and registrar
  settings, the Auth0 tenant, vendor account settings and secrets, each
  forge's settings and each forge's `main`. Agents change one only
  through IaC: a change landed by the gate and applied by automation
  from `main` (`infra`, Push Main CI/CD). Secrets and credentials are
  outside that rule: they are minted instead (rule 9).
- **Not:** the repo's other branches, pull requests and issue files,
  which are how a change is proposed. Not a local `wrangler dev` either.
- **Source:** Jim, 2026-12-07 ("No agent can ever write to a live system
  without using IaC"), rule 8 in [security.md](security.md#rules),
  [risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md).

## Management app

- **Means:** each project's own web app where its app managers turn
  features on and off and see the change history. Pane is the management app for the
  dev plane.
- **Not:** "console" (never use that word), and not one shared app for
  every product.
- **Source:** [decision 0018](decisions/0018-feature-flags.md).

## `needs-human`

- **Means:** the label for a PR that needs a person: Jim's sign-off, a
  manual step or an unsafe change, including a new vendor or a raised
  budget.
- **Not:** `human-review` (a red tag or cost change waiting for a human's
  approval), and not the old `needs-jim`.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Labels").

## Operate (domain)

- **Means:** the domain that owns a change once deploy has it live and
  verified: logs, monitoring, alerts, paging and incidents. It was called
  observability.
- **Not:** "observability" (renamed; Jim, 2026-11-28: "Maybe we change
  observability to operate instead"), deploy's smoke checks and rollbacks,
  or the evals that check requirements. Its reviewer role is
  `operate-reviewer` (was `observability-reviewer`).
- **Source:** Jim, 2026-11-28; the watchdog Worker and paging choice are
  in [operate decision 0002](../../operate/docs/decisions/0002-observability.md).

## Pane

- **Means:** the project that gives Jim one place to review the repo's
  work, acknowledge merged PRs, see human issues, cost and revenue. It is
  also the dev plane's management app.
- **Not:** a product.
- **Source:** [pane/README.md](../../pane/README.md).

## Performance (domain)

- **Means:** the dev-plane domain that owns how fast every service and
  site is: Worker CPU, startup, bundle size, latency, cold starts, storage
  queries and page speed (WEB-3xx), their budgets (evals in each
  project's `evals.toml`), how each is tested and measured, and
  regressions. Production is never load tested. Its
  reviewer role is `performance-reviewer` (Jim).
- **Not:** per-day or per-month quotas such as requests a day (the cost
  domain), or paging when a service is down (operate).
- **Source:** Jim, 2026-11-29 ("Do we have a performance domain?", then
  "Yes"), [performance decision 0001](../../performance/docs/decisions/0001-performance-domain.md).
  Jim's earlier question, 2026-11-28: "How are we handling performance
  testing?" ([decision 0002](../../performance/docs/decisions/0002-performance-testing.md)).

## Persona

- **Means:** a named kind of user an app declares in code (new fan,
  guardian, learner, expert, sponsor): the flag choices, the level to
  view as and the sample data that make the app look as it does for
  them. An admin or tester turns one on for their own account to see the
  app as that person would, and the tests run the app as each one.
- **Not:** signing in as another real person, and never a way to gain
  a right: a persona only narrows, and works on sample data for roles
  you don't hold.
- **Source:** Jim, 2026-12-14 ("turn on a persona for my account such
  that I don't need a slew of accounts"),
  [auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md).

## Phase

- **Means:** a project's SDLC phase, recorded as `phase` in its own
  `docs/project.toml`: `planned`, `building`, `preview`, `live`,
  `promoted`, `on-hold` (not worked on and not supported, but not
  retired) or `retired`. A project enters a phase only through that
  phase's gates (PH-1xx to PH-4xx; the promotion gates G1 to G14 for
  `promoted`). `incubating` means any phase before `promoted`: served on
  `<name>.jimhillr.com`. The public site's badges (Live, Preview,
  Building, Planned, Paused) are derived from it.
- **Not:** a `status` in `genai/priorities.toml` (how agents spend
  credits), or a phase of a plan ("phase 1" of a rollout). Agents never approve a
  move into `preview`, `live`, `promoted`, `on-hold` or `retired`, or buy a DNS
  domain.
- **Source:** Jim, 2026-12-08 ("formalize our SDLC phases, gates to
  change phase, and how things get promoted out of jimhillr into their
  own domain"); "We need an on-hold or no longer under support phase"; [product-lifecycle.md](product-lifecycle.md),
  [decision 0039](decisions/0039-sdlc-phases.md),
  [decision 0029](decisions/0029-product-promotion-path.md).

## Plane

- **Means:** who a project serves and who depends on it. Every project is in
  exactly one plane, set as `plane` in `docs/project.toml`:
  **dev plane** (how we build, check, deploy and guard software: forge,
  gate, deploy, pane, `chores`, standards; strict review), **shared plane**
  (what many products reuse: libraries first, and a service only for a good
  engineering reason) or **product plane** (each product, run as its own
  company). Dev-plane services are never called by shared-plane or
  product-plane services.
- **Not:** "tier" (retired for this meaning), "platform" (retired), the
  kind (app, service, library, tooling), stages, review domains or credential
  levels. Old names: `software-development-platform` = dev plane,
  `technical-platform` = shared plane, `product` = product plane.
- **Source:** Jim, 2026-11-28, [planes.md](planes.md),
  [decision 0019](decisions/0019-review-roles.md) (its original text says
  tier; see its 2026-12-23 note).

## Platform

- **Means:** a retired word. Name the plane instead: **dev plane** (was
  `software-development-platform`) or **shared plane** (was
  `technical-platform`).
- **Not:** a generic word for either plane or both. Don't write "platform
  work", "the platform" or "platform services". Text that covers both names
  both.
- **Source:** Jim, 2026-11-28 ("We are either working on software-dev-platform
  or technical-platform. There should be no generic reference to either or
  both."), then the plane names; see **Plane**.

## PR (pull request)

- **Means:** the generic word in our docs for a proposed change on any
  forge, including GitLab merge requests and Forgejo pull requests.
- **Not:** GitHub-only. Say **MR** only in steps that are specific to
  GitLab (its API, UI or settings); don't invent a forge-neutral word.
- **Source:** Jim, 2026-11-28 (decision card: "PR, MR only in GitLab
  steps").

## Project

- **Means:** a top-level folder of the repo with its own `docs/` (and
  usually its own `mise.toml`). Every project is in exactly one plane and
  has one kind.
- **Not:** a product (a product is a product-plane project) or an app (a
  UI a project may hold).
- **Source:** Jim, 2026-11-28 (decision card: "Folder, plane,
  deployable"), [planes.md](planes.md).

## Product

- **Means:** a project an end user uses: a product-plane project. It
  usually holds one or more apps.
  Products are treated as separate companies: each runs its own endpoints,
  owns its data and answers its own users, and stays as independent as
  possible.
- **Not:** dev-plane or shared-plane work. Products share libraries,
  patterns and infrastructure definitions, and call a shared-plane service
  only where one exists for a good engineering reason; they never call a
  dev-plane service.
- **Source:** [planes.md](planes.md),
  [decision 0021](decisions/0021-tenant-scoped-product-data.md).

## Reviewer roles

- **Means:** one role per review domain: `change-reviewer` (granted per plane in
  `standards/reviewers.toml`; the per-plane names are `dev-plane-reviewer`,
  `shared-plane-reviewer` and `product-reviewer`, which decision 0019's
  original text calls `software-development-platform-reviewer`,
  `technical-platform-reviewer` and `product-reviewer`), `requirements-`,
  `cost-`, `risk-` (`threat-reviewer` until 2026-12-12), `quality-`,
  `credential-`, `minting-` and `docs-reviewer`. Jim
  holds them all today, except that any human collaborator is a
  `product-reviewer`.
- **Not:** `critical-reviewer` or `standard-reviewer` (dropped as too
  generic), and not the `jimhillr-reviewer` account.
- **Source:** [decision 0019](decisions/0019-review-roles.md).

## `jimhillr-reviewer`

- **Means:** the reviewer: the GitHub App `jimhillr-reviewer-app` (the
  `forge/reviewer` Worker), which approves only the green, unlabeled,
  low-impact PRs its written rules allow. The `jimhillr-reviewer` user that
  came first was deleted on 2026-12-19; the App takes the name once
  GitHub's 90-day hold ends (HUM-VW5V).
- **Not:** a human reviewer: it never satisfies human review, and agents
  never hold its token.
- **Source:** [decision 0014](decisions/0014-faster-pr-approvals.md),
  [pull-requests.md](pull-requests.md) ("The reviewer account").

## Reliability (domain)

- **Means:** the dev-plane domain that owns how everything we run stays
  up: the reliability classes and their targets (uptime, time to recover,
  data we may lose), the vendor register with its three seats, the
  failure-domain map, backups and restores, and drills.
- **Not:** deploy (making one change live safely) or operate (watching,
  paging and incidents), which meet its targets. Not "risk", which is only
  about end users.
- **Source:** Jim, 2026-11-29 (decision card: "New reliability domain"),
  [reliability decision 0001](../../reliability/docs/decisions/0001-reliability-domain.md).

## Reliability class

- **Means:** how much a service being down matters: **A** (end users feel
  it), **B** (our own work stops) or **C** (we lose convenience or
  history). Each class has an uptime target, a time to recover and a limit
  on lost data.
- **Not:** a "tier" (never use that word), a plane or a kind.
- **Source:** [reliability/docs/uptime.md](../../reliability/docs/uptime.md)
  (REL-201).

## Resource ID

- **Means:** the name of a fixed-name resource, `jhr-<type>-<lifecycle>-<id>`:
  `jhr` (short for `jimhillr`), a two-letter resource type (`db`, `os`,
  `sv`...), a **lifecycle** code and 8 random base32 characters. It says
  nothing about what the resource is for; its resource record
  (`<project>/docs/resources/<id>.toml`) says that.
- **Not:** a project or deploy name such as `jimhillr-bear-down`, and not
  the vendor's own internal ID (a D1 `database_id`).
- **Source:** Jim, 2026-12-19,
  [name-mutability.md](name-mutability.md) (NAM-202, NAM-203).

## Risk

- **Means:** only the domain that protects **end users**: their privacy and
  data, security, CVEs, bug bounties, identity theft and similar. Its rules
  are in [security.md](security.md) and the risk models (files still
  named `threat.toml`).
- **Not:** project, delivery, operational or engineering hazards. For those
  say downside, hazard, exposure, weak spot, failure mode, or the chance
  that something breaks. Plans use `## Downsides`, not `## Risks`. The
  eval verdict `at-risk` (to become `degraded`) stays until a code PR
  renames it. Say risk, never threat, for anything in this domain; see
  **Threat**.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Risk means risk to end
  users"), [issue](../../risk/issues/risk-term-code-names.md).

## Risk-critical

- **Means:** code where a wrong answer harms an end user: it decides who
  someone is, what they may do, moves or counts their money, seals or
  hands out secrets, or keeps tenants' data apart. Each project lists its
  risk-critical crates in `docs/verification.toml`, and they keep a share
  of their functions under Kani proofs. A **risk-critical flow** is one
  such decision end to end (the access check, the token check, a
  checkout).
- **Not:** code that is merely important to us (CI, the gate, reports).
  Their failures are hazards, not risk.
- **Source:** Jim, 2026-12-16 ("Start with risk critical libraries and
  flows"); [formal-verification.md](formal-verification.md),
  [decision 0049](decisions/0049-formal-verification-with-kani.md).

## Runbook

- **Means:** step-by-step instructions for a human task (steps,
  permissions, where secrets go, how to verify, cost) in
  `standards/docs/runbooks/` or a project's `docs/runbooks/`. Runbooks
  outlive their tasks.
- **Not:** a plan or an agent skill.
- **Source:** [runbooks/README.md](runbooks/README.md).

## Runway bar

- **Means:** the thin strip at the top of every app header showing the
  app's health level (`good` green, `watch` yellow, `critical` red), the
  worse of the suite's money runway and the app's own capacity, which
  opens an explainer linking to the app's money page and the sponsor
  portal. It tracks no one.
- **Not:** the financial ledger's `runway.json` alone, which is only the
  money half.
- **Source:** Jim, 2026-12-13,
  [design_system 0004](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md).

## Seat

- **Means:** a place for one vendor behind a port. Every vendor
  dependency (one job an outside vendor does for us) is designed with
  three: **SaaS A**, **SaaS B** and **self-hosted**. A seat is `named`,
  `designed`, `ready` or `on`, and is turned on or off by a switch in pane,
  for every plane and product.
- **Not:** an approval: a vendor named in a seat still needs Jim's
  sign-off. Not a "primary" or a "standby" either: seats that are on run
  in parallel.
- **Source:** Jim, 2026-11-29 ("2 SaaS and one self-hosted ... They
  should all work in parallel like the forge design"),
  [reliability/docs/vendor-redundancy.md](../../reliability/docs/vendor-redundancy.md).

## Secret management

- **Means:** what the `secrets` domain does: making, storing, handing out,
  rotating, revoking and auditing secrets. The secret management service
  is the `jimhillr-secrets` Worker in `secrets/service/`.
- **Not:** "broker", the old name, kept only in decisions, audits and
  reviews written before 2026-12-19. Not a relay or proxy for other
  services' requests: the forge relay is forge's
  ([forge decision 0015](../../forge/docs/decisions/0015-relay-in-forge.md)).
- **Source:** Jim, 2026-12-19 ("Maybe we just call it secrets and refer to
  everything it does as secrets or secret management", and "Secret management
  should only ever be worried about secrets and secret management").

## Service

- **Means:** something running: a Worker API, a Durable Object, a
  scheduled job. It is also a kind in `docs/project.toml`.
- **Not:** an app (a UI) or a library. A shared-plane service needs a good
  engineering reason, and nothing calls a dev-plane service (see
  [planes.md](planes.md)).
- **Source:** Jim, 2026-11-28 ("a service to mean a running service").

## Settings check

- **Means:** an entry in `standards/settings.toml` for a setting made by
  hand (never its secret value), which the weekly digest asks Jim to
  re-check on its schedule.
- **Not:** IaC: a setting an OpenTofu provider covers goes into `infra`
  instead.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Settings made by hand"),
  [evals.md](evals.md) ("Human checks").

## Site reputation

- **Means:** what browsers and search engines think of one of our
  registrable domains (`jimhillr.com`): whether Google Safe Browsing or a
  similar list flags it as phishing or malware, and whether a search
  engine has taken a manual action against it. It is judged per domain,
  so one flagged host puts a warning in front of every host on it.
  Rules: WEB-501 to WEB-506 in [web.md](web.md).
- **Not:** search ranking or traffic, which is search performance
  (WEB-509), and not a product's own trust or ratings.
- **Source:** Jim, 2026-12-20, after Safe Browsing flagged
  `jimhillr.com` ([decision 0052](decisions/0052-search-presence-and-reputation.md)).

## Spike

- **Means:** one time-boxed thread of design work, usually on a `low` or
  active project, whose deliverable is a plan, a decision, a prototype
  behind a flag or new issue files, never a production feature. Each half
  (product and other work) keeps a percentage of usage for spikes.
- **Not:** an experiment in production or open-ended research.
- **Source:** [genai decision 0002](../../genai/docs/decisions/0002-work-prioritization.md),
  [priorities.md](../../genai/docs/priorities.md).

## Standards

- **Means:** the repo-wide rules in `standards/docs/`. When AGENTS.md
  disagrees with them, the standards win.
- **Not:** the `standards/` project's code alone; the docs are the source
  of truth.
- **Source:** [README.md](README.md).

## Tech radar

- **Means:** the list of every approved, evaluated and held technology and
  vendor, with each one's budget, billing check and exemplar projects.
- **Not:** the approved vendor list alone; a vendor outside it needs Jim's
  sign-off in a decision record.
- **Source:** [tech-radar.md](tech-radar.md).

## Technology

- **Means:** the fourth facet, beside plane, kind and domain: what a project
  (or a part of one) is built on and where it runs. Its values are the
  tech radar blips, all of them, detected from the project's files into a
  generated `docs/technology.json`. Domain rules say which technologies
  they apply to, which makes a domain by technology matrix.
- **Not:** a domain (a Worker's security is still the risk domain's call),
  a reviewer role, a "tier" or a "platform".
- **Source:** Jim, 2026-11-29; [decision 0037](decisions/0037-technology-facet.md).

## Threat

- **Means:** a retired word. Jim, 2026-12-12: "Our domain is formally
  defined as risk, so we can drop threat anywhere in our monorepo." Write
  **risk** instead: a risk model (one item in it is a risk to end users),
  the risk check, `risk-changed` and `risk-unchanged`, `risk-reviewer`.
  Use "threat" only in a quote of Jim, an outside source's name (such as
  STRIDE threat categories) or a name not yet renamed.
- **Not:** a domain of its own, or a word for new names. Names that still
  say threat (`docs/threat.toml`, THR rule
  IDs, threat-model issue files and workflows; the `threat/` project
  became `risk/model` and `risk/cli` on 2026-12-14) are renamed in phases,
  tracked in the issue files named `risk-rename-*` in `issues/`.
- **Source:** Jim, 2026-11-28 (decision card: "Threat is one item in
  risk"), Jim, 2026-12-12 (above), [security.md](security.md).

## Usage target

- **Means:** the percentage of the week's Claude usage Jim wants a project
  to get, set as `usage` in `genai/priorities.toml`. Product targets plus
  product spikes stay within the product share (`[split] product`, 50%),
  and the same for other work.
- **Not:** a money budget, a promise, or a thread count; the weekly
  credit pacer decides how many threads run.
- **Source:** [genai decision 0002](../../genai/docs/decisions/0002-work-prioritization.md),
  [priorities.md](../../genai/docs/priorities.md).

## Write budgets

- **Means:** the limits on agent writes to any forge: at most 5 threads
  touching a host at once, 20 new PRs or MRs a day (30 on GitLab) and 150 writes an hour
  per account, with a full stop on any rate-limit response.
- **Not:** the credit window or money budgets.
- **Source:** [forge decision 0001](../../forge/docs/decisions/0001-provider-agnostic-processes.md)
  (point 6).
