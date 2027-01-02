| `screenshots` | `open-pull-request` | Agents shipping UI PRs with no screenshots, since forge image uploads need a person in a browser |
# chores

Deterministic commands for routine agent work, so agents spend tokens only
on novel work (Jim, 2026-11-27). Each command applies rules already written
in `standards/docs/` and is called from a skill in `.agents/skills/`, which
leaves only the judgment to the model. Why and what comes next is in the
[baked skills plan](docs/plans/2026-11-baked-skills.md).

A check reads the working tree and nothing else, so it gives the same answer
anywhere. What reaches the network says so here:

- `creds`, and `screenshots publish` in a clone of the relay: secret
  management, which pushes and talks to the forges.
- `claims`: the `claims` branch, through git.
- `forge` and `mr-budget`: the forges' own APIs, with a token from `creds`.
- `feedback read`: a product's own agent read API.
- `schedules --sync-jobs`: the job engine it is pointed at.
- `tools`: the prebuilt tools' store.
- `screenshots capture`: the pages it is told to open.
- `hooks`: `git fetch` of main before a push. `quality`, `licenses`,
  `verify` and the checks that run another project's CLI go through cargo,
  which may fetch crates.

## Commands

Run from anywhere in the repo (cargo is in every sandbox; the first run
compiles it, about half a minute on 4 cores):

```bash
c() { cargo run --quiet --manifest-path "$(git rev-parse --show-toplevel)/chores/Cargo.toml" -- "$@"; }

# The next issue, in the start-a-new-task order, with its text and epic notes.
c next-task
c next-task --project cookbook            # scoped to one project
c next-task --count 5 --exclude pane,epic:Cost check   # one per project, for new threads
c next-task --batch 5                   # up to 5 to-dos of the project for one PR (3 by default)
c next-task --skip cookbook/issues/x.md   # an open PR already has it
c next-task --count 5 --working cookbook,pane,repo   # prefer products while under half
c next-task --count 5 --claims        # also leave out what live claims hold
c next-task --json                    # also lists what is held back and why

# Jim's work priorities (genai decision 0002): a table per half with each
# project's usage target, actual share, outstanding work and weeks to finish.
c priorities
c priorities --working bear_down,repo --json   # for pane
c priorities --check          # the per-half caps (PRI-001), run by the audit

# Per-user flags and personas (auth_sdk decision 0007): every authz/flags.toml
# and personas.toml against the app's levels (PER-001 to PER-005), run by the audit.
c personas

# Claim a project so parallel agents don't collide (genai decision 0003).
# One TOML file per holder on the `claims` data branch; no database.
c claims claim cookbook --item cookbook/issues/x.md --label "claude: <thread title>" --link <thread url>
c claims renew                # hourly during long work; a claim expires after 2 hours
c claims list                 # who holds what
c claims release              # once the PR is open or the work stops

# Forge credentials for agent sessions (forge decision 0005). Once per
# session: git uses chores creds for github.com and gitlab.com, and the
# github, gitlab and relay remotes exist. Every write goes through the
# relay in secret management (forge decision 0014), which refuses main and
# tags; a minted GitHub token only reads.
c creds setup
c creds login --label antigravity   # browser-approved 24h/5d session (when no JIMHILLR_AGENT_KEY)
c creds push                  # current claude/* branch through the relay, its new Git LFS files first; never main; fills in GitLab's copy
c creds delete <branch>       # that claude/* branch through the relay, never main
c creds pr --title "<title>" --body-file /tmp/pr-body.md   # draft change on the branch's forge
c creds change update <branch> --ready   # or --draft, --title, --body-file, --close
c creds change ask <branch>   # right before asking Jim about it: exit 1, and why, if it landed or is closed, a draft, not green or already approved
c creds token github.com      # a READ-only token on stdout, for API reads only
c creds stop github.com --reason "429 on POST /pulls"   # after any rate limit

# Before opening a GitLab MR: today's (UTC) agent MRs against the budget in
# standards/reviewers.toml. Exit 1 at the limit; --lift takes a link to
# Jim's message lifting it.
c mr-budget

# A PR description in the shape pull-requests.md asks for, checked against
# PR-001 (exit 1 with the warnings when a section is missing or empty, an
# attention tag is unknown, a summary is over its word limit, or the branch
# adds or edits a plan or decision and --cost doesn't name Now, 5x and 100x,
# or the branch changes UI files and has no --screenshots).
c pr-body --login jimhillr-agt --requested-by Jim --thread-url <url> \
  --what "At most 50 words." --why "At most 50 words." \
  --cost "Under 25 words (default None.)" --risk "Under 25 words (default None.)" \
  --details "Hooks passed (audit, chores CI). [The plan](standards/docs/plans/x.md)." \
  --footer "<platform lines>" --out body.md
c pr-body --check body.md                 # check an existing description

# Before and after screenshots for a PR that changes what users see (forge
# decision 0013): headless Chrome at phone and desktop sizes, then a commit
# that adds them and one that takes them out, so they never reach main.
c screenshots capture --page home --after http://localhost:8080/ --before https://<name>.jimhillr.com/
c screenshots publish --out /tmp/shots.md   # prints the table; push, then:
c pr-body ... --screenshots "$(cat /tmp/shots.md)"

# The Attention section pr-body puts under the attribution lines: one tag
# each for requirement changes (red for a must), cost file changes and
# threat/risk file changes, against the base.
c badges --base origin/main

# The human-review label (PR-004): exit 1 while a PR with a red attention tag
# or a cost change (diff, description or `cost` label) lacks a human's approval
# of its head commit. The Human review workflow runs it and labels the PR;
# agents rarely need to.
c gate --author jimhillr-agt --head <sha> --body body.md --labels cost,docs \
  --reviews reviews.json --json gate.json

# Issue files that pass the audit the first time.
c new-issue --folder cookbook --slug fix-week-header --kind fix --priority backlog \
  --text "The week header overlaps on phones; see ..."
c new-issue --folder cost --slug cost-phase-4 --epic "Cost check / Phase 4: evals" --order 10 --text "..."
c new-issue --folder infra --slug narrow-token --kind fix --replaced-by deploy/docs/issues/deploy-phase-3-tofu-dispatch.md \
  --text "..."        # held back while that migration is open (--blocked-by works the same)
c new-issue --folder cookbook --slug callbacks --kind fix --priority user-hazard \
  --text "..."        # someone using a live product can be harmed today: picked first
c new-issue --folder pane --slug tidy-spacing --priority polish --text "..."   # picked last
c new-human-task --slug make-state-passwords --project infra --title "Make the OpenTofu state passwords" \
  --requirement "..." --why "..." --unblocks "IaC applies on main"
c human-ids          # every human task by its HUM-XXXX ID, to find the one Jim names
c human-ids --write  # give tasks written by hand their ID (ISS-005)
```

```bash
# Which branches to delete (7 days after their PR closed), from the live list
# all-retire-resources.yml writes. Prints the run summary; never
# deletes anything itself.
c retire-temporary --live live.json --json plan.json

# Which approved [[retired]] entries in standards/resources.toml are due and
# pass every guard (not claimed on main, replacement claimed, no production
# deploy in 7 days, no running container instance, no open human task naming
# them). Prints the run summary;
# never deletes anything itself.
c retire-approved --live live.json --claims claims.tsv --json approved.json

# Every project's user guide (DOC-005 to DOC-008) against the baseline in
# standards/user-docs.toml; run by `mise run //:audit`. Exit 1 on an error.
c user-docs
c user-docs --json

# DOC-013, DOC-014: fail on a plan outside a project's docs/plans/, or a
# standards plan not listed in standards/plans.toml; run by `mise run //:audit`.
c plans-check
c plans-check --json

# FAV-001, FAV-002: every project has a docs/favicon.toml in the jimhillr
# favicon system and its generated SVGs are up to date (PNG and ICO outputs
# exist); run by `mise run //:audit`. Exit 1 on any finding.
c favicons
c favicons --json

# Every project's isolation guide (ISO-001 to ISO-005): how it moves out
# and a migration guide per shared live resource its files use. These only
# warn; --strict exits 1 on any finding. A product identity finding
# (ISO-006 to ISO-009) always exits 1.
c isolation
c isolation --strict --json
# After moving lines of a product's own files to its docs/product.toml
# (ISO-006 to ISO-009, standards/docs/product-identity.md):
c isolation --update-identity sparkhill

# Claude memory is short-term (Jim, 2026-11-29): sort the memory files
# against main (harvest, pending, covered, kept), record which repo files
# cover one, and shrink the covered ones to a pointer. The memory-harvest skill runs it.
c memory check --dir <memory folder>            # --strict: exit 1 while one is overdue
c memory mark --dir <memory folder> --repo AGENTS.md,forge/docs/x.md a.md b.md
c memory mark --dir <memory folder> --keep "read every wake" c.md
c memory prune --dir <memory folder> --apply    # shrink covered ones to a pointer line
# HLT-001: the README's and repo-health.md's Repo health tables must match
# standards/repo-health.toml, which pane reads too; --write rewrites them.
c repo-health
c repo-health --write

# Unresolved merge conflict markers in any tracked file (STD-005); run by
# `mise run //:audit`. Exit 1 on any.
c conflict-markers

# PID-101, PID-102: no database keeps an email, a mail address or a phone
# number outside an open request or invitation, or finds people by one. Reads
# each database as all its migrations leave it, by column name, against
# standards/email-columns.toml (only shrinks). --json.
# Rules: standards/docs/account-ids.md.
c email-columns

# PQC-101 to PQC-106: the Rust Foundation's post-quantum dependency checks
# over every tracked Cargo.lock (rustls 0.23.48+, no `ring`, ureq 3.6.0+,
# openssl-sys 0.9.110+, native-tls). Warnings; --strict exits 1, --json.
# Rules: risk/docs/rust-post-quantum.md.
c pqc-deps
c pqc-deps --strict cookbook/Cargo.lock

# SEC-008, SEC-009: no deploy task (standards/tasks/*.toml, mise.toml) and
# no workflow step that holds a stored secret runs cargo, worker-build, dx,
# a non-deploy `mise run` or a `wrangler deploy` that would run [build]. Known
# steps are in standards/secret-builds.toml (only shrinks). --json.
# Rules: standards/docs/security.md#checks.
c secret-builds

# Prebuilt CI tools pinned by sha256 in forge/ci/tools.lock (forge decision
# 0006). key: the version key from the tool's source trees. build: static musl,
# reproducible. pin: record a build (refuses different bytes for one key).
# verify, fetch: run only the build pinned on origin/main; never compile.
c tools key chores
c tools build chores
c tools pin chores target/tools/chores-<key>-x86_64-unknown-linux-musl --built-by github:<run>
c tools fetch chores --store <url> --out bin/chores

# NAM-202, NAM-203, NAM-207, NAM-209: every fixed name in a wrangler.toml
# (Worker, Pages project, D1, R2, queue) is a jhr-<type>-<lifecycle>-<id>
# resource ID with a <project>/docs/resources/<id>.toml record, or is in
# standards/fixed-names.toml (only shrinks). resource-id new prints a fresh
# ID. --json. Rules: standards/docs/name-mutability.md.
c name-mutability
c resource-id new --type db --lifecycle p1

# SEC-010, SEC-011: every Rust project not in standards/effects/baseline.toml
# carries the effect list (standards/effects/clippy.toml) in its clippy.toml
# and declares each side effect with #[expect(clippy::disallowed_methods,
# reason = "...")]. --sync copies the list; --base lists the effect sites a
# branch adds (the PR Security summary labels it needs-human).
# Rules: standards/docs/security.md#checks.
c effects
c effects --sync
c effects --base origin/main --labels /tmp/labels

# LIC-001 to LIC-007: every crate and npm package in a tracked lockfile, and
# every vendored font, against standards/licenses.toml; says what we owe
# for what we ship. Crates need crates.io (cargo metadata), so the audit runs
# --offline, which checks only that each Cargo.lock matches its manifests, as
# staged, and the All Licenses workflow runs the rest.
# Rules: standards/docs/licenses.md.
c licenses
c licenses --offline              # npm, assets, config, and stale Cargo.lock files (the audit)
c licenses --base origin/main     # only what a branch changed, and what uses it by path
c licenses --summary              # Markdown table for a run summary
c licenses --notices cookbook     # third-party notices for one project

# FV-005, FV-006: prove every Kani harness in the crates each project's
# docs/verification.toml lists, 2 minutes each at most. Fails when one isn't
# proven, doesn't run, or sits in a crate nobody lists. `setup` installs the
# pinned Kani (about 5 minutes the first time).
# Rules: standards/docs/formal-verification.md.
c verify setup
c verify run
c verify run --summary /tmp/proofs.md   # also append the Markdown table

# BIG-001 to BIG-004: big files go in Git LFS (forge decision 0021). Fails
# an ordinary blob of 1 MiB or more not in forge/big-files.toml, a file
# .gitattributes sends to LFS that isn't a pointer, and with --base a change
# adding over 10 MiB of ordinary blobs. Rules: standards/docs/big-files.md.
c big-files
c big-files --base origin/main   # also BIG-003, the change's total

# In a site's release, after its build: add the files of the live build this
# one replaces, so an open tab still finds its parts, and list both in
# build-files.txt (deploy decision 0005, item 1). Blue Eel's release runs it.
c carry-files --dir ../blue_eel/dist/public --live https://blue-eel.jimhillr.com

# QUAL-404: fail on a tracked .sh file not in standards/shell-scripts.toml
# (scripts stay Rust-only; the list only shrinks), or a stale line there.
c shell-scripts

# SPL-001 to SPL-004: spell check the repo in American English with typos
# (pinned) and each project's docs/spelling.toml. Projects marked `pending`
# only warn; --all <project> lists their findings, --json.
# Rules: standards/docs/spelling.md.
c spelling
c spelling --all sparkhill

# Internationalization (design_system/docs/i18n.md). `check` (I18N-001 to
# I18N-008) and `strings` (I18N-010 to I18N-012) run in the audit for
# projects with a locales/ folder; --json on check, status and strings.
c i18n check
c i18n status                     # reviewed, draft, stale, missing per locale
c i18n pseudo bear_down           # write the en-XA and ar-XB pseudo-locales
c i18n strings sparkhill          # text literals left in rsx! and index.html
c i18n strings --write            # lower each docs/i18n.toml baseline

# Everyone who listens to the event hub, from each project's
# subscriptions/<name>.toml. --check (run by the audit) prints only the
# problems (EVT-001 to EVT-005). operate/docs/subscription-format.md has the
# format.
c subscriptions

# The system map (pane decision 0005): each project's docs/system.toml agrees
# with the deploy files, the planes, its to-dos and its links (SYS-001 to
# SYS-005), run by the audit. A project with no file passes.
# standards/docs/system-diagrams.md has the format.
c system-map check

# Every scheduled process (agent scheduled tasks, GitHub workflow crons,
# Cloudflare Worker crons, Dependabot) as one table, read from the repo: no
# hidden crons. --check (run by the audit) fails a task doc without valid
# front matter (SCH-001) or a file defining a schedule it can't read
# (SCH-004); --live compares a list_triggers export with the docs (SCH-002);
# --live-workers compares the crons Cloudflare runs (SCH-003).
# standards/docs/scheduled-tasks/README.md has the rules.
c schedules
c schedules --live triggers.json --live-workers workers.json

# Read a product's feedback through its agent read API (feedback decision
# 0001): asks for access, prints the approve link for the product's admin,
# waits up to 10 minutes, and writes the agent-safe answer to
# ~/.cache/jimhillr/feedback/<product>.json, never in the repo. Run it in the
# background and send the admin the link.
c feedback read --product blue-eel --since 2026-12-01 --reason "Weekly triage"

# Audit checks that run another project's CLI and mostly warn: EVL-* (evals
# check, once a project has requirements or evals, which exits 1 on a file
# that can't be read, EVL-009, or a broken rule, EVL-010) and THR-* (threat check,
# which exits 1 on a file that can't be read, THR-002, or an ID listed twice,
# THR-015; COST_PROJECTS or THREAT_PROJECTS picks the projects).
c evals-check
c threat-check --projects cookbook,pane

# Every project's royalty.toml (ROY-001, RTOML-*), with the royalty CLI.
# Exit 1 on a bad or missing file, 2 when the CLI doesn't build or run.
c royalty-check
```

```bash
# The weekly resource sweep's classifier: what `resources.sh sweep` listed
# as live, sorted against the claims and standards/resources.toml. Exit 1 on
# an orphan, an overdue keep or a retired resource still live.
c sweep --live live.json --claims claims.tsv --json report.json
```

```bash
# Merge requests on any forge (GitHub pull requests too), under the write
# budgets in standards/reviewers.toml ([budgets]: writes an hour and new MRs
# a day per account), with a full stop on any rate-limit answer. --repo is
# `gitlab`, `github`, <host>/<owner>/<name> or a clone URL; repeat it to act
# on both forges. Without --repo it uses the `origin` remote.
c forge mr create --repo gitlab --repo github --title "forge: ..." \
  --body-file body.md            # draft, Jim assigned; --ready, --label, --reviewer
c forge mr update 60 --repo gitlab --ready      # or --draft, --title, --body-file,
                                                # --add-label, --remove-label, --close
c forge mr comment 60 --repo gitlab --body-file note.md
c forge mr status --repo gitlab  # the current branch's MR; exit 1 unless checks passed
c forge budget --repo gitlab     # writes left this hour, MRs left today

# CI minutes and job times on both forges (yesterday back --days days, UTC):
# by workflow, job, trigger and week with p50/p90, checked against
# forge/ci-budgets.toml with --check (exit 1 when one is OVER). Reads only.
c forge minutes --days 7 --out jobs.jsonl      # both forges; --repo github for one
c forge minutes --from jobs.jsonl --days 7 --check --json
c forge minutes --trend <folder of daily --out files>   # minutes per day, per
                           # PR and per landing, and the jobs that use the most
c forge minutes --month    # GitLab this month, today included: used, left, and
                           # whether one more MR fits (exit 1 when none does)
```

`create` opens nothing when the branch already has an open MR; it prints
that one. Tokens come from `chores creds token <host>` when it exists, else
`GITLAB_MONOREPO_TOKEN` (gitlab.com) or `GH_TOKEN`/`GITHUB_TOKEN`
(github.com). The token goes to `curl` in a config on stdin, never in argv,
a file or a URL. The budget ledger is `~/.local/state/jimhillr/forge-budget.json`
(`JIMHILLR_FORGE_STATE` overrides it); a rate-limit answer stops writes to
that host until it resets (an hour if it doesn't say) and runs
`chores creds stop <host>` so secret management stops every session too. There is no
merge command: the gate is main's only writer (forge decision 0001).
# The code quality ratchet (QUAL-501, standards/docs/code-quality.md): clippy
# with the Rust strict profile in standards/quality/ (--all-targets), plus a
# finding per Rust file over 800 lines, counted per lint against each
# project's docs/quality.toml. Generated code (infra/src/tfschema/) is left out.
c quality --check --project cookbook      # exit 1 when a count rose, naming that lint's findings
c quality --check --project cookbook --base origin/main   # list only the risen lint's findings in changed files
c quality --update --project cookbook     # write the baseline; refuses a rise
c quality --update --project cookbook --accept-rise   # only for a toolchain or profile change
c quality --report                        # every project with Rust code: totals, worst lints and files
c quality --report --project cost --json  # every finding, for triage
```

`quality` runs `cargo metadata` and `cargo clippy` in each of the
project's cargo workspaces (so cargo may fetch crates), and passes a
project with no baseline yet, saying how to write one.

`new-human-task` starts the runbook from
`standards/docs/runbooks/TEMPLATE.md` (title and status filled in) unless
`--runbook` names one that exists; the agent still writes its sections.

| Command | Skill that calls it | Replaces |
| --- | --- | --- |
| `next-task` | `start-a-new-task` | Reading the issue list, `issues/README.md`, folder READMEs and issue files to apply the pick order |
| `pr-body`, `badges` | `open-pull-request` | Rebuilding the description shape, fixing PR-001 warnings after the fact, and Jim judging from the file list how closely to look |
| `gate` | none (the `Human review` workflow) | Judging by hand whether a PR's red or cost tags let anyone but a human approve or auto-merge it |
| `deploy-ref` | none (the `guard` job in Push Main CI/CD) | Trusting whoever runs a deploy by hand to pick a commit on main; #1095 and #1131 went live from PR branches |
| `ci-reuse` | none (the `plan` job of `mise-projects.yml`, on pull requests) | Running a project's checks again on every push of a pull request when nothing it depends on changed |
| `main-deploy` | none (the `decide` job in Push Main CI/CD) | Running the full `ci` again on main for every project a landed PR already checked, about 6,900 billed minutes a week |
| `deploy-envs` | none (the `plan` job of `mise-projects.yml`) | Every deploy job holding the one account-wide Cloudflare token (iam decision 0002) |
| `retire-temporary` | none (the `All Retire Resources` workflow) | Deciding by hand which branches are old enough to delete |
| `retire-approved` | none (the `All Retire Resources` workflow) | A person deleting each retired Pages project, Containers application or Worker in the dashboard by following a runbook |
| `user-docs` | `mise run //:audit` (any skill's hooks) | A bash check, and a reviewer noticing a project has no user guide |
| `plans-check` | `mise run //:audit` (any skill's hooks) | A reviewer noticing a plan in `standards/` that belongs to one project |
| `favicons` | `mise run //:audit` (any skill's hooks) | A new project shipping with no icon, or one that drifts from the shared look |
| `isolation` | `mise run //:audit` (any skill's hooks) | Someone remembering which projects share the Cloudflare account, Auth0 tenant or telemetry Worker |
| `personas` | `mise run //:audit` (any skill's hooks) | Nothing: a persona naming a flag, level or sample set the app doesn't declare would only fail when the app's Worker loads it |
| `i18n check`, `i18n strings` | `mise run //:audit` (any skill's hooks) | A translator or user finding a broken plural, a raw `{$name}` or an unreviewed translation in a shipped language, and nothing counting the text still hard-coded |
| `repo-health` | `mise run //:audit` (any skill's hooks) | Editing the README's badge table by hand and pane showing different checks |
| `sweep` | none (`resources.sh sweep` in All Security Scans) | Sorting a live inventory against the claims by hand, or a longer embedded script |
| `quality` | `open-pull-request` (the ratchet line of its checklist) | Counting clippy findings by hand, and nothing holding a project's quality from getting worse |
| `big-files` | `mise run //:audit` (any skill's hooks) | Nothing: a big blob reached main for good, and a 276 MB change (PR 1881) could not fit through the relay or the gate |
| `conflict-markers` | `mise run //:audit` (any skill's hooks) | Nothing: conflict markers merged into `main` (PRs 881 and 890) broke TOML parsing and docs until someone noticed |
| `email-columns` | `mise run //:audit` (any skill's hooks) | Reading every migration by hand, as decision 0056 had to on 2026-12-24 |
| `shell-scripts`, `evals-check`, `threat-check` | `mise run //:audit` (any skill's hooks) | `standards/scripts/evals-check.sh` and `threat-check.sh`, and a reviewer spotting a new `.sh` file |
| `royalty-check` | `mise run //:audit` (any skill's hooks) | `standards/scripts/royalty-check.sh`, which passed when the royalty CLI didn't build |
| `pqc-deps` | `mise run //:audit` (any skill's hooks) | The Rust Foundation's `cargo tree \| grep` one-liners, which need every crate downloaded and a person to run them |
| `secret-builds` | `mise run //:audit` (any skill's hooks) | Nothing: every Worker deploy compiled its dependencies with the Cloudflare token set until 2026-12-19 |
| `tools` | none yet (the tool store's publish job and read-only jobs, forge/docs/issues/ci-speed-phase-1-chores-tools.md) | Compiling every shared CLI on every run, or trusting a GitHub release alone |
| `name-mutability`, `resource-id` | `mise run //:audit` (any skill's hooks) | Nothing: a new D1 database or Pages project could tie a project name to a resource that can't be renamed |
| `effects` | `mise run //:audit` and the Security summary in PR CI | Nothing: a PR could add a call home, a file write or a read of a secret that only a reviewer reading every line would catch |
| `licenses` | `mise run //:audit` (`--offline`) and All Licenses (PR); our job runner checks `main` daily with the same rules (`license_rules/`) | Nothing: dependency licenses were never checked, and cargo-deny's license check failed on our own unlicensed crates |
| `verify` | none (the Weekly verification workflow) | Nothing: the proofs in `auth_sdk/authz` and `pay/core` ran only when someone remembered to |
| `creds` | none yet (sessions run `creds setup`) | Pasting tokens into remote URLs, where git printed one into a log on 2026-11-28, and one long-lived GitHub user for every write |
| `new-issue`, `new-human-task` | `write-issue` | Re-reading the issue and runbook formats, and an audit retry |
| `human-ids` | `human-issues-digest`, `write-issue` | Numbering human tasks by hand, where two PRs at once pick the same number |
| `forge mr`, `forge budget` | `open-pull-request` (once GitHub is back through Apps) | Built-in GitHub PR tools, hand-written `curl` calls to the GitLab API with the token in a remote URL, and counting writes by hand |
| `forge minutes` | none (now All CI Minutes) | Nothing: no one saw that CI bills about 28,500 minutes a week, mostly in one-minute jobs |

## Prebuilt binary

`tools-clis.yml` builds `chores` on main for each new version of this folder
or a library it is built from, records the binary's sha256 as an artifact of
that run and publishes the binary as the `chores-<key>` release. A job may
run it only through [the prebuilt-clis action](../.github/actions/prebuilt-clis/action.yml),
which refuses a binary whose sha256 that workflow didn't record on main, and
no job that can write main runs `chores` at all.
The gate lands in the merger Worker
([forge decision 0006 amendment](../forge/docs/decisions/0006-prebuilt-ci-tools.md)).

## Adding a command

Pick routine work from the plan's ranking, write the rule as a pure
function with tests that pin it to the examples in the standards, add a
subcommand in `src/main.rs`, and call it from a skill in the same PR. A
skill and its command must agree; fix both together.
