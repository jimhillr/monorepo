//! `chores`: deterministic commands for routine agent work, so agents spend
//! tokens only on novel work. See `chores/README.md` and the plan in
//! `chores/docs/plans/2026-11-baked-skills.md`.

#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

mod ask;
mod authz;
mod badges;
mod big_files;
mod carry_files;
mod ci_inputs;
mod ci_passes;
mod ci_reuse;
mod claims;
mod conflict_markers;
mod creds;
mod creds_session;
mod deploy_envs;
mod deploy_ref;
mod diagrams;
mod effects;
mod email_columns;
mod favicons;
mod feedback;
mod forge;
mod gate;
mod hazard;
mod hooks;
mod human_id;
mod i18n;
mod identity;
mod isolation;
mod issue_links;
mod issues;
mod licenses;
mod main_deploy;
mod memory;
mod mr_budget;
mod name_mutability;
mod new_issue;
mod next_task;
mod personas;
mod planes;
mod plans;
mod pqc_deps;
mod pr_body;
mod prebuilt;
mod priorities;
mod private_ready;
mod quality;
mod relay;
mod relay_lfs;
mod repo_health;
mod repo_root;
mod retire;
mod retire_approved;
mod royalty_check;
mod runs;
mod schedules;
mod screenshots;
mod secret_builds;
mod shell_scripts;
mod skills;
mod spelling;
mod subscriptions;
mod sweep;
mod system_map;
mod tools;
mod user_docs;
mod verify;
mod wrapped_checks;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "chores",
    about = "Deterministic commands for routine agent work"
)]
struct Cli {
    /// Repo root. Defaults to the nearest directory above the current one
    /// that holds AGENTS.md, issues/README.md and standards/docs/.
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Pick the next issue to work, in the start-a-new-task skill's order,
    /// and print it with its text and epic notes.
    NextTask {
        /// Only issues of these projects (`cookbook`, `cahokia/web`, or
        /// `repo` for the root issues/ folder). Comma separated or repeated.
        #[arg(long, value_delimiter = ',')]
        project: Vec<String>,
        /// Skip these projects or epics (`epic:<name>`), such as ones other
        /// threads are working. Comma separated or repeated.
        #[arg(long, value_delimiter = ',')]
        exclude: Vec<String>,
        /// Skip these issue files (paths from the repo root), such as ones
        /// an open PR already deletes.
        #[arg(long, value_delimiter = ',')]
        skip: Vec<String>,
        /// How many to pick, each from a different project or epic.
        #[arg(long, default_value_t = 1)]
        count: usize,
        /// How many to-dos of one project to finish in one PR, the pick
        /// included. A user hazard always goes alone.
        #[arg(long, default_value_t = 3)]
        batch: usize,
        /// Projects (or `epic:<name>`, `repo`) of the threads working now,
        /// one entry per thread, for the product share. Comma
        /// separated or repeated.
        #[arg(long, value_delimiter = ',')]
        working: Vec<String>,
        /// Also leave out what live claims hold (the claims branch, genai
        /// decision 0003): add each claimed project to --working, each claimed
        /// issue to --skip, and each project at its cap of 2 to --exclude.
        #[arg(long)]
        claims: bool,
        /// Days of `main` history to count merged PRs by plane (0 for none).
        #[arg(long, default_value_t = 7)]
        days: u32,
        /// Use the plain order, without preferring product issues when
        /// products are under half of recent work.
        #[arg(long)]
        no_balance: bool,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Forge credentials for agent sessions (forge decision 0005): git's
    /// credential helper, a token for API calls, and pushing a branch to
    /// both forges. Tokens are never printed except by `token`, to stdout.
    Creds {
        #[command(subcommand)]
        action: CredsAction,
    },
    /// Write a PR description (attribution lines, Attention, What changed,
    /// Why, Cost changes, Risk changes, Screenshots, Details, footer) and
    /// check it against PR-001. Exits 1, printing the warnings, when a
    /// section is missing or empty, an attention tag is unknown, a summary is
    /// over its word limit, a planning PR's Cost changes lacks its Now, 5x
    /// and 100x estimates, or a PR that changes UI files has no screenshots. With --check, checks an existing
    /// description instead.
    PrBody {
        /// Check this description file (`-` for stdin) instead of writing one.
        #[arg(long, conflicts_with_all = ["what", "why", "cost", "risk", "screenshots", "details"])]
        check: Option<PathBuf>,
        /// What changed, at most 50 words.
        #[arg(long, required_unless_present = "check")]
        what: Option<String>,
        /// Why it changed, and any tradeoffs, at most 50 words.
        #[arg(long, required_unless_present = "check")]
        why: Option<String>,
        /// Cost changes, under 25 words ("None." when nothing changes). A PR
        /// that adds or edits a plan or decision gives its cost Now, at 5x
        /// and at 100x the projects instead.
        #[arg(long, default_value = "None.")]
        cost: String,
        /// Risk changes, under 25 words ("None." when nothing changes).
        #[arg(long, default_value = "None.")]
        risk: String,
        /// The Screenshots section for a PR that changes what users see
        /// (`chores screenshots publish`), or "None." and why nothing
        /// visible changes.
        #[arg(long)]
        screenshots: Option<String>,
        /// Anything else: the issue it closes, testing, review notes, links.
        #[arg(long, required_unless_present = "check")]
        details: Option<String>,
        /// GitHub login for the claude-projects-attribution comment.
        #[arg(long)]
        login: Option<String>,
        /// Who asked for the work, for the "Requested by" line.
        #[arg(long)]
        requested_by: Option<String>,
        /// The project thread link for the "Requested by" line.
        #[arg(long)]
        thread_url: Option<String>,
        /// Closing lines, such as the session link the platform asks for.
        #[arg(long)]
        footer: Option<String>,
        /// The branch the PR merges into, for the attention tags.
        #[arg(long, default_value = "origin/main")]
        base: String,
        /// Leave out the Attention section and the plan cost check (only
        /// when git can't compare with the base; say so in the PR).
        #[arg(long)]
        no_badges: bool,
        /// Also write the description to this file.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Print the Attention section for the top of a PR description: whether
    /// a requirement changed (red for a must) and whether a threat or risk
    /// file changed, against the merge base with --base.
    Badges {
        /// The branch the PR merges into.
        #[arg(long, default_value = "origin/main")]
        base: String,
        /// Print JSON instead of the Markdown line.
        #[arg(long)]
        json: bool,
    },
    /// The gate job of the two-forge plan: squash a change onto main with
    /// exactly the fields of the coordinator's lease, so every runner makes
    /// the same SHA, and fast-forward each forge's main to it. Prints the
    /// report as JSON; exits 1 on a conflict or a diverged forge.
    /// The guard in front of a hand-run deploy: allow a ref on main, refuse
    /// any other unless it is an approved break-glass. Prints the record for
    /// the job summary; exits 1 when it refuses.
    DeployRef(deploy_ref::Args),
    /// The GitHub environment each project's deploy job runs in: its own
    /// `deploy-<project>` once its deploy token is active in
    /// infra/docs/secrets.toml, otherwise `production` (iam decision 0002).
    /// Prints a JSON object, project folder to environment.
    DeployEnvs(deploy_envs::Args),
    /// Put the files of the live build a deploy replaces into the new one, so
    /// an open tab still finds its parts (deploy decision 0005, item 1), and
    /// list both in build-files.txt for the next deploy and the page.
    CarryFiles(carry_files::Args),
    /// Stake a claim on a project on the `claims` data branch (genai decision
    /// 0003): claim, renew, release, list.
    Claims(claims::Args),
    /// Before and after screenshots for a PR that changes what users see:
    /// capture them with headless Chrome, publish them with the PR.
    Screenshots(screenshots::Args),
    /// Sealed grants in the repo (auth_sdk decision 0001): `check` for the
    /// audit (AUZ-001 to AUZ-008), `seal` a subject from stdin, `open` every
    /// grant for a deploy.
    Authz(authz::Args),
    /// Per-user flags and personas (auth_sdk decision 0007): PER-001 to
    /// PER-005 over every `*/authz/flags.toml` and `personas.toml`, and
    /// PER-006 (each persona has a `@persona:<key>` end-to-end test), in
    /// the audit. Exits 1 on any finding.
    Personas(personas::Args),
    /// Jim's work priorities from genai/priorities.toml (genai decision
    /// 0002): a table per half with each project's usage target, actual
    /// share, outstanding work and weeks to finish; `--check` for the audit.
    Priorities(priorities::Args),
    /// On a new push to a pull request: which affected projects skip their
    /// job because it passed on an earlier push with the same inputs.
    /// Prints the record for the job summary.
    CiReuse(ci_reuse::Args),
    /// After a push to main: deploy-only when it is one gate landing, and
    /// which deploying projects skip ci because their PR's checks passed on
    /// the same inputs. Prints the record for the job summary.
    MainDeploy(main_deploy::Args),
    /// The `human-review` label (PR-004): a PR with a red attention tag or a
    /// cost change, from its diff, its description or the `cost` label,
    /// passes only once a human (not an `-agt` account, the reviewer account
    /// or a bot) has approved its head commit.
    /// Prints "pass: ..." or "hold: ..."; exits 1 while it holds.
    Gate {
        /// The branch the PR merges into, for the diff's tags.
        #[arg(long, default_value = "origin/main")]
        base: String,
        /// The PR description, as a file.
        #[arg(long)]
        body: Option<PathBuf>,
        /// The PR's labels, comma separated.
        #[arg(long, default_value = "", value_delimiter = ',')]
        labels: Vec<String>,
        /// The PR author's login.
        #[arg(long)]
        author: String,
        /// The PR author's repo role (`author_association`, such as OWNER
        /// or COLLABORATOR); only a collaborator's own PR passes.
        #[arg(long, default_value = "NONE")]
        author_association: String,
        /// The PR's head commit.
        #[arg(long)]
        head: String,
        /// The PR's reviews as JSON, from `GET /repos/{repo}/pulls/{n}/reviews`.
        #[arg(long)]
        reviews: Option<PathBuf>,
        /// Also write the verdict as JSON to this file.
        #[arg(long)]
        json: Option<PathBuf>,
    },
    /// Which branches to delete ("Temporary resources" in
    /// standards/docs/resources.md): those whose PR closed more than 7 days
    /// ago. Reads the live list the `all-retire-resources.yml` workflow
    /// writes, prints the run summary and never deletes anything itself.
    RetireTemporary {
        /// The live list as JSON: `default_branch`, `branches` and `pulls`.
        #[arg(long)]
        live: PathBuf,
        /// Also write the plan as JSON to this file.
        #[arg(long)]
        json: Option<PathBuf>,
        /// Today's date, YYYY-MM-DD. Defaults to today (UTC).
        #[arg(long)]
        today: Option<String>,
    },
    /// Check that every plan is in a top-level project's docs/plans/
    /// (DOC-013 and DOC-014, "Plans and decisions" in standards/docs/documentation.md). Exits 1 on
    /// any error. Run by `mise run //:audit`.
    PlansCheck {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Check Markdown Mermaid diagrams and doc SVGs against standards/docs/diagrams.md
    /// (DIA-102, DIA-103, DIA-201, DIA-202, DIA-205, DIA-301, DIA-302). Run by `mise run //:audit`.
    Diagrams {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
        /// Write current findings to standards/diagrams-baseline.toml.
        #[arg(long)]
        write_baseline: bool,
    },
    /// Check deployed app code for public-GitHub dependencies (PRV-001, PRV-002)
    /// that break when the repo goes private (forge Phase 6). Run by `mise run //:audit`.
    PrivateReady {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
        /// Write current findings to standards/private-ready-baseline.toml.
        #[arg(long)]
        write_baseline: bool,
    },
    /// Which `[[retired]]` entries in standards/resources.toml are due for
    /// deletion and pass every guard (not claimed on `main`, no production
    /// deploy in 7 days, no open human task naming them). Reads the live
    /// list the `all-retire-resources.yml` workflow writes, prints the run
    /// summary and never deletes anything itself.
    RetireApproved {
        /// The live list as JSON: `pages_listed` and `pages` (name,
        /// deployments), `containers_listed` and `containers` (id, name,
        /// live_instances).
        #[arg(long)]
        live: PathBuf,
        /// The claims, `kind<TAB>name` per line, from `resources.sh claims`.
        #[arg(long)]
        claims: PathBuf,
        /// Also write the plan as JSON to this file.
        #[arg(long)]
        json: Option<PathBuf>,
        /// Today's date, YYYY-MM-DD. Defaults to today (UTC).
        #[arg(long)]
        today: Option<String>,
    },
    /// Check every project's user guide, <project>/docs/user/README.md
    /// (DOC-005 to DOC-008, "User docs" in standards/docs/documentation.md),
    /// against the baseline in standards/user-docs.toml. Exits 1 on any
    /// error. Run by `mise run //:audit`.
    UserDocs {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Check every project's isolation guide, <project>/docs/isolation.md
    /// (ISO-001 to ISO-005, standards/docs/project-isolation.md): how it moves out
    /// and a migration guide for each shared live resource its files use.
    /// Also that a product's host and addresses are written only in its
    /// docs/product.toml (ISO-006 to ISO-009, standards/docs/product-identity.md).
    /// The guide findings only warn unless --strict; the product ones fail.
    /// Run by `mise run //:audit`.
    Isolation {
        /// Exit 1 on any finding, not only a product identity one.
        #[arg(long)]
        strict: bool,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
        /// Lower this project's docs/identity-baseline.toml to what its files
        /// still write out, instead of checking.
        #[arg(long, value_name = "PROJECT")]
        update_identity: Option<String>,
    },
    /// The code quality ratchet (QUAL-501): run clippy with the Rust strict
    /// profile in standards/quality/ and the 800-line file check, and
    /// compare the counts per lint with each project's docs/quality.toml.
    /// --check exits 1 when a count rose; --update writes the baseline;
    /// --report lists every project's totals and worst lints and files.
    #[command(group(clap::ArgGroup::new("mode").required(true).args(["check", "update", "report"])))]
    Quality {
        /// Fail when any project's findings rose above its baseline.
        #[arg(long)]
        check: bool,
        /// Write each project's baseline (refuses a rise).
        #[arg(long)]
        update: bool,
        /// Print each project's totals, worst lints and worst files.
        #[arg(long)]
        report: bool,
        /// Project folders (`cookbook`, `pane`). Comma separated or
        /// repeated. Defaults to every top-level folder with Rust code.
        #[arg(long, value_delimiter = ',')]
        project: Vec<String>,
        /// With --update, let a count rise: only for a toolchain or profile
        /// change, said in the PR.
        #[arg(long, requires = "update")]
        accept_rise: bool,
        /// With --update, the baseline's date, YYYY-MM-DD. Defaults to today (UTC).
        #[arg(long, requires = "update")]
        date: Option<String>,
        /// With --check, the branch the change merges into: a risen lint
        /// lists only its findings in files changed since the merge base.
        #[arg(long, requires = "check")]
        base: Option<String>,
        /// With --report, print every finding as JSON instead.
        #[arg(long, requires = "report")]
        json: bool,
    },
    /// The weekly resource sweep: sort what `resources.sh sweep` listed as
    /// live into claimed, kept, retired, temporary or orphan against the
    /// claims and standards/resources.toml, add the infra-as-code findings
    /// (unmanaged and drift), and print the report. Exits 1 on an orphan, a
    /// keep past its review date, a retired resource still live after
    /// `delete_after`, or an infra-as-code finding for a kind in `[iac] managed`
    /// (standards/docs/resources.md).
    Sweep {
        /// The live resources as JSON, from `resources.sh sweep`.
        #[arg(long)]
        live: PathBuf,
        /// The claims, `kind<TAB>name` per line, from `resources.sh claims`.
        #[arg(long)]
        claims: PathBuf,
        /// The date to judge review and delete_after dates by, YYYY-MM-DD.
        /// Defaults to today (UTC).
        #[arg(long)]
        today: Option<String>,
        /// Also write the report as JSON to this file.
        #[arg(long)]
        json: Option<PathBuf>,
    },
    /// Check every project has a favicon in the jimhillr favicon system
    /// (FAV-001, FAV-002, design_system/docs/favicons.md): a
    /// docs/favicon.toml and up-to-date generated SVGs. Exits 1 on any
    /// finding. Run by `mise run //:audit`.
    Favicons {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Check that no tracked file holds an unresolved merge conflict marker
    /// (STD-005). Exits 1 on any. Run by `mise run //:audit`.
    ConflictMarkers {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// The evals check (EVL-*, standards/docs/evals.md): run the evals
    /// project's `evals check` once any project has requirements or an
    /// evals.toml. Exits 1 when it finds an error, such as a file that
    /// can't be read (EVL-009); the rest are warnings.
    /// Run by `mise run //:audit`.
    EvalsCheck,
    /// The royalty check (ROY-001, RTOML-*, standards/docs/configuration.md):
    /// every project has a royalty.toml, and the royalty project's `royalty
    /// check` accepts it. Exits 1 on an error in a file, and 2 when the
    /// royalty CLI doesn't build or run. Run by `mise run //:audit`.
    RoyaltyCheck,
    /// Check the day's new-MR budget before opening a GitLab merge request:
    /// counts today's (UTC) agent MRs on GitLab against `[budgets]
    /// gitlab_prs_per_day` in standards/reviewers.toml. Exits 1 at the limit.
    MrBudget {
        /// Jim lifted the limit: a link to his message. Lets one more
        /// through and prints the link.
        #[arg(long)]
        lift: Option<String>,
    },
    /// The threat check (THR-*, standards/docs/security.md): run the risk
    /// project's `risk check` with these arguments (such as `--projects
    /// a,b`); without any, THREAT_PROJECTS or else COST_PROJECTS becomes
    /// `--projects` when set. Warnings, except that a file that can't be
    /// read (THR-002) or an ID listed twice (THR-015) exits 1. Run by
    /// `mise run //:audit`.
    ThreatCheck {
        /// Arguments for `risk check`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// PQC-101 to PQC-106: the Rust Foundation's post-quantum dependency
    /// checks (rustls 0.23.48+, no `ring`, ureq 3.6.0+, openssl-sys 0.9.110+,
    /// native-tls) over every tracked Cargo.lock. Warnings only; see
    /// risk/docs/rust-post-quantum.md. Run by `mise run //:audit`.
    PqcDeps(pqc_deps::Args),
    /// SEC-008 and SEC-009: no deploy task or workflow step builds while
    /// it holds a secret (risk/docs/plans/2026-12-side-effect-guards.md,
    /// layer 3). Known steps are in standards/secret-builds.toml, which
    /// only shrinks. Run by `mise run //:audit`.
    SecretBuilds(secret_builds::Args),
    /// NAM-202, NAM-203, NAM-207 and NAM-209: every name can change
    /// (standards/docs/name-mutability.md). Fails a fixed name in a
    /// wrangler.toml (Worker, Pages project, D1, R2, queue) that is not a
    /// `jhr-<type>-<lifecycle>-<id>` resource ID with a record, unless it is
    /// in standards/fixed-names.toml, which only shrinks. Run by `mise run
    /// //:audit`.
    NameMutability(name_mutability::Args),
    /// Resource IDs for names a vendor won't change
    /// (standards/docs/name-mutability.md): `new` prints a fresh one.
    ResourceId(name_mutability::IdArgs),
    /// The shared CI tools pinned by sha256 in forge/ci/tools.lock (forge
    /// decision 0006 points 2 and 5 to 7): `key`, `build`, `pin`, `verify`
    /// and `fetch`. A job runs a tool only when it is the build pinned on
    /// main, and never falls back to compiling.
    Tools(tools::Args),
    /// SEC-010 and SEC-011: every side effect in our Rust code is declared
    /// (risk/docs/plans/2026-12-side-effect-guards.md, layer 1). Checks that
    /// each project carries standards/effects/clippy.toml and declares effects
    /// with `#[expect]`; `--sync` copies the list, `--base` lists the effect
    /// sites a branch adds for the Security summary. Run by `mise run //:audit`.
    Effects(effects::Args),
    /// LIC-001 to LIC-007: the license audit (standards/docs/licenses.md).
    /// Every crate and npm package in a tracked lockfile, and every vendored
    /// asset, carries a license standards/licenses.toml allows; prints what
    /// we owe for what we ship. `--offline` (the audit) checks only that
    /// Cargo lockfiles are up to date; the All Licenses workflow runs it all.
    Licenses(licenses::Args),
    /// FV-005 and FV-006: the Kani proofs over risk-critical code
    /// (standards/docs/formal-verification.md). `setup` installs the pinned
    /// Kani, `run` proves every harness. Run by the Weekly verification
    /// workflow.
    #[command(subcommand)]
    Verify(verify::Command),
    /// SPL-001 to SPL-004: spell check the repo in American English with
    /// typos and each project's docs/spelling.toml (standards/docs/spelling.md).
    /// Run by `mise run //:audit`.
    Spelling(spelling::Args),
    /// Internationalization (`design_system` decision 0002): `check` (I18N-001
    /// to I18N-008) and `strings` (I18N-010 to I18N-012) run in the audit;
    /// `status` and `pseudo` are tools. See `design_system/docs/i18n.md`.
    I18n(i18n::Args),
    /// HLT-001: check that the "Repo health" tables in README.md and
    /// standards/docs/repo-health.md match standards/repo-health.toml, the
    /// one source pane reads too. Exits 1 when one differs. Run by
    /// `mise run //:audit`.
    RepoHealth {
        /// Rewrite the tables instead of checking them.
        #[arg(long)]
        write: bool,
    },
    /// BIG-001 to BIG-004: big files go in Git LFS (forge decision 0021,
    /// standards/docs/big-files.md). Fails a tracked ordinary blob of 1 MiB
    /// or more not listed in forge/big-files.toml, a file `.gitattributes`
    /// sends to LFS that isn't a pointer, and with --base a change adding
    /// over 10 MiB of ordinary blobs. Run by `mise run //:audit` and so by
    /// the git hooks and CI on both forges.
    BigFiles {
        /// The PR base (for example origin/main); empty means none.
        #[arg(long)]
        base: Option<String>,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// PID-101, PID-102: no database keeps an email, a mail address or a phone
    /// number outside an open request or invitation, or finds people by one
    /// (standards/docs/account-ids.md). Reads every migration and the `CREATE
    /// TABLE`s in Rust against standards/email-columns.toml, by column name: an
    /// email inside a JSON or note column isn't seen. Run by `mise run
    /// //:audit`.
    EmailColumns(email_columns::Args),
    /// QUAL-404: fail on a tracked .sh file not listed in
    /// standards/shell-scripts.toml, or a listed one that is gone. Scripts
    /// stay Rust-only; the list only shrinks. Run by `mise run //:audit`.
    ShellScripts {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// QUAL-408: fail on a tracked .py file not listed in
    /// standards/python-files.toml, or a listed one that is gone. Everything
    /// is Rust (Jim, 2026-11-29); the list only shrinks. Run by `mise run
    /// //:audit`.
    PythonFiles {
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// The inventory of every scheduled process (agent scheduled tasks,
    /// GitHub workflow crons, Cloudflare Worker crons), read from the repo:
    /// no hidden crons (Jim, 2026-12-01). Exits 1 on a SCH-001 problem in
    /// a task doc, or with --live on a SCH-002 mismatch.
    Schedules {
        /// Only check the task docs, printing problems but no table.
        #[arg(long)]
        check: bool,
        /// Compare with this export of the agent vendor's scheduled tasks
        /// (the JSON of a `list_triggers` call; `-` for stdin).
        #[arg(long)]
        live: Option<PathBuf>,
        /// Compare with this export of the crons Cloudflare runs: a JSON
        /// array of {"id": <Worker script>, "crons": [...]} (`-` for stdin).
        #[arg(long)]
        live_workers: Option<PathBuf>,
        /// Print JSON instead of a Markdown table.
        #[arg(long)]
        json: bool,
        /// Print every `<project>/jobs/*.toml` as a JSON array matching
        /// `operate_job_engine::scheduler::JobDef`.
        #[arg(long)]
        jobs_json: bool,
        /// POST every `<project>/jobs/*.toml` to `<URL>/v1/jobs/sync`.
        #[arg(long)]
        sync_jobs: Option<String>,
    },
    /// The system map: `check` holds each project's docs/system.toml to the
    /// deploy files, the planes, its to-dos and its links (SYS-001 to
    /// SYS-005, standards/docs/system-diagrams.md). Run by `mise run
    /// //:audit`.
    SystemMap(system_map::Args),
    /// Everyone who listens to the event hub, read from each project's
    /// `subscriptions/<name>.toml`. Exits 1 on an EVT-001 to EVT-005
    /// problem (operate/docs/subscription-format.md).
    Subscriptions {
        /// Only check the files, printing problems but no table.
        #[arg(long)]
        check: bool,
    },
    /// Claude memory is short-term (Jim, 2026-11-29): sort the memory files
    /// in --dir against the repo (harvest, pending, covered, kept), mark
    /// which repo files cover one, and prune the covered ones. The
    /// `memory-harvest` skill runs it once a day.
    Memory {
        #[command(subcommand)]
        action: MemoryAction,
    },
    /// Write an agent issue file, <folder>/issues/<slug>.md, tagged
    /// agent-generated and dated today.
    NewIssue {
        /// The project or sub-project folder that owns the work (`cookbook`,
        /// `cahokia/web`). The root issues/ folder is refused (ISS-006).
        #[arg(long)]
        folder: String,
        /// Kebab-case file name without .md.
        #[arg(long)]
        slug: String,
        #[arg(long, default_value = "todo", value_parser = ["todo", "fix"])]
        kind: String,
        /// `user-hazard` can harm someone who uses a live product today and
        /// is picked first; `polish` is work nobody would miss for a month,
        /// picked last.
        #[arg(long, default_value = "backlog", value_parser = issues::PRIORITIES)]
        priority: String,
        /// `Epic` or `Epic / Phase N: name`.
        #[arg(long)]
        epic: Option<String>,
        /// Orders the issues of one epic; use steps of 10.
        #[arg(long)]
        order: Option<u64>,
        /// Open issue files that must close first, by path from the repo
        /// root. Comma separated or repeated.
        #[arg(long, value_delimiter = ',')]
        blocked_by: Vec<String>,
        /// Issue files of the planned migration that will make this one
        /// unnecessary: work the migration instead.
        #[arg(long, value_delimiter = ',')]
        replaced_by: Vec<String>,
        /// Why nobody can be harmed today, for a fix whose text names a
        /// hazard to users (ISS-008).
        #[arg(long)]
        not_live: Option<String>,
        /// Tag it agent-ignore as well, so agents leave it alone.
        #[arg(long)]
        ignore: bool,
        /// The issue's text: what to do and why, with links.
        #[arg(long)]
        text: String,
        /// The `added` date, YYYY-MM-DD. Defaults to today (UTC).
        #[arg(long)]
        date: Option<String>,
    },
    /// Open, update, comment on and read MRs on GitHub and GitLab, under
    /// the write budgets (forge plan 2026-11-machine-identities.md).
    Forge {
        #[command(subcommand)]
        command: forge::Command,
    },
    /// Read a product's feedback through its agent read API, with an hour of
    /// access its admin approves (feedback decision 0001).
    Feedback(feedback::Args),
    /// Unified check runner for lefthook (`pre-commit`, `pre-push`) and CI (`ci`)
    /// so local hooks and every forge run the exact same checks from one binary.
    Hooks(hooks::Args),
    /// Validate `.agents/skills/*/SKILL.md` against the Agent Skills spec and
    /// check that `.claude/skills` points to `../.agents/skills`.
    Skills,
    /// Write a task only a person can do, issues/human/<slug>.md, with the
    /// three sections the audit needs, and start its runbook from
    /// standards/docs/runbooks/TEMPLATE.md unless --runbook names one that
    /// exists.
    NewHumanTask {
        /// Kebab-case file name without .md.
        #[arg(long)]
        slug: String,
        /// The top-level project it is for, so pane shows it with that
        /// project. Leave it out for a task about the whole repo.
        #[arg(long)]
        project: Option<String>,
        /// The runbook's title and link text, in plain words.
        #[arg(long)]
        title: String,
        /// What to do, where, and what it unblocks.
        #[arg(long)]
        requirement: String,
        /// Why no workflow or agent can do it.
        #[arg(long)]
        why: String,
        /// What it unblocks, for the front matter.
        #[arg(long)]
        unblocks: Option<String>,
        /// The runbook's file name without .md. Defaults to the slug.
        #[arg(long)]
        runbook: Option<String>,
        /// The `added` date, YYYY-MM-DD. Defaults to today (UTC).
        #[arg(long)]
        date: Option<String>,
    },
    /// List every human task with its ID (`HUM-7K3Q issues/human/x.md`), to
    /// find the task Jim names. --write gives each task without an ID one.
    HumanIds {
        /// Add the missing IDs to the task files.
        #[arg(long)]
        write: bool,
    },
}

#[derive(Subcommand)]
enum MemoryAction {
    /// List every memory: to harvest (overdue once last changed before
    /// today), pending (its repo files aren't on --rev yet), covered (prune
    /// it) or kept. With --strict, exits 1 while any is overdue.
    Check {
        /// The memory folder.
        #[arg(long)]
        dir: PathBuf,
        /// The revision whose files count as in the repo.
        #[arg(long, default_value = "origin/main")]
        rev: String,
        /// Today's date, YYYY-MM-DD. Defaults to today (UTC).
        #[arg(long)]
        today: Option<String>,
        /// Exit 1 while a memory is overdue for harvest.
        #[arg(long)]
        strict: bool,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// Record in each memory file which repo files hold it (`--repo`), or
    /// that it stays in memory (`--keep <reason>`), or neither (`--clear`).
    Mark {
        /// The memory folder.
        #[arg(long)]
        dir: PathBuf,
        /// Repo paths, comma separated, `#anchor` allowed.
        #[arg(long, conflicts_with_all = ["keep", "clear"])]
        repo: Option<String>,
        /// Why it stays in memory.
        #[arg(long, conflicts_with = "clear")]
        keep: Option<String>,
        /// Remove both fields.
        #[arg(long)]
        clear: bool,
        /// Memory file names.
        #[arg(required = true)]
        files: Vec<String>,
    },
    /// Shrink each covered memory to its front matter and a pointer line
    /// (or delete it with --delete). A dry run unless --apply.
    Prune {
        /// The memory folder.
        #[arg(long)]
        dir: PathBuf,
        #[arg(long, default_value = "origin/main")]
        rev: String,
        /// Change them; without it, only list them.
        #[arg(long)]
        apply: bool,
        /// Delete the files instead. A delete made in a cloud session comes
        /// back on the next memory sync, so use it only where deletes reach
        /// the memory store.
        #[arg(long)]
        delete: bool,
    },
}

fn run_memory(root: &Path, action: MemoryAction) -> Result<ExitCode> {
    match action {
        MemoryAction::Check {
            dir,
            rev,
            today,
            strict,
            json,
        } => {
            let today = today.unwrap_or_else(new_issue::today);
            let report = memory::check(root, &dir, &rev, &today)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", memory::render(&report));
            }
            if strict && report.overdue() > 0 {
                return Ok(ExitCode::FAILURE);
            }
        }
        MemoryAction::Mark {
            dir,
            repo,
            keep,
            clear,
            files,
        } => {
            memory::mark(&dir, &files, repo.as_deref(), keep.as_deref(), clear)?;
            println!("marked {} memory file(s)", files.len());
        }
        MemoryAction::Prune {
            dir,
            rev,
            apply,
            delete,
        } => {
            let report = memory::check(root, &dir, &rev, &new_issue::today())?;
            let files = memory::prune(&dir, &report, apply, delete)?;
            let verb = match (apply, delete) {
                (true, true) => "deleted",
                (false, true) => "would delete",
                (true, false) => "shrank to a pointer",
                (false, false) => "would shrink to a pointer",
            };
            for f in &files {
                println!("{verb}: {f}");
            }
            println!("memory prune: {verb}: {} covered file(s)", files.len());
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[derive(Subcommand)]
enum CredsAction {
    /// git credential helper: answer a request on stdin.
    Get,
    /// git credential helper: nothing to store, tokens are minted.
    Store,
    /// git credential helper: drop the cached token for the host.
    Erase,
    /// Print a token for the host (github.com or gitlab.com) on stdout for
    /// an API call. Exits 1 when there is none.
    Token { host: String },
    /// After a rate-limit answer: stop minting for the host for an hour.
    Stop {
        host: String,
        #[arg(long, default_value = "rate limit")]
        reason: String,
    },
    /// Make git use `chores creds` for both forges and add the github and
    /// gitlab remotes.
    Setup,
    /// Start a browser-approved secrets session (24h access token, 5-day max
    /// refresh) for environments without a static JIMHILLR_AGENT_KEY.
    Login {
        /// Label shown on the secret management approval and sessions pages.
        #[arg(long)]
        label: Option<String>,
        /// Seconds to wait for browser approval before timing out.
        #[arg(long, default_value_t = 600)]
        timeout: u64,
    },
    /// Push the current (or named) claude/* branch through the relay (in secret management until forge decision 0015 moves it),
    /// which sends it to the forge it picked for the branch (forge decision
    /// 0014). There is no direct push: a minted GitHub token only reads
    /// (`session_token_request` in secrets/service).
    Push { branch: Option<String> },
    /// Delete a claude/* branch through the relay. Never main.
    Delete { branch: String },
    /// Read CI runs on main through the relay (read only): the latest runs,
    /// one run's jobs and failed steps (`--run`), the tail of its failed
    /// jobs' logs (`--run <id> --log`), or what its infra plans change, in
    /// names only (`--run <id> --plan`).
    Runs {
        #[arg(long)]
        run: Option<u64>,
        #[arg(long, requires = "run")]
        log: bool,
        #[arg(long, requires = "run", conflicts_with = "log")]
        plan: bool,
        #[arg(long, requires = "log")]
        lines: Option<u32>,
        /// `main` (the default) or a `claude/*` branch.
        #[arg(long, conflicts_with = "run")]
        branch: Option<String>,
        #[arg(long, conflicts_with = "run")]
        workflow: Option<String>,
        #[arg(long, conflicts_with = "run")]
        limit: Option<u32>,
        #[arg(long, conflicts_with = "run")]
        failed: bool,
    },
    /// Read, edit or comment on a branch's change through the relay.
    Change {
        #[command(subcommand)]
        action: relay::ChangeAction,
    },
    /// Open a draft change (PR or MR) for the current (or named) branch
    /// through the relay, on the forge the branch was pushed to; prints its
    /// URL. With one already open, prints that one.
    Pr {
        #[arg(long)]
        branch: Option<String>,
        /// Open it ready for review instead of as a draft.
        #[arg(long)]
        ready: bool,
        #[arg(long)]
        title: String,
        /// The description, from a file (`chores pr-body --out`).
        #[arg(long)]
        body_file: PathBuf,
    },
}

fn run_creds(action: CredsAction, root: Option<PathBuf>) -> Result<ExitCode> {
    let root = || -> Result<PathBuf> {
        match &root {
            Some(r) => Ok(r.clone()),
            None => repo_root::find(&std::env::current_dir()?),
        }
    };
    match action {
        CredsAction::Get => creds::helper("get")?,
        CredsAction::Store => creds::helper("store")?,
        CredsAction::Erase => creds::helper("erase")?,
        CredsAction::Token { host } => match creds::token(&host) {
            Ok(t) => println!("{t}"),
            Err(e) => {
                eprintln!("chores: {e:#}");
                return Ok(ExitCode::FAILURE);
            }
        },
        CredsAction::Stop { host, reason } => creds::stop(&host, &reason)?,
        CredsAction::Setup => creds::setup(&root()?)?,
        CredsAction::Login { label, timeout } => {
            creds_session::login(label.as_deref(), timeout)?;
        }
        CredsAction::Delete { branch } => {
            if !relay::delete(&root()?, &branch)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        CredsAction::Push { branch } => {
            let named = branch.is_some();
            let b = match branch {
                Some(b) => b,
                None => creds::current_branch(&root()?)?,
            };
            if !relay::push(&root()?, &b, named)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        CredsAction::Change { action } => return relay::run(action),
        CredsAction::Runs {
            run,
            log,
            plan,
            lines,
            branch,
            workflow,
            limit,
            failed,
        } => runs::run(&runs::Ask {
            run,
            log,
            plan,
            lines,
            branch,
            workflow,
            limit,
            failed,
        })?,
        CredsAction::Pr {
            branch,
            ready,
            title,
            body_file,
        } => {
            let branch = match branch {
                Some(b) => b,
                None => creds::current_branch(&root()?)?,
            };
            let body = std::fs::read_to_string(&body_file)
                .with_context(|| format!("reading {}", body_file.display()))?;
            let url = relay::open(&branch, &title, &body, ready)?;
            println!("{url}");
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("chores: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode> {
    let cli = Cli::parse();
    // Credentials run as git's helper, often before or outside a clone, so
    // they don't need the repo root.
    if let Command::Creds { action } = cli.command {
        return run_creds(action, cli.root);
    }
    let root = match cli.root {
        Some(r) => r,
        None => repo_root::find(&std::env::current_dir()?)?,
    };
    match cli.command {
        Command::Creds { action } => return run_creds(action, Some(root)),
        Command::Memory { action } => return run_memory(&root, action),
        Command::NextTask {
            project,
            exclude,
            skip,
            count,
            batch,
            claims,
            working,
            days,
            no_balance,
            json,
        } => {
            let (mut exclude, mut skip, mut working) = (exclude, skip, working);
            if claims {
                let f = claims::live_filters(&root)?;
                working.extend(f.working);
                skip.extend(f.skip);
                exclude.extend(f.exclude);
            }
            let options = next_task::Options {
                projects: project,
                exclude,
                skip,
                count,
                batch,
                working,
                days,
                no_balance,
            };
            let outcome = next_task::run(&root, &options)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&outcome)?);
            } else {
                print!("{}", next_task::render(&outcome));
            }
        }
        Command::PrBody {
            check,
            what,
            why,
            cost,
            risk,
            screenshots,
            details,
            login,
            requested_by,
            thread_url,
            footer,
            base,
            no_badges,
            out,
        } => {
            // The diff gives the tags and the plans that need scaled cost
            // estimates. A check without git to compare with skips the plans.
            let diff = if no_badges {
                None
            } else if check.is_some() {
                badges::for_repo(&root, &base)
                    .inspect_err(|e| {
                        eprintln!("note: not checking plan cost estimates: {e:#}");
                    })
                    .ok()
            } else {
                Some(badges::for_repo(&root, &base)?)
            };
            let body = match check {
                Some(path) => read_input(&path)?,
                None => pr_body::render(&pr_body::Parts {
                    login,
                    requested_by,
                    thread_url,
                    attention: diff.as_ref().map(badges::render),
                    what: what.unwrap_or_default(),
                    why: why.unwrap_or_default(),
                    cost,
                    risk,
                    screenshots,
                    details: details.unwrap_or_default(),
                    footer,
                }),
            };
            let diff = diff.unwrap_or_default();
            let (counts, warnings) = pr_body::check(&body, &diff.plans, &diff.ui);
            if let Some(out) = out {
                std::fs::write(&out, &body)?;
            }
            if warnings.is_empty() {
                print!("{body}");
                eprintln!("{}", pr_body::ok_line(&counts));
            } else {
                for w in &warnings {
                    eprintln!("warning[PR-001] {w}");
                }
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Badges { base, json } => {
            let attention = badges::for_repo(&root, &base)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&attention)?);
            } else {
                println!("{}", badges::render(&attention));
            }
        }
        Command::Gate {
            base,
            body,
            labels,
            author,
            author_association,
            head,
            reviews,
            json,
        } => {
            let args = gate::Args {
                base,
                body,
                labels,
                author,
                author_association,
                head,
                reviews,
                json,
            };
            if !gate::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Feedback(args) => feedback::run(&root, &args)?,
        Command::Claims(args) => claims::run(&root, &args)?,
        Command::Screenshots(args) => screenshots::run(&root, &args)?,
        Command::Authz(args) => {
            if !authz::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Personas(args) => {
            if !personas::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::SystemMap(args) => {
            if !system_map::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Priorities(args) => priorities::run(&root, &args)?,
        Command::DeployRef(args) => {
            if !deploy_ref::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::DeployEnvs(args) => deploy_envs::run(&root, &args)?,
        Command::CarryFiles(args) => carry_files::run(&args)?,
        Command::CiReuse(args) => ci_reuse::run(&root, &args)?,
        Command::MainDeploy(args) => main_deploy::run(&root, &args)?,
        Command::RetireTemporary { live, json, today } => {
            let plan = retire::run(&live, today.as_deref(), json.as_deref())?;
            print!("{}", retire::render(&plan));
        }
        Command::PlansCheck { json } => {
            let findings = plans::check(&root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&findings)?);
            } else {
                print!("{}", plans::render(&findings));
            }
            if !findings.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Diagrams {
            json,
            write_baseline,
        } => {
            if write_baseline {
                let toml = diagrams::generate_baseline_toml(&root)?;
                std::fs::write(root.join("standards/diagrams-baseline.toml"), toml)?;
                println!("wrote standards/diagrams-baseline.toml");
            } else {
                let report = diagrams::check(&root)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    print!("{}", diagrams::render(&report));
                }
                if !report.errors.is_empty() {
                    return Ok(ExitCode::FAILURE);
                }
            }
        }
        Command::PrivateReady {
            json,
            write_baseline,
        } => {
            if write_baseline {
                let toml = private_ready::generate_baseline_toml(&root)?;
                std::fs::write(root.join("standards/private-ready-baseline.toml"), toml)?;
                println!("wrote standards/private-ready-baseline.toml");
            } else {
                let report = private_ready::check(&root)?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    print!("{}", private_ready::render(&report));
                }
                if !report.errors.is_empty() {
                    return Ok(ExitCode::FAILURE);
                }
            }
        }
        Command::RetireApproved {
            live,
            claims,
            json,
            today,
        } => {
            let plan =
                retire_approved::run(&root, &live, &claims, today.as_deref(), json.as_deref())?;
            print!("{}", retire_approved::render(&plan));
        }
        Command::UserDocs { json } => {
            let report = user_docs::check(&root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", user_docs::render(&report));
            }
            if !report.errors.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Isolation {
            strict,
            json,
            update_identity,
        } => {
            if let Some(project) = update_identity {
                let left = identity::update(&root, &project)?;
                println!("{project}: {left} line(s) left to move to docs/product.toml");
                return Ok(ExitCode::SUCCESS);
            }
            let report = isolation::check(&root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", isolation::render(&report, strict));
            }
            if report.findings.iter().any(|f| f.is_error(strict)) {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Quality {
            check,
            update,
            report: _,
            project,
            accept_rise,
            date,
            base,
            json,
        } => {
            if json {
                let measured = quality::measure_all(&root, &project)?;
                println!("{}", serde_json::to_string_pretty(&measured)?);
                return Ok(ExitCode::SUCCESS);
            }
            let mode = match (check, update) {
                (true, _) => quality::Mode::Check,
                (_, true) => quality::Mode::Update,
                _ => quality::Mode::Report,
            };
            let options = quality::Options {
                projects: project,
                mode,
                accept_rise,
                date,
                base,
            };
            if !quality::run(&root, &options)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Sweep {
            live,
            claims,
            today,
            json,
        } => {
            let live: sweep::Live = serde_json::from_str(&read_input(&live)?)?;
            let claims = sweep::load_claims(&root, &read_input(&claims)?)?;
            let report = sweep::sweep(&live, &claims, &today.unwrap_or_else(new_issue::today));
            if let Some(path) = json {
                std::fs::write(&path, serde_json::to_string_pretty(&report)?)?;
            }
            print!("{}", sweep::render(&report));
            if report.failed() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Favicons { json } => {
            let report = favicons::check(&root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", favicons::render(&report));
            }
            if !report.findings.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::ConflictMarkers { json } => {
            let findings = conflict_markers::check(&root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&findings)?);
            } else {
                print!("{}", conflict_markers::render(&findings));
            }
            if !findings.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::MrBudget { lift } => {
            if !mr_budget::run(&root, lift.as_deref())? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::EvalsCheck => {
            if let Some(check) = wrapped_checks::evals(&root)?
                && run_wrapped(&root, &check) == wrapped_checks::Outcome::Failed
            {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::RoyaltyCheck => {
            let report = royalty_check::check(&root)?;
            print!("{}", royalty_check::render(&report));
            if report.errors > 0 {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::ThreatCheck { args } => {
            let threat = std::env::var("THREAT_PROJECTS").ok();
            let cost = std::env::var("COST_PROJECTS").ok();
            let check = wrapped_checks::threat(&args, threat.as_deref(), cost.as_deref());
            if run_wrapped(&root, &check) == wrapped_checks::Outcome::Failed {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::PqcDeps(args) => {
            if !pqc_deps::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::SecretBuilds(args) => {
            if !secret_builds::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::NameMutability(args) => {
            if !name_mutability::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::ResourceId(args) => name_mutability::run_id(&root, &args)?,
        Command::Tools(args) => {
            if !tools::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Effects(args) => {
            if !effects::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Licenses(args) => {
            if !licenses::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Hooks(args) => {
            if !hooks::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Skills => {
            if !skills::run(&root)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Verify(command) => {
            if !verify::run(&root, &command)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Spelling(args) => {
            if !spelling::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::I18n(args) => {
            if !i18n::run(&root, &args)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::RepoHealth { write } => {
            if write {
                for file in repo_health::write(&root)? {
                    println!("repo-health: wrote {file}");
                }
            } else {
                let stale = repo_health::check(&root)?;
                for file in &stale {
                    println!(
                        "error[HLT-001] {file}: its Repo health table differs from {}; run `chores repo-health --write`",
                        repo_health::SOURCE
                    );
                }
                if !stale.is_empty() {
                    return Ok(ExitCode::FAILURE);
                }
            }
        }
        Command::BigFiles { base, json } => {
            let base = base.as_deref().filter(|b| !b.is_empty());
            let report = big_files::check(&root, base)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", big_files::render(&report));
            }
            if !report.ok() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::EmailColumns(args) => return email_columns::run(&root, &args),
        Command::ShellScripts { json } => {
            return only_shrinks(&root, shell_scripts::SHELL, json);
        }
        Command::PythonFiles { json } => {
            return only_shrinks(&root, shell_scripts::PYTHON, json);
        }
        Command::Schedules {
            check,
            live,
            live_workers,
            json,
            jobs_json,
            sync_jobs,
        } => {
            let live = live.map(|p| read_input(&p)).transpose()?;
            let workers = live_workers.map(|p| read_input(&p)).transpose()?;
            return schedules::run(
                &root,
                check,
                live.as_deref(),
                workers.as_deref(),
                json,
                jobs_json,
                sync_jobs.as_deref(),
            );
        }
        Command::Subscriptions { check } => {
            if !subscriptions::run(&root, check)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::NewIssue {
            folder,
            slug,
            kind,
            priority,
            epic,
            order,
            blocked_by,
            replaced_by,
            not_live,
            ignore,
            text,
            date,
        } => {
            let path = new_issue::write_agent_issue(
                &root,
                &new_issue::AgentIssue {
                    folder,
                    slug,
                    kind,
                    priority,
                    epic,
                    order,
                    blocked_by,
                    replaced_by,
                    not_live,
                    ignore,
                    text,
                    date,
                },
            )?;
            println!("wrote {path}");
        }
        Command::Forge { command } => {
            if !forge::run(&root, command)? {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::NewHumanTask {
            slug,
            project,
            title,
            requirement,
            why,
            unblocks,
            runbook,
            date,
        } => {
            let (task, runbook, new) = new_issue::write_human_task(
                &root,
                &new_issue::HumanTask {
                    slug,
                    project,
                    title,
                    requirement,
                    why,
                    unblocks,
                    runbook,
                    date,
                },
            )?;
            let id = std::fs::read_to_string(root.join(&task))
                .ok()
                .and_then(|t| human_id::read_id(&t))
                .unwrap_or_default();
            println!("wrote {task} as {id}");
            if new {
                println!(
                    "wrote {runbook} from TEMPLATE.md: fill in every section (Kind, Time, Cost, \
                     Steps, Where secrets go, Verify, Undo) before committing"
                );
            } else {
                println!("linked the existing runbook {runbook}");
            }
        }
        Command::HumanIds { write } => print!("{}", human_id::list(&root, write)?),
    }
    Ok(ExitCode::SUCCESS)
}

/// Run a warnings-only check and print why it didn't run, if it didn't.
fn run_wrapped(root: &Path, check: &wrapped_checks::Wrapped) -> wrapped_checks::Outcome {
    let outcome = wrapped_checks::run(root, check);
    if let Some(w) = wrapped_checks::warning(check.label, outcome) {
        println!("{w}");
    }
    outcome
}

fn read_input(path: &Path) -> Result<String> {
    if path.as_os_str() == "-" {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)?;
        Ok(s)
    } else {
        Ok(std::fs::read_to_string(path)?)
    }
}

/// QUAL-404 and QUAL-408: a language whose tracked files only shrink.
fn only_shrinks(root: &Path, kind: shell_scripts::Kind, json: bool) -> Result<ExitCode> {
    let report = shell_scripts::check(root, kind)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print!("{}", shell_scripts::render(&report, kind));
    }
    Ok(if report.ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
