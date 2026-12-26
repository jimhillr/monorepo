# Tooling actor: pattern drift in the admin CLIs

- Actor: tooling
- Audit: pattern-drift
- Target: tooling
- Concern: how the tooling-kind projects shape their admin CLIs (root
  discovery, exit codes, argument parsing, build profile, tests, how
  scripts, CI and skills call them) and what still runs as shell or Python
  instead of a CLI.
- Date: 2026-11-29

## Since last look

First run of the tooling actor, so there is nothing to compare with. Next
time, re-time the checks in finding 2 and recount the Python inventory in
finding 6 and the shell list in `standards/shell-scripts.toml` (55 today).

## Scope

No project has a `kind` field yet ([planes rename](../../../issues/planes-rename.md)),
so the tooling kind was read from [planes.md](../planes.md) ("run by hand
or by CI") and the admin CLIs AGENTS.md names:

- Admin CLIs: `chores`, `cost/cli`, `threat/cli`, `evals/cli`,
  `royalty/cli`, `infra` (`synth`, `guard`), `jimhillr/workflow_tests`,
  and the project CLIs `design_system/cli`, `pane/snapshot`,
  `bear_down/cli`, `cookbook/recipe_gen`, `homer`.
- Every `main.rs` and `Cargo.toml` above; `chores/src/*`;
  `cost/model/src/detectors.rs`; `cost/cli/src/git.rs`.
- Every caller: `standards/scripts/*.sh`, `.github/workflows/*.yml`,
  `forge/ci/gitlab/*.yml`, `mise.toml` tasks, `.agents/skills/*/SKILL.md`.
- Tracked `.sh` (55) and `.py` (5) files, and inline Python in YAML and
  shell.
- Rules: "Admin CLIs" in [rust.md](../rust.md#admin-clis), QUAL-404 in
  [code-quality.md](../code-quality.md), the
  [baked skills plan](../../../chores/docs/plans/2026-11-baked-skills.md),
  [chores/README.md](../../../chores/README.md), and Dev commands in
  AGENTS.md.

Measured in a cloud sandbox on 2026-11-29 at `b80444a`: clean
`cargo build --workspace` of chores 12 s, cost 47 s, threat 48 s, royalty
12 s, evals 18 s; warm `cargo run` of chores commands 0.09 to 0.33 s,
`evals check` 0.15 s, `cost check` 3.0 s, `threat check` 2.1 s;
`bash standards/scripts/audit.sh` 19.5 s, passing.

## Findings

1. **The royalty check fails open (FIX, priority).**
   `standards/scripts/royalty-check.sh:39` turns a failed
   `cargo build -p royalty_cli` into "could not build" and `exit 0`. ROY-001
   runs before the build, but every RTOML-* error is then skipped and the
   audit passes, in hooks and PR CI. The cost and wrapped evals and threat
   checks skip the same way, but they are warnings only by design; this
   one guards errors.
   Issue: [royalty/issues/royalty-check-fails-open-on-build.md](../../../royalty/issues/royalty-check-fails-open-on-build.md).
2. **`cost check` and `threat check` cost 2 to 3 s of CPU each, every
   commit.** Warm runs: 2.9 s and 2.1 s, nearly all user time
   (`strace` shows only 29 `git ls-files` calls). A full `--release` build
   of cost still takes 1.9 s, so the `opt-level = 3` profile both already
   have is not the lever. Both call
   `Detectors::detect` (`cost/model/src/detectors.rs:358`), which per line
   formats `path:line`, runs the URL regex, then tries every detector's
   regexes one at a time. Together they are about a quarter of the audit.
   Issue: [cost/issues/detectors-scan-speed.md](../../../cost/issues/detectors-scan-speed.md).
3. **Five ways to find the repo root.** Marker files differ per CLI
   (`AGENTS.md` plus `issues/README.md`, `standards/radar/limits.toml`,
   threat's settings file, `naming.md`, `git rev-parse`), the flag is
   `--root` in four and `--repo` in pane_snapshot, and chores has it both
   globally and per subcommand. Moving any marker breaks one CLI with no
   test noticing.
   Issue: [chores/issues/cli-repo-root-one-way.md](../../../chores/issues/cli-repo-root-one-way.md).
4. **An exit code contract everyone relies on but nobody wrote down.**
   chores, cost, threat, evals and royalty use 0 clean, 1 findings, 2 tool
   error, and `cost-check.sh` and the GitLab evals step branch on it.
   `design_system_cli check` (`design_system/cli/src/main.rs:310`) and
   `infra synth --check` (`infra/src/main.rs:76`, `bail!`) return 1 for both.
   Issue: [standards/issues/cli-exit-code-contract.md](../../issues/cli-exit-code-contract.md).
5. **PR-001 lives in two implementations.** `pr-summary-check.sh` (the one
   `//:pr-summary` runs) and `chores pr-body --check`, with the tag list
   copied from `chores/src/badges.rs`. A differential run on 16 crafted
   bodies (word limits, links, URLs, code, comments, rules, heading levels,
   duplicate and malformed tags) found no disagreement today; the cost is
   upkeep.
   Issue: [chores/issues/pr-001-one-implementation.md](../../../chores/issues/pr-001-one-implementation.md).
6. **Python in tooling, mostly untracked.** `forge/ci/audit_scope.py` (run
   in every MR pipeline), `forge/ci/gate.py`, their two tests, the inline
   child-pipeline generator in `forge/ci/gitlab/checks.yml:123`, three
   inline scripts in `forge/ci/gitlab/bootstrap.yml`, inline Python in
   `resources.sh:60` and `downloads.sh:31`, `shell: python3` in
   `mise-projects.yml:136`, `python3 -m http.server` in
   `design_system/preview/mise.toml`, and the demo recorder's
   `kokoro_tts.py`. Only `gate.py`'s port is tracked. QUAL-404 has a
   shrinking list for shell; Python has none on `main`.
   Issue: [standards/issues/port-python-in-tooling.md](../../issues/port-python-in-tooling.md).
7. **"Never download a prebuilt binary" against "prebuilt, sha-pinned
   tools in CI".** rust.md forbids it; the forge plan ships the gate as a
   pinned release asset, and the no-Rust-builds-in-CI direction (deploy
   decision 0003, draft) wants it for all tools. GitLab jobs meanwhile
   install rustup and build threat and cost in every MR pipeline.
   Issue: `reconcile-prebuilt-cli-binaries` (closed 2026-12-26).
8. **chores README claims no network.** `chores creds` calls the secrets
   broker through curl and pushes to both forges; the "about a minute"
   first build is 12 s.
   Issue: [chores/issues/readme-network-claim.md](../../../chores/issues/readme-network-claim.md).
9. **Skills spell out CLI invocations, in two shapes.** AGENTS.md says
   skills point at Dev commands instead; four skills inline
   `cargo run --manifest-path ...`, and human-issues-digest uses
   `cd cost && cargo run -q -p cost_cli`, which only works from inside the
   project.
   Issue: [genai/issues/skills-one-cli-invocation.md](../../../genai/issues/skills-one-cli-invocation.md).
10. **No binary-level tests for the CLIs the audit runs.** chores, cost,
    threat and evals have unit tests only; argument wiring, root defaults
    and exit codes are untested, so a renamed flag breaks `audit.sh` or a
    workflow at run time.
    Issue: [chores/issues/admin-cli-transcript-tests.md](../../../chores/issues/admin-cli-transcript-tests.md).

## The pattern

What the admin CLIs should converge on, which findings 3, 4, 9 and 10
move toward:

- `clap` derive, one binary per project, a subcommand per job (chores,
  cost, threat, evals, royalty, infra and homer already do).
- `--root` on every subcommand that reads the repo, defaulting to the
  nearest ancestor holding `AGENTS.md`.
- `main` returns `ExitCode`: 0 clean, 1 findings, 2 the tool failed, with
  `<tool>: <error:#>` on stderr (the chores and cost shape).
- `[profile.dev.package."*"] opt-level = 3` only where a debug build takes
  over a second: today only cost and threat need it, and both have it.
  chores (0.1 to 0.3 s), evals (0.15 s) and royalty (0.3 s for every
  project) are fast without it.
- Called from scripts, CI and skills by one documented invocation.
- `trycmd` transcripts for `--help`, a clean run, a finding and an error.

## Smaller notes

- Hand-rolled argument parsers in `design_system/cli`, `pane/snapshot`
  and `bear_down/cli` where everything else uses `clap`; worth moving
  `design_system_cli` when finding 4 touches it, the product ones only if
  they grow.
- `--release` builds in `pane/web/mise.toml:71` (`pane_snapshot`) and
  `bear_down/cloudflare/mise.toml:25`, against rust.md's "use opt-level
  instead of `--release`"; each builds the crate a second time next to
  the debug build.
- `threat_cli` depends on `cost/model` by path for the detectors. That is
  the right reuse, but `cost_model` is then a shared library of two
  tooling projects without saying so in its README.
- Step 1 of `deep-project-review` (picking the next project from the
  rotation table) is deterministic and could be a `chores next-review`
  command like `next-task`; worth adding to the
  [baked skills plan](../../../chores/docs/plans/2026-11-baked-skills.md) ranking.
- `chores` takes `--root` globally and also on `new-issue`; one should go
  (part of finding 3).
- AGENTS.md names `chores site-check`, which doesn't exist yet; already
  planned in [web-standard-phase-3-site-check](../../issues/web-standard-phase-3-site-check.md).
- The audit script still shells out to cargo up to six times
  (`user-docs`, `conflict-markers`, `shell-scripts`, `evals-check`,
  `threat-check`, plus cost and royalty); each warm `cargo run` costs
  about 0.1 s of freshness checking, which is fine today.

## Already tracked

- Porting the 55 shell scripts: [standards/issues/code-quality-phase-2-port-shell-scripts.md](../../issues/code-quality-phase-2-port-shell-scripts.md).
- `gate.py` to a static chores binary: [forge/docs/issues/forge-phase-1-chores-ci-lint.md](../../../forge/docs/issues/forge-phase-1-chores-ci-lint.md).
- CLI transcript tests for recipe_gen and my_lang: [deploy/issues/cli-uat-trycmd-transcript-tests-help.md](../../../deploy/issues/cli-uat-trycmd-transcript-tests-help.md).
- `kind` and `plane` fields in `docs/project.toml`: [issues/planes-rename.md](../../../issues/planes-rename.md).
- Session setup and PR-ready commands: [chores/issues/session-setup-command.md](../../../chores/issues/session-setup-command.md), [chores/issues/pr-ready-verdict-command.md](../../../chores/issues/pr-ready-verdict-command.md).

## Not checked

- `infra`'s stacks and generated bindings (18,000 lines, mostly
  `src/tfschema/`, QUAL-407) beyond `main.rs`.
- `jimhillr/workflow_tests` beyond its README.
- The second audit in this actor's list, `docs-truth`, apart from
  findings 8 and 9; the next run should take it, starting with
  `chores/README.md` and `cost/README.md` against `--help`.
- Branches not on `main`, including the no-Python check (MR !66) and
  deploy decision 0003, which may already cover parts of findings 6
  and 7.
- GitLab and GitHub CI run times for these CLIs: no forge reads were made.
