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

## App manager

- **Means:** a non-engineer, signed in with Auth0, who sets an app's modes
  (feature flags) for its users in that project's management app.
- **Not:** a developer (Jim and the agents, who add modes in code), and not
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
  (`## Attention`), one each for requirements, cost, threat/risk and docs,
  written by `chores badges`. Red (`must-requirement-changed`) and
  `cost-changed` send the PR to human review.
- **Not:** GitHub or GitLab labels (`needs-human`, `cost`, `human-review`),
  which are set by workflows, and not free-form tags: an unknown tag fails
  PR-001.
- **Source:** [pull-requests.md](pull-requests.md) ("Pull request
  descriptions").

## `chores`

- **Means:** the Rust admin CLI of deterministic commands for routine agent
  work (pick the next issue, write a PR body, write an issue file), so
  tokens go only to novel work.
- **Not:** a place for one-off scripts or new `.sh` files; routine work you
  notice gets a new `chores` command.
- **Source:** [chores/README.md](../../chores/README.md),
  [baked skills plan](plans/2026-11-baked-skills.md).

## Credit window

- **Means:** the five-hour Claude usage window. The hourly "Credit window
  check" starts extra threads so a window doesn't end under 85% used.
- **Not:** a budget in money; the money budget for Claude Code is $25 a
  month. The overage pause always wins over the credit window.
- **Source:** [decision 0013](decisions/0013-credit-window-scheduler.md).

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

- **Means:** the software-development-platform project that owns
  everything after a merge: building, promoting, releasing and rolling back
  what landed on `main`.
- **Not:** `mise run deploy` (the per-project task CI runs), a product's
  "deploy project" (its Pages project or Worker), or a DNS domain.
- **Source:** proposed in the deploy project's decision 0001, staged
  outside the repo until it lands.

## Docs-only

- **Means:** the attention tag for a PR in which every changed file is
  docs, plans included. The `docs-reviewer` (Jim for now) reviews it.
- **Not:** a way to hide other tags: a docs-only PR still shows any red or
  orange tag.
- **Source:** [pull-requests.md](pull-requests.md),
  [decision 0019](decisions/0019-review-roles.md).

## Domain

The word has several senses here. Say which one you mean.

- **Means:** (1) a **review domain**, the area a reviewer role covers
  (`change`, `requirements`, `cost`, `threat`, `quality`, `credential`,
  `minting`, `docs`); (2) a **domain of concern**, an area a product must
  pass a promotion gate in (mission, cost, security, support and so on);
  (3) an area of the platform owned by one project, such as forge or
  deploy; (4) a DNS name such as `jimhillr.com`.
- **Not:** interchangeable. "Risk" is one specific domain, below.
- **Source:** [decision 0019](decisions/0019-review-roles.md),
  [product-lifecycle.md](product-lifecycle.md).

## Downsides

- **Means:** the section in plans and decisions for what could go wrong
  with a choice (`## Downsides`).
- **Not:** `## Risks`. See **Risk**.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Risk means risk to end
  users").

## Evals, requirements and verdicts

- **Means:** a project's requirements live in `docs/requirements.md`; its
  evals (`evals.toml`) check them, and each requirement gets a verdict
  (`met`, `at-risk`, `unknown`). Anything not green becomes a `FIX` or
  `TODO` issue file. Evals are continuous, never a one-off project.
- **Not:** unit tests (`mise run test`). The `at-risk` verdict is an old
  name kept until a code PR renames it; it doesn't use "risk" in the
  end-user sense.
- **Source:** [evals.md](evals.md).

## Financial ledger

- **Means:** the repo's public double-entry record of actual money
  movements (spend and revenue only), every cent attributed to one project.
  What Jim pays is owed back to him.
- **Not:** "the books" (don't call it that), and never budgets, estimates or
  assumed costs, which go in `docs/cost.toml`.
- **Source:** [money.md](money.md), [cost.md](cost.md) ("Accounting
  rules"), [decision 0016](decisions/0016-holding-and-handling-money.md).

## Forge

- **Means:** provider-agnostic source control: the software-development-
  platform project that owns how our code is hosted, reviewed, merged,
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

## Gate

The word has three senses here. Say which one you mean.

- **Means:** (1) the **merge gate**, `jimhillr/gate`, the Cloudflare Worker
  that takes webhooks from every forge, posts one commit status, enforces
  the write budgets and merges an approved, green change; (2) a
  **promotion gate**, a bar a product must clear in one domain of concern
  before it gets its own domain; (3) `chores gate`, the command behind the
  human review check (PR-004).
- **Not:** a CI check in general, or a host's branch protection.
- **Source:** [forge decision 0001](../../forge/docs/decisions/0001-provider-agnostic-processes.md),
  [product-lifecycle.md](product-lifecycle.md),
  [pull-requests.md](pull-requests.md).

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

## Incubating and promoted

- **Means:** the two stages of a project. Every project starts
  `incubating` at `<name>.jimhillr.com`; a `product` project becomes
  `promoted`, with its own domain, once it passes every promotion gate and
  Jim approves its review deck.
- **Not:** tiers (below). Agents never approve a promotion or buy a domain.
- **Source:** [product-lifecycle.md](product-lifecycle.md),
  [decision 0029](decisions/0029-product-promotion-path.md).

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
- **Not:** `monorepo`, which is never used in implementations. Prose may
  still call the repository a monorepo.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Name things jimhillr"),
  [naming.md](naming.md).

## Management app

- **Means:** each project's own web app where its app managers set modes
  and see the change history. Pane is the management app for platform
  work.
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

## Pane

- **Means:** the project that gives Jim one place to review the repo's
  work, acknowledge merged PRs, see human issues, cost and revenue. It is
  also the platform's management app.
- **Not:** a product.
- **Source:** [pane/README.md](../../pane/README.md).

## Product

- **Means:** a project an end user uses (the `product` tier). Products are
  treated as separate companies: each runs its own endpoints, owns its data
  and answers its own users.
- **Not:** the platform. Products share only libraries, patterns and
  infrastructure definitions, never a service their requests pass through.
- **Source:** [decision 0019](decisions/0019-review-roles.md),
  [decision 0021](decisions/0021-tenant-scoped-product-data.md).

## Reviewer roles

- **Means:** one role per review domain: `change-reviewer` (named per tier
  as `software-development-platform-reviewer`, `technical-platform-reviewer`
  and `product-reviewer`), `requirements-`, `cost-`, `threat-`, `quality-`,
  `credential-`, `minting-` and `docs-reviewer`. Jim holds them all today,
  except that any human collaborator is a `product-reviewer`.
- **Not:** `critical-reviewer` or `standard-reviewer` (dropped as too
  generic), and not the `jimhillr-reviewer` account.
- **Source:** [decision 0019](decisions/0019-review-roles.md).

## `jimhillr-reviewer`

- **Means:** the machine account that approves only the green, unlabelled,
  low-impact agent PRs its written rules allow.
- **Not:** a human reviewer: it never satisfies human review, and agents
  never hold its token.
- **Source:** [decision 0014](decisions/0014-faster-pr-approvals.md),
  [pull-requests.md](pull-requests.md) ("The reviewer account").

## Risk

- **Means:** only the domain that protects **end users**: their privacy and
  data, security, CVEs, bug bounties, identity theft and similar. Its rules
  are in [security.md](security.md) and the threat models.
- **Not:** project, delivery, operational or engineering hazards. For those
  say downside, hazard, exposure, weak spot, failure mode, or the chance
  that something breaks. Plans use `## Downsides`, not `## Risks`. Code
  names `at-risk`, `threat-risk-*` and `## Risk changes` stay until a code
  PR renames them.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Risk means risk to end
  users"), [issue](../../issues/risk-term-code-names.md).

## Runbook

- **Means:** step-by-step instructions for a human task (steps,
  permissions, where secrets go, how to verify, cost) in
  `standards/docs/runbooks/` or a project's `docs/runbooks/`. Runbooks
  outlive their tasks.
- **Not:** a plan or an agent skill.
- **Source:** [runbooks/README.md](runbooks/README.md).

## Settings check

- **Means:** an entry in `standards/settings.toml` for a setting made by
  hand (never its secret value), which the weekly digest asks Jim to
  re-check on its schedule.
- **Not:** IaC: a setting an OpenTofu provider covers goes into `infra`
  instead.
- **Source:** [AGENTS.md](../../AGENTS.md) ("Settings made by hand"),
  [evals.md](evals.md) ("Human checks").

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

## Tiers

- **Means:** every top-level folder is in exactly one tier:
  `software-development-platform` (how we make, check, deploy and guard
  software; strict review), `technical-platform` (reusable components
  products are built from) or `product` (what an end user uses; fast
  lane). "Platform work" means the first two.
- **Not:** stages (incubating, promoted) or review domains.
- **Source:** [decision 0019](decisions/0019-review-roles.md) (the
  tier list moves to `standards/reviewers.toml` when that file lands).

## Write budgets

- **Means:** the limits on agent writes to any forge: at most 5 threads
  touching a host at once, 20 new PRs or MRs a day and 150 writes an hour
  per account, with a full stop on any rate-limit response.
- **Not:** the credit window or money budgets.
- **Source:** [forge decision 0001](../../forge/docs/decisions/0001-provider-agnostic-processes.md)
  (point 6).
