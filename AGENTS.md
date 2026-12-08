# Agent instructions

Repo-wide rules for any AI coding agent working in this monorepo. Task-specific
procedures live as [Agent Skills](https://agentskills.io) in `.agents/skills/`
(`.claude/skills` is a symlink to the same folder).

## Ground rules

- **User trust, privacy and safety come first (Jim, 2026-12-05).** "We
  should [put] somewhere in our standards that user trust, privacy and
  safety are top priorities over all else." They outrank speed, cost,
  features and every other rule in this file: never trade them away to
  save money, credits or time, and stop and ask Jim when a change puts
  users at hazard. Details in
  [standards/docs/user-trust.md](standards/docs/user-trust.md).
- **No local clone required.** The repo is meant to be fully automated. Do
  maintenance through a GitHub workflow in `.github/workflows/` or an agent skill
  in `.agents/skills/`, never through a script someone has to run locally.
- **Standards are the source of truth.** Coding, testing, documentation, naming
  and workflow rules live in `standards/docs/`. If this file disagrees with
  them, the standards win; fix this file.
- **Use words as the glossary defines them (Jim, 2026-11-28).** Terms
  with a specific meaning here (risk, forge, gate, domain, planes,
  management app, financial ledger, `jimhillr` and more) are defined in
  [standards/docs/glossary.md](standards/docs/glossary.md). Read it before
  writing plans, decisions, PR descriptions, issues or user-facing text,
  and add an entry, with its source, when Jim gives a word a new meaning.
- **Link references whenever possible (Jim, 2026-12-02).** Whenever you
  mention a pull request, commit, file, issue, runbook, decision, plan,
  workflow run, or live URL — in chat replies, PR descriptions, review
  comments, or docs — include it as a clickable link rather than a bare
  number or plain path (full URLs for forge items and live pages in chat/PRs;
  relative Markdown links inside repo docs). See
  [Links and references](standards/docs/documentation.md#links-and-references).
- **Work is tracked as one file per issue** in `issues/` folders (the root
  `issues/` for repo-wide work, `<project>/issues/` for a project's), not in
  GitHub issues and not in `ISSUES.md` files, which are retired so parallel
  PRs stop conflicting (decision 0006). Add an issue by adding a file, close
  it by deleting the file, and see the list with `mise run //:issues`; never
  commit a generated index. The format is in
  `standards/docs/issue-management.md`.
- **Tasks only a person can do** (dashboards, accounts, secrets, billing,
  sign-offs) go in the root `issues/human/`, one file each, never in a
  project's `issues/` and never only in a chat thread. Agents don't work
  them. A weekly Claude scheduled task, "Weekly human issues digest", reports
  them to Jim with the `human-issues-digest` skill (decision 0002).
- **Every human task has a runbook (Jim, 2026-11-27).** "Whenever asking
  for human help, document the requirement, why it can't be automated and
  create a run book. Link the run book in the task." Each
  `issues/human/` file has `## Requirement`, `## Why it can't be automated`
  and `## Runbook` sections and a `runbook:` front matter field, and its
  runbook (steps, permissions, where secrets go, how to verify, cost) is
  in `standards/docs/runbooks/`, added in the same PR. Runbooks outlive
  their tasks, so every human task in the architecture, one-time ones
  included, stays documented. The audit enforces it (ISS-004); the format
  is under "Human issues" in `standards/docs/issue-management.md`.
- **Settings made by hand** (connectors, secrets, Auth0, Cloudflare tokens,
  billing) are listed in `standards/settings.toml`, never with a secret's
  value. A change that makes or needs one adds its entry in the same PR; the
  weekly digest asks Jim to re-check each one on its schedule ("Human
  checks" in `standards/docs/evals.md`).
- **Dashboard settings go into `infra` (decision 0007).** A setting made
  in a vendor dashboard goes into the `infra` project when an OpenTofu
  provider covers it, instead of a human task or a settings check; only
  what no provider can express, or what would put a secret in state,
  stays by hand. How to add one, the plan guards, state and drift are in
  [standards/docs/infra.md](standards/docs/infra.md).
- **Pull requests always open as drafts.** Mark a PR ready for review only once
  you judge it ready for human review. The `open-pull-request` skill has the
  full checklist. Don't hand a PR to a human (or present it as awaiting their
  review) until its checks are green and it is out of draft.
- **One forge per pull request (Jim, 2026-12-01).** Push the branch to both
  forges (`chores creds push`), but open the PR on **one** forge only (GitHub
  by default, via `chores creds pr`). Never open duplicate PRs/MRs on both
  forges; once approved with green checks, the merger service (`forge/merger`)
  merges the same commit onto `main` on both forges ("One forge per pull
  request" in `standards/docs/pull-requests.md`).
- **PR description sections (Jim, 2026-11-27).** "Every PR should have
  these sections: 1) What changed summary (50 words) 2) Why changed
  summary (50 words) 3) Cost changes (<25 words) 4) Risk changes (<25
  words) 5) Details (anything else agents want to include)." Above them,
  "the top most section should be 1) Attention (list of strongly enum'ed
  tags)", one of which is cost changed. This replaces the 75-word
  executive summary. So after any required attribution lines, every PR
  description has `## Attention` (the tags from `chores badges`: one
  requirements, one cost, one threat/risk and one docs tag from a closed
  set; Jim, 2026-11-28: "state if it is only docs being updated which
  includes plans", so a PR whose every file is docs says `docs-only` and goes to the
  `docs-reviewer`, Jim for now, decision 0019), `##
  What changed` (at most 50 words), `## Why` (at most 50), `## Cost
  changes` and `## Risk changes` (under 25 each, `None.` when nothing
  changes) and `## Details` (testing, review notes, links to committed
  plans, decisions and issues). Write it with `chores pr-body`. The format
  and tags are under "Pull request descriptions" in
  `standards/docs/pull-requests.md` and in
  `.github/pull_request_template.md`; the PR summary check (PR-001) warns
  on a missing section, an unknown tag or a summary over its limit.
- **Plans cost out at scale (Jim, 2026-11-28).** "A lot of plan PR say
  cost is zero, but in a planning pr, it should estimate the cost as
  implemented by all current projects and if we had 5x more projects and
  100x more projects." Every plan and decision record has a `## Cost at
  scale` section (money a month, tightest free limit and Claude Code
  effort, Now, at 5x and at 100x the projects), and the PR that adds or
  edits one names `Now`, `5x` and `100x` in its Cost changes instead of
  `None.` (PR-001 warns). Estimates live only in plans and PRs, never in
  the financial ledger. The rules are under "Cost at scale" in
  [standards/docs/cost.md](standards/docs/cost.md).
- **Back to draft before working on a PR (Jim, 2026-11-26).** Before an agent
  starts any work on an existing PR (a fix, a review answer, a merge from
  `main`, any push), it first converts the PR to draft, and marks it ready for
  review again only once its checks are green and it meets the
  `open-pull-request` checklist. This applies to every PR an agent works on,
  including in PR triage.
- **The gate lands every PR; never auto-merge (2026-12-05).** The merge
  gate (`forge/merger`) is the only writer of `main`: it lands an
  approved PR with green checks as one commit on both forges. Never turn
  on GitHub auto-merge or use a forge's merge button: on 2026-12-05 #1130
  merged that way on GitHub only, and the gate stopped until a
  break-glass deploy. An agent marks its PR ready once its checks are
  green, and the approval is the last step. Details are under "Landing"
  in `standards/docs/pull-requests.md`.
- **Human review for red flags and cost (Jim, 2026-11-27).** "Lets make sure
  no prs with red attention flags get auto merged. Cost changes must be
  reviewed by jim", then "Lets make it needs human review". A PR with a red attention tag
  (`must-requirement-changed`) or `cost-changed`, in its diff or its
  description, or the `cost` label, is labeled `human-review` (PR-004,
  `chores gate`) until a human collaborator approves its head commit
  (Jim: "Any human collaborator is fine"); agent accounts (`-agt`),
  `jimhillr-reviewer`, bots and non-collaborators never count. It is not a
  CI check and posts no status, so CI shows only real results (Jim,
  2026-11-28). Agents and `jimhillr-reviewer` never approve it; an agent
  marks it ready once its checks are green, like any agent PR, so the
  human's approval lets the gate land it (Jim, 2026-11-28: "Yes, merge on
  my approval"). Details are under
  "Human review" in `standards/docs/pull-requests.md`.
- **Plans, decisions and retros live in the repo**, not in chat tools or
  hosted docs. Write them as Markdown in the project they are about
  (`<project>/docs/plans/`, `docs/decisions/`, `docs/retros/`) and commit
  them with the related PR (Jim, 2026-11-28: "I saw a lot of plans in
  standards..."). A plan in `standards/docs/plans/` must be listed, with
  why no project owns it, in `standards/plans.toml`; the audit fails any
  other (`chores plans-check`, DOC-013 and DOC-014).
- **Claude memory is short-term (Jim, 2026-11-29).** "We can use claude
  memory for temporary memory through a working day, but we should try
  very hard to commit those ideas to our monorepo for long term storage.
  Then remove memory if it is present in the monorepo documentation. The
  internal claude memory should be considered short term memory to be
  pushed to the monorepo at least once per day." So anything learned that
  a later thread needs goes into the owning doc (this file for rules, a
  project's docs otherwise) in the same PR as the work where possible.
  Each memory file names the repo files that cover it (`metadata.repo`)
  or why it stays (`metadata.keep`), and the daily "Memory harvest"
  scheduled task runs the `memory-harvest` skill (`chores memory`) to move
  the rest into one PR and prune what the repo covers. Coordinator notes
  are in [jimhillr/docs/agent-operations.md](jimhillr/docs/agent-operations.md).
- **Docs live in their domains (Jim, 2026-11-28).** "We should have things
  stored in their domains and standards should just reference them."
  Decisions, plans, runbooks and agent rules go in the project that owns
  them (`<project>/docs/decisions/`, `docs/plans/`, `docs/runbooks/`,
  `<project>/AGENTS.md`), with decisions numbered within that project
  ("deploy 0001"). `standards/` keeps only repo-wide standards and points
  to the rest. Never add a row or bullet to a shared hand-written list
  (an index, a README table, this file) for something one project owns;
  an index across projects is generated by `chores` or lists folders,
  not items. Plan:
  [standards/docs/plans/2026-11-docs-in-their-domains.md](standards/docs/plans/2026-11-docs-in-their-domains.md).

- **Small files, so parallel PRs don't collide (Jim, 2026-12-01).**
  "We should have standards the try to design our software such that
  this is uncommon. Small files with few functions, etc... Can we design
  our docs less monolithically?" The gate refuses a landing when a branch
  and main both changed the same lines of a file, which happened on
  `chores/src/main.rs`, `chores/README.md`, `standards/settings.toml` and
  `bear_down/README.md`. So: one file per item for docs, settings and
  runbooks, never a big file every PR appends to; lists and indexes are
  generated from a folder, never hand-edited; code files do one job with
  a few functions, and a CLI registers each subcommand in its own module
  instead of one big `match`; a README links to a folder instead of
  keeping an append-only table. Splitting today's offenders is tracked
  in `chores/issues/` and `standards/issues/`.

## Project rules and notes

This file is the home for project rules and memory. Keep them here, in the
repo, rather than in any one agent tool's settings.

- **Branch cleanup** is done with the `all-delete-branches.yml` workflow (dry
  run by default), not by deleting branches by hand or with a local script.
- **Pinned dependencies — do not bump:**
  - `dioxus` in `cahokia` is deliberately pinned to an older version.
  - `sycamore` in `sparkhill/website` must stay on 0.8, which `perseus`
    0.4.2 requires.
  - `terrars` in `infra` is pinned with `=`: its generated bindings in
    `infra/src/tfschema/` must be regenerated with the same version, so bump
    it only together with them (see `infra/README.md`).
- **Vendors and free tiers (Jim, 2026-11-26).** Few vendors, but cost
  first; any vendor not on the approved list needs Jim's sign-off, every
  decision question gives each option's cost, and every service stays on
  its free plan (Claude Code is the one paid service). Read
  [cost/AGENTS.md](cost/AGENTS.md) before adding a vendor, a service, a
  deploy or a cost.
- **Agent commits are clearly an agent's (Jim, 2026-11-29).** On every
  forge, the author and committer of every commit an agent makes is an
  agent identity (the host's agent account, a project bot or the gate's
  token, with `Claude <noreply@anthropic.com>` for local commits), never
  Jim. Jim appears on agent work only in `Approved-by:` trailers, which
  the gate writes into the squash commit (forge decision 0001 point 7).
  Never set `user.name` or `user.email` to Jim's, and never commit or
  merge with his token.
- **No secrets in git or state, and a second approval for credentials
  (Jim, 2026-11-26).** No secret value is ever committed or put in
  OpenTofu state, not even encrypted, and agents never approve a
  credential change. Read [secrets/AGENTS.md](secrets/AGENTS.md) before
  adding, minting or changing any secret or credential.
- **Post-quantum cryptography wherever feasible (Jim, 2026-12-04).** "We
  should always use post quantum encryption whenever feasible." Hybrid
  post-quantum TLS (`rustls` on `aws-lc-rs`, not `ring`), ML-KEM and
  ML-DSA for new crypto we choose, and every classical-only use listed
  as an exception in the cryptography inventory: rule 6 in
  [standards/docs/security.md](standards/docs/security.md#rules),
  [risk decision 0002](risk/docs/decisions/0002-post-quantum-cryptography.md).
- **Just-in-time zero trust access, and agents write live only through
  IaC (Jim, 2026-12-07).** "Any live system requires just in time access
  via zero trust. No agent can ever write to a live system without using
  IaC." No standing access to a live system: machines get per-job
  credentials that expire within hours, people go through Cloudflare
  Access with expiring approvals. Never write to a live system by hand
  (vendor API, `wrangler`, connector, dashboard); put the change in a PR
  for `infra` or Push Main CI/CD. Only a break-glass Jim starts is
  exempt. Secrets and credentials are outside the IaC rule but are
  minted (Infra Mint or the broker), as short-lived as possible and
  rotated by re-minting, with as few hand-made roots as possible: rules
  7 to 9 in
  [standards/docs/security.md](standards/docs/security.md#rules),
  [risk decision 0003](risk/docs/decisions/0003-just-in-time-zero-trust-access.md).
- **Evals are continuous improvement (Jim, 2026-11-27).** Evals stay
  green; anything not met becomes an issue file in its project, and work
  on a project adds or fixes its evals as it goes:
  [evals/AGENTS.md](evals/AGENTS.md).
- **Code quality ratchet (Jim, 2026-11-27).** "We also need a process for
  ensuring maintainable code base." Each project's quality findings (clippy
  pedantic and the complexity limits) may only go down, never up, and gaps
  become issue files through weekly quality triage, the same loop as evals
  ([decision 0015](standards/docs/decisions/0015-code-quality-process.md),
  [plan](standards/docs/plans/2026-11-code-quality.md)). The rules, each
  with its enforcer, are the QUAL IDs in
  [standards/docs/code-quality.md](standards/docs/code-quality.md). Leave
  no new findings in files you touch (QUAL-503). Scripts stay Rust-only:
  add no new `.sh` files, and port existing ones into `chores` commands
  over time (QUAL-404).
- **No Python, everything in Rust (Jim, 2026-11-29).** "Our repo should
  not include any python. Everything should be rust." All code is Rust
  unless [standards/docs/README.md](standards/docs/README.md#languages)
  lists an exception (TypeScript for VS Code extensions, config, docs).
  Read that list before writing code in any other language. Add no Python file
  and no inline Python in CI YAML or shell; write it in Rust (a `chores`
  command or the project's admin CLI). The files left to port are listed
  in `standards/python-files.toml`, which only shrinks, and the audit fails
  any other `.py` file (QUAL-408).
- **Admin CLIs, built once (Jim, 2026-11-28).** "Rust scripts can
  sometimes run slow due to build times, so it's okay if we make a admin
  cli for a project so it can be built once and reused many times." A
  project may have one admin CLI binary with a subcommand per routine job
  (like `chores`, `cost`, `threat`), run with `cargo run --quiet
  --manifest-path`, so it builds once per clone and reruns in a fraction
  of a second. One the audit runs over the whole repo builds its
  dependencies optimized. Rules under "Admin CLIs" in
  [standards/docs/rust.md](standards/docs/rust.md#admin-clis).
- **Money (Jim, 2026-11-27).** The financial ledger is double-entry GAAP
  books, counts only actual spend, and records what Jim pays as owed back
  to him: [cost/AGENTS.md](cost/AGENTS.md).
- **Products are separate companies (Jim, 2026-11-28).** "Assume
  products are owned by different companies during architecture. We
  should have shared technical platform services, just libraries and
  patterns." Each product runs its own endpoints on its own origin, owns
  its data and answers its own users; the technical platform shares crates,
  patterns and infrastructure definitions, not services a product's
  requests pass through. Shared database infrastructure is allowed only
  with tenant-scoped tables that one export can move out
  ([decision 0021](standards/docs/decisions/0021-tenant-scoped-product-data.md)).
- **Planes and kinds (Jim, 2026-11-28).** Every project is in one plane
  (dev, shared or product) and has one kind (service, library or tooling);
  never say "tier" or "platform" for these. Keep shared-plane services to
  a minimum, only for good engineering reasons such as cost, risk or
  performance, and prefer shared-plane libraries; keep the product plane as
  independent as possible; and "Dev-plane services should never ever be
  called by shared-plane services or product-plane services." Details in
  [standards/docs/planes.md](standards/docs/planes.md).
- **Two SaaS seats and one self-hosted seat (Jim, 2026-11-29).** "Every
  domain requiring a SaaS vendor should be designed to work with multiple
  vendors (2 SaaS and one self-hosted) and then pane should have the
  ability to activate or de-activate vendors. They should all work in
  parallel like the forge design. This is aspirational and cost is a
  significant consideration." A design that adds a vendor dependency
  fills in its row in the
  [vendor register](reliability/docs/vendors.md) with three seats behind
  one port, and prices each now, at 5x and at 100x. The self-hosted seat
  is designed and off until a trigger fires; a candidate vendor is not
  approved until Jim signs it off. The reliability domain owns the rules
  ([vendor redundancy](reliability/docs/vendor-redundancy.md), REL-1xx)
  and the uptime targets, failure domains and recovery
  ([uptime](reliability/docs/uptime.md), REL-2xx).
- **Product promotion path (Jim, 2026-11-28).** "All projects will start
  out as a subdomain of jimhillr.com with a promotion path to a fully
  fledged product of its own with its own domain." Every project is served
  at `<name>.jimhillr.com` (`incubating`); only a `product` tier project
  moves to its own domain (`promoted`), and only once it meets the
  promotion gates in every domain of concern (mission, requirements,
  traction, revenue, cost, stability, quality, security, data and backups,
  user docs, support, web, operations, name) and Jim approves an executive
  review deck making the case, on a `needs-human` PR. Agents never approve
  a promotion and never buy a domain; a gate a product misses becomes an
  issue file in its project. The gates and the deck are in
  [standards/docs/product-lifecycle.md](standards/docs/product-lifecycle.md)
  ([decision 0029](standards/docs/decisions/0029-product-promotion-path.md)).
- **Independent projects (Jim, 2026-11-28).** "In general when making
  decisions we want every project to be very independent. No centralized
  directories." Facts, exemptions and documents about a project live in
  that project (its `docs/project.toml`, `docs/cost.toml`, `issues/` and
  so on), never in a shared list of projects. A table of every project is
  generated by a command, not committed
  ([decision 0022](standards/docs/decisions/0022-project-metadata-and-product-docs.md)). Anything live a project
  still shares (the Cloudflare account, the Auth0 tenant, the telemetry
  Worker, shared D1 databases) has a migration guide in its
  `docs/isolation.md`, updated by the PR that adds the sharing and checked
  by `chores isolation`
  ([decision 0026](standards/docs/decisions/0026-project-isolation.md),
  [project isolation](standards/docs/project-isolation.md)).
- **Files before databases (Jim, 2026-11-26).** Avoid databases for as long
  as possible. Dev work, results and data (eval results, reports, fixtures,
  scraped data) are files committed to the monorepo: Markdown, JSON, JSON
  Lines, CSV or TOML, next to the project that owns them. When a project
  really needs a database in the repo (queries, joins or indexes over the
  data), use SQLite committed to the repo: prefer a `.sql` text dump that
  builds the database (it diffs and reviews like code), and commit the
  `.sqlite` file itself only when it is small. Rust code reads it with
  `rusqlite` and its `bundled` feature. A hosted database is a last resort,
  for data a deployed service must write at runtime; which one, and when, is
  decided in [decision 0004](standards/docs/decisions/0004-database-engine.md).
  Jim, 2026-12-07: "Pane can likely just have everything stored in the
  repo. I think that would be useful as then the context is there for
  agents. Lets try very hard not to have a database for any features." So
  a feature's live state goes in repo files too, on a data branch when it
  changes faster than the gate lands PRs (the `claims` branch,
  [genai decision 0003](genai/docs/decisions/0003-claims-in-the-repo.md));
  a hosted database needs a decision saying why files can't do it.
- **User docs in every project (Jim, 2026-11-27).** "All projects should
  have user docs for supporting our end users." Every top-level project
  has a user guide at `<project>/docs/user/README.md` with `## Who it's
  for`, `## Getting started`, `## How to ...` and `## Getting help`
  sections ("User docs" in
  [standards/docs/documentation.md](standards/docs/documentation.md#user-docs),
  [decision 0017](standards/docs/decisions/0017-user-docs.md)). The audit
  (`chores user-docs`, DOC-005 to DOC-008) fails a project without one
  unless it is in the shrinking baseline `standards/user-docs.toml`. A PR
  that changes what users see or do updates the guide, and a new project
  ships with one.
- **Third-party content in athenaeum (Jim, 2026-11-27).** "Including
  copywrited content is fine as long as we reference the original owner
  properly and never sell or expose it as a part of our product." Copies of
  others' work may live in `athenaeum`, which is for agents and people to
  understand our coding stance, with the owner named and the original
  linked beside them; never ship them in a product. Details are in
  [athenaeum/CONTRIBUTING.md](athenaeum/CONTRIBUTING.md).
- **Code quality references in athenaeum (Jim, 2026-11-27).** "We can use
  athenaeum project as a store for important documents/blog posts/patterns
  we discover so we can reference them as we write software." Before
  leaning on a design or code quality idea, read its note in
  [athenaeum/resources/code_quality/](athenaeum/resources/code_quality/README.md),
  and when a source changes how we write code here, add a note for it
  there. The standards still hold the rules; the notes explain them.
- **Applications never link to GitHub (Jim, 2026-12-05).** "Applications
  should never link to GitHub." No page, footer, note or button in an app
  people use sends them to github.com (or any forge). Content an app
  shows from the repo (user guide, privacy, where the money goes) is
  prerendered at build time into static pages the app serves on its own
  origin, written for its users rather than copied from internal docs.
  Gaps are issue files in the owning project.
- **GitHub is only a forge (Jim, 2026-12-06).** "In general I'd like to
  reduce our dependence on GitHub as much as possible and only use it as
  a forge." Use GitHub for git hosting, review and CI, as one of our two
  forges, and for nothing else: no GitHub Sponsors or other GitHub
  payments, no GitHub Pages, no GitHub-hosted docs or sign-in for
  products. A design that would add a GitHub dependency beyond the forge
  picks another seat; existing ones become issue files to move off.
  Sponsorship moves to our own portal
  ([cost decision 0001](cost/docs/decisions/0001-sponsorship-portal-and-payments.md)).
- **Check every name before it ships (Jim, 2026-12-06).** "We should
  add a standard check for anything we name to ensure it's not
  trademarked or restricted in any country. We should also do a language
  analysis to ensure we don't accidentally use slurs or something like
  that." Every name people see (product, feature, slogan, domain,
  published package) gets a trademark and restricted-word search and a
  multilingual language check, recorded in `<project>/docs/names/`, and a
  conflict or offensive meaning goes to Jim:
  [standards/docs/name-check.md](standards/docs/name-check.md).
- **`en-US`, spell checked (Jim, 2026-12-08).** "Spell check
  all of our apps. For some reason practice is spelled practise in blue <!-- spellchecker:disable-line -->
  eel. We should definitely have some kind of spell check standard or
  process." Everything we write (app text, docs, comments, identifiers)
  is `en-US` (US English), and we name languages by their BCP 47
  tags (`en-US`, `es-MX`). `chores spelling` runs typos in the audit, so the
  hooks and PR CI fail a misspelling or an `en-GB` spelling; a word used
  on purpose goes in the project's `docs/spelling.toml` with its reason:
  [standards/docs/spelling.md](standards/docs/spelling.md).
- **Websites are found, readable by agents and fast (Jim, 2026-11-28).**
  "We should add some standards around seo, agent optimization, and
  website performance." Every site we deploy follows
  [standards/docs/web.md](standards/docs/web.md) (WEB-1xx search, WEB-2xx
  agents such as `llms.txt`, JSON-LD and content in the HTML, WEB-3xx Core
  Web Vitals and budgets), checked by Lighthouse CI and `chores site-check`
  ([decision 0028](standards/docs/decisions/0028-web-checks.md)). A PR
  that adds or changes a site's pages keeps it within its rules and its
  baseline in `standards/web.toml`.
- **Performance is its own domain, and production is never loaded (Jim,
  2026-11-28 and 2026-11-29).** "How are we handling performance testing?
  We need to add a tech solution for that?", then "Do we have a
  performance domain?" and "Yes". The [performance domain](performance/README.md)
  owns speed budgets for every service and site, as evals that must stay
  green ([rules](performance/docs/rules.md), performance decisions
  [0001](performance/docs/decisions/0001-performance-domain.md) and
  [0002](performance/docs/decisions/0002-performance-testing.md)):
  Workers get `load` evals run with oha against a local `wrangler dev` and
  D1 on the runner; timed flows get `@perf` Playwright tests; production
  is only probed and watched through Cloudflare analytics; Worker size,
  startup and query plans are checked offline. Never point load at
  anything Cloudflare runs for us, previews included (PERF-201). A PR that
  adds a Worker route adds its load eval, and loosening a budget needs the
  `performance-reviewer`.
- **Every deploy says what it is (Jim, 2026-11-29).** "All deployments
  should include the deployed sha and time of deploy somewhere in the
  app/service so that agents can introspect a live app/service when
  debugging issues." Every deployed app and service answers
  `GET /version.json` with its project, commit, deploy time and CI run;
  the shared deploy tasks write it, a Worker without static assets serves
  it from its `DEPLOY_*` vars, and the deploy job fails when the live file
  doesn't name the deployed commit. Rules in
  [deploy/AGENTS.md](deploy/AGENTS.md).
- **Cloudflare Pages names (Jim, 2026-11-26).** Every Pages project is
  named `jimhillr-<project>` (served at `jimhillr-<project>.pages.dev`), so
  it never collides with another account's `*.pages.dev` name. The audit
  enforces it (FT-006); details in
  [standards/docs/naming.md](standards/docs/naming.md#cloudflare-pages-projects).
- **Name things `jimhillr`, not `monorepo` (Jim, 2026-11-27).** "Lets
  not use the nomenclature monorepo anywhere in our implementations. Use
  jimhillr instead." New identifiers (headers, user agents, meta tags,
  token and key labels, resource names, crates, folders) use `jimhillr`,
  such as `x-jimhillr-synthetic` and the `jimhillr-evals` user agent. The
  only exceptions are names we don't own: the GitHub repository
  `jimhillr/monorepo` itself and mise's `monorepo_root` setting and
  `[monorepo]` table. The repo-tooling project that was `monorepo/` is now
  `jimhillr/`. Prose may still call the repository a monorepo.
- **"Risk" means risk to end users (Jim, 2026-11-28).** "For this project
  risk is specifically a domain focused on mitigating risk for end users.
  Protecting their privacy and their data which typically includes
  security, cve protection, bug bounties, identity theft and other similar
  concerns." Use "risk" only for that domain: what our software could do to
  the people who use it (privacy, their data, security, CVEs, bug bounties,
  identity theft). Its rules live in `standards/docs/security.md` and the
  threat models. For anything else, use a plainer word: downside, hazard,
  exposure, weak spot, or the chance that something breaks. Plans and
  decisions use a `## Downsides` section, not `## Risks`. Names that code
  still checks (the `at-risk` eval verdict, the `threat-risk-*` attention
  tags, `--risk` and `## Risk changes` in PR bodies) stay until a code PR
  renames them ([issue](issues/risk-term-code-names.md)).
- **Labels.** A PR that needs a person (Jim's sign-off, a manual step, an
  unsafe change) gets the `needs-human` label (Jim, 2026-11-26; it replaces
  `needs-jim`). PR CI's **Cost summary** job adds `cost` to any PR that
  changes what the repo uses or costs, and `needs-human` when it adds a
  vendor or money or raises a budget (standards/docs/cost.md). The
  Human review workflow adds `human-review` to a PR waiting for a human's
  approval and takes it off once one approves.
- **Retire what you rename (Jim, 2026-11-26).** Renaming or removing a
  resource (a Pages project, Worker, binding, URL, release) retires the old
  one in `standards/resources.toml` in the same PR, with Jim's approval
  (`needs-human`). Nothing is deleted just because it is unclaimed; the
  rules and the safe deletion order are in
  [standards/docs/resources.md](standards/docs/resources.md).
- **No project templates.** The old `example/` templates are intentionally
  gone and must not be restored. Create new projects by hand.
- **Merge rule.** The gate lands any PR, including one an agent's own
  thread opened, once it is mergeable (agents never merge by hand): not a
  draft, no merge conflict, at least one approving review on the current head commit and no outstanding
  "changes requested", and green checks. Green means every check has finished
  and passed, except a check that is also failing on the latest `main` commit
  for reasons the PR didn't cause. A pending check is never green. Agents
  still never approve their own PRs. Details are in
  `standards/docs/pull-requests.md`.
- **The reviewer account (Jim, 2026-11-27).** "A third GitHub account to
  do approvals so we can be explicit about what is being auto-approved and
  establish a process for that approver." `jimhillr-reviewer` approves
  only the green, unlabeled, low-impact agent PRs its written rules allow
  (the `All Auto Review` workflow, "The reviewer account" in
  `standards/docs/pull-requests.md`, decision 0014); Jim approves the
  rest, and reads every merged PR afterwards on pane's Acknowledge page.
  Agents never hold or ask for its token, never remove a red or orange
  label to get a PR approved, and never split a change to dodge its
  protected paths or size limit.
- **PR lifecycle.** Every PR, from any author, is driven to closure (merged
  or closed). The policy is in `standards/docs/pull-requests.md`. A scheduled
  agent task, "PR triage", runs three times a day as `jimhillr-agt` on
  every open PR: it approves safe dependabot and human PRs (the gate lands
  them), closes superseded or pinned bumps
  (and conflicting ones Dependabot can't rebase, so it recreates them), adopts
  orphaned agent PRs, marks green agent PRs ready, hands bumps that break the build to an agent to fix, and
  labels only real decisions for a person `needs-human`. Each run also
  checks the README's repo health badges and tries to fix what is red, at
  most one fix PR per run ([standards/docs/repo-health.md](standards/docs/repo-health.md)). Safe to approve means
  green checks, no conflict, never the pinned bumps above, no auth or secrets
  changes unless trivially safe, and for a major bump (a 0.x minor bump counts
  as major) release notes with no breaking change that CI wouldn't catch
  (Jim, 2026-11-26). It reads this file for extra pins, so list
  any new pins here.
- **Multi-vendor agent orchestration and ceilings (Jim, 2026-12-02).** All
  AI coding agents (Claude, Gemini/Antigravity and future vendors) share
  common thread-count rules (5-thread floor, at most 8 new threads per
  burst only with readable telemetry, conservative `<= 5` ceiling without
  telemetry), hard stops on overage or quota errors, `>= 50%` product
  share via `chores next-task`, one issue per thread, one forge per PR,
  clean teardown and clickable links everywhere. Rules in
  [genai/AGENTS.md](genai/AGENTS.md) and
  [genai/docs/orchestration.md](genai/docs/orchestration.md).
- **Pause on Claude overage (Jim, 2026-11-27).** When any agent session
  reports overage usage (`rate_limit_info.isUsingOverage` from the session
  API), the coordinating agent starts no new threads until the usage
  resets, and PR triage reports it to Jim. Running threads finish their
  current step. This overrides "keep threads working" and applies across
  every agent vendor per [genai/AGENTS.md](genai/AGENTS.md). The tracking
  process is in
  [cost/docs/plans/2026-11-cost-tracking.md](cost/docs/plans/2026-11-cost-tracking.md).
- **Incidents (Jim, 2026-11-29).** "We should have a procedure for an
  incident including open, identify root cause remediation, postmortem,
  and follow-up actions." Anything that stops or degrades what we run or
  depend on, a forge refusing us included, is an incident: stop writing to
  the broken system and follow the
  [incident response runbook](operate/docs/runbooks/incident-response.md)
  ([operate decision 0001](operate/docs/decisions/0001-incident-process.md)).
  One commander thread is the only one that asks Jim for anything about
  it, from one tested playbook, one step at a time. Rules in
  [operate/AGENTS.md](operate/AGENTS.md).
- **Never idle without saying why (Jim, 2026-11-26).** Before an agent's
  thread goes quiet, it posts a short message saying what it is waiting on
  (a hook or CI run, a review, an answer) and roughly when it expects to
  continue. A thread with nothing running is either resolved as done or
  asks Jim a question that says why it can't close, so it shows as waiting
  on him. A checklist update alone doesn't count.
- **No hidden crons (Jim, 2026-12-01).** Every scheduled process is
  visible to Jim and documented in the repo, whatever vendor runs it.
  Workflow and Worker crons are in the repo already; each agent
  scheduled task has a doc with front matter in
  `standards/docs/scheduled-tasks/`, updated whenever the task is
  created, changed or deleted. `chores schedules` prints the inventory
  (SCH rules in that folder's README).
- **Weekly credit pacing (Jim, 2026-12-05).** "Lets build a pacing
  system that uses up our weekly credits in about 6 days. I wouldn't
  worry too much about the hourly credits. With the goal being a 50/50
  split between product work and other work." The hourly "Weekly credit
  pacer" scheduled task (a fresh run each hour, never bound to the
  coordinator's session) reads the seven-day usage from the sessions'
  rate-limit events and asks the coordinating agent to start threads
  only while the week is behind a straight line to 100% at day 6, with
  at least 5 working then; ahead of the line it starts nothing. The
  five-hour window is only a hard stop, and the overage pause still
  wins. It replaced the five-hour "Credit window check" (decision 0013).
  The rule is
  [genai decision 0001](genai/docs/decisions/0001-weekly-credit-pacing.md),
  the prompt is in
  [standards/docs/scheduled-tasks/weekly-credit-pacer.md](standards/docs/scheduled-tasks/weekly-credit-pacer.md),
  and the multi-vendor generalization lives in
  [genai/AGENTS.md](genai/AGENTS.md).
- **Agent actors use spare credits (Jim, 2026-11-29).** "If our PR
  budget is too slow to use all the credits, we should establish
  processes that need credits but don't result in significant PR traffic
  (things such as audits, deep reviews of existing patterns,
  reconciliation of design flaws, etc...)", and "a set of agent actors
  that are focused on specific things ... hyper focused on each of the
  domains, kinds, etc.. so they are constantly checking the state of our
  projects and ensuring they are continuously improving." The actors
  (one lens each: a product, a domain, the planes or a kind) are in
  `standards/actors.toml` ([actors.md](standards/docs/actors.md)). When
  the credit window asks for threads PR work can't take (the day's MR
  budget is spent, five threads touch a forge, or no issue is workable),
  the coordinating agent starts `run-an-actor` threads instead, product
  actors first while product work is under half, but only with headroom
  in both the five-hour and the seven-day window (Jim, 2026-11-29:
  "don't overdo audits unless there is both hourly window and weekly
  window headroom"), at most 4 per check. A run makes no forge
  writes: it leaves its issue
  files and report as a patch in `/mnt/project-files/audits/inbox/`, and
  one harvest MR a day lands them all. The catalog and rules (AUD IDs)
  are in [standards/docs/audits.md](standards/docs/audits.md)
  ([decision 0036](standards/docs/decisions/0036-audits-for-spare-credits.md)).
- **Product share (Jim, 2026-11-28).** "I'd like to ensure that at least
  50% of all of my claude credits are being used on product work, not to
  let the platform work overwhelm it." A soft heuristic: when new threads
  start, `chores next-task --working <one project per working thread>`
  prefers product issues while products (decision 0019's `product` tier)
  are under half of the working threads and last week's merged PRs. Pass
  `--working` whenever you pick for new threads. Details are under
  "Product share" in
  [decision 0013](standards/docs/decisions/0013-credit-window-scheduler.md).
- **Starting new work.** Apart from the credit window check above, there
  is no scheduled job for new work. Whenever no agent PRs or agent tasks
  are in flight, the coordinating agent starts a new
  task by running the `start-a-new-task` skill.
- **CI on `main` may be red.** Judge a PR by whether the projects it changes
  pass, not by the overall status.

## Dev commands

Each project's build, test and CI steps run through the repo's task runner.
Run the CI task for every project you changed and make it pass before
opening or readying a PR.

Git hooks do that for you: once set up, every commit and push runs
`mise run //:audit` and the CI task in each affected project, the same checks
PR CI runs. Set them up at the start of every session, before your first
commit, and never skip them (`LEFTHOOK=0`, `--no-verify`) to get a change
through. If a hook fails, fix the failure and commit again. The only
exception is a check that fails because a cloud sandbox can't install a tool;
[standards/docs/git-hooks.md](standards/docs/git-hooks.md) has the fallback,
and the PR must say which checks didn't run.

- Set up git hooks (once per clone): `mise run //:hooks`
- Run the hook checks without committing: `bash standards/scripts/hooks.sh pre-push`
- Install project tooling: `mise install` (in the project directory)
- Run CI for a project (fmt, clippy, build, tests, and npm tests where a
  `package.json` exists): `mise run ci`
- Run only tests: `mise run test`
- Fix formatting and lints: `mise run fix`
- List the project's tasks: `mise tasks`
- List the open issues: `mise run //:issues` (`-- --human` for human tasks)
- Check the repo standards: `mise run //:audit`
- Check spelling (SPL rules, also part of the audit): `cargo run --quiet
  --manifest-path chores/Cargo.toml -- spelling` (`--all <project>` lists
  one project's findings)
- Check the code quality ratchet (QUAL-501) for a Rust project:
  `cargo run --quiet --manifest-path chores/Cargo.toml -- quality --check
  --project <project>` (`--update` lowers its `docs/quality.toml`)
- Routine agent work (pick the next issue, write a PR description, write
  an issue file): `cargo run --quiet --manifest-path chores/Cargo.toml --
  <command>`; the commands are in [chores/README.md](chores/README.md).
  When you notice routine work a script could do, add a command there
  rather than repeating it by hand
  ([baked skills plan](chores/docs/plans/2026-11-baked-skills.md)).

Skills refer to this section instead of naming commands directly, so when the
task runner changes, only this section needs updating.

Every project has the same tasks (`ci`, `fix`, `build`, `test`, `dev`,
`release`, `deploy`, `evals`), from one shared file in `standards/tasks/`.
The rules and decisions (no root Rust workspace, no committed build
artifacts) are in [standards/docs/mise.md](standards/docs/mise.md). CI runs
`mise run ci` and then `mise run evals` in each changed project; pushes to
`main` also run `mise run deploy`.

## Skills

| Skill | Use it to |
| --- | --- |
| `start-a-new-task` | Pick one issue from the `issues/` folders and complete it end to end. |
| `code-review` | Review one project against the standards and record five TODOs. |
| `human-issues-digest` | Report the open `issues/human/` tasks and `needs-human` PRs to Jim. |
| `open-pull-request` | Branch, commit, open a draft PR, and mark it ready when it is. |
| `write-issue` | Write an issue file or a human task with its runbook through the `chores` command. |
| `eval-triage` | On demand, for the eval calls the daily triage workflow can't make: rollback advice for a deploy that failed its evals, and an eval Jim disputes. |
| `deep-project-review` | Review the next project in the rotation in depth and deliver a Marp slide deck in `docs/reviews/` for Jim. Run weekly by the "Weekly deep project review" scheduled task. |
| `run-an-actor` | Run one agent actor's read-only audit (no MR of its own) into the audit inbox, or harvest the inbox into the day's one audits MR. |
| `start-antigravity-orchestrator` | Turn a Gemini/Antigravity conversation into an isolated multi-worker orchestration thread following `genai/AGENTS.md`. |
| `memory-harvest` | Move Claude memory into the repo docs in one PR a day and prune what the repo covers. Run daily by the "Memory harvest" scheduled task. |

New skills go in `.agents/skills/<name>/SKILL.md` and must follow the
[Agent Skills specification](https://agentskills.io/specification). The
`Agent Skills` workflow validates them on every pull request.
