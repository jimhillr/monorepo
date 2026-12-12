# Cargo Anvil compared with our CI and `chores`

Jim asked on 2026-12-09: "Let's do a comparison of their design with ours
and determine if there are things they are doing that we should be doing
and/or if there are some better patterns we could be using in our chores
design." "Theirs" is Cargo Anvil, the Rust check catalog that Microsoft's
[oxidizer](https://github.com/microsoft/oxidizer) repository runs on.

This page is research. It changes no rule. Each item worth adopting is
its own issue file, linked from [What to adopt](#what-to-adopt).

Sources, read at oxidizer `main` and [ox-tools](https://github.com/microsoft/ox-tools)
`main` on 2026-12-09: oxidizer's
[README](https://github.com/microsoft/oxidizer#ci-workflows) (CI Workflows,
Pull Request Gates, Local Verification),
[`justfiles/anvil/`](https://github.com/microsoft/oxidizer/tree/main/justfiles/anvil),
[`anvil-pr.yml`](https://github.com/microsoft/oxidizer/blob/main/.github/workflows/anvil-pr.yml)
and
[`anvil-scheduled.yml`](https://github.com/microsoft/oxidizer/blob/main/.github/workflows/anvil-scheduled.yml),
and the generator's
[design docs](https://github.com/microsoft/ox-tools/tree/main/crates/cargo-anvil/docs/design).
`cargo-anvil` is published on crates.io (0.33.0, first release June 2026,
about 1,100 downloads), as are its helpers `cargo-delta` (impact analysis)
and `cargo-coverage-gate`.

## What Anvil is

- **A generator, not a runner.** `cargo anvil` writes a catalog of
  [`just`](https://github.com/casey/just) recipes (`justfiles/anvil/*.just`,
  about 6,400 lines in oxidizer), GitHub Actions or Azure DevOps workflows,
  and `.anvil/manifest.toml`. Repositories commit the output. Developers and
  CI run `just anvil-*`, never the generator. Re-running `cargo anvil`
  updates files it still owns (checksums in the manifest) and proposes,
  rather than overwrites, files a repository edited.
- **One recipe, local and CI.** "CI adds matrices, artifacts, permissions,
  and reporting; it does not reproduce the checks in workflow code."
- **Tiers and groups.** `anvil-pr` is `pr-fast` (fmt, clippy on all
  targets and features, `cargo-sort`, license headers, no cyclic deps,
  no default features, rustdoc build, README matches crate docs, spelling,
  PR title, `cargo-deny`, `cargo-audit`, `cargo-udeps`, SemVer checks,
  external-type exposure) plus `pr-slow` (coverage-gated tests, doc tests,
  examples, MSRV, Miri in three modes, cargo-careful, Loom, Bolero fuzzing,
  mutation testing of the diff). `anvil-scheduled` runs nightly on `main`
  over the whole workspace: tests, advisories, runtime analysis and the
  exhaustive checks (feature powerset, full mutation run). `anvil-full`
  is both, for releases.
- **Impact scoping.** One `anvil-impact` recipe runs `cargo-delta` against
  the base ref and writes the affected crates to `target/anvil/impact/`.
  In CI an impact job uploads it and every group job consumes it
  (`ANVIL_IMPACT=consume`), so it is computed once. A dirty tree widens
  every check to the whole workspace. `ANVIL_IMPACT=off` is the escape
  hatch, and the scheduled tier always runs with it, as the backstop for
  anything scoping missed.
- **One tool-version list.** `versions.just` pins every cargo subcommand
  and toolchain. Install takes exactly the pin (`=x.y.z`); the
  `validate-prereqs` recipes accept the pin or newer, so a developer's
  newer tool isn't downgraded. "Do not maintain a second tool-version list."
- **Its own coverage gate is authoritative.** `cargo-coverage-gate` reads
  `cargo-llvm-cov` LCOV and checks per-package thresholds kept in each
  `Cargo.toml` (default 100%), measuring only the released surface: test,
  example and bench code and `cfg(test)` items are removed before counting.
  Codecov still gets uploads, for browsing only (its statuses are off).
- **Reporting.** A failed recipe is also posted as a commit status named
  after it, so the PR's check list says which check failed. A failed
  scheduled run opens or updates one sticky GitHub issue.

## Side by side

| Concern | Anvil | Us | Verdict |
| --- | --- | --- | --- |
| Same checks locally and in CI | `just anvil-*` recipes | `mise run ci` from [standards/tasks/](../../tasks/README.md), run by the [git hooks](../git-hooks.md) and by [`mise-projects.yml`](../../../.github/workflows/mise-projects.yml) | Same idea. Ours is Rust and TOML, theirs needs `just` and PowerShell |
| Unit of impact | Crate, through `cargo-delta` | Project, through [`affected.sh`](../../scripts/affected.sh) (path deps, `affected-by`, docs readers) | Project is right for us: no root workspace ([mise.md](../mise.md)). Their safety nets are worth copying |
| Full-workspace backstop | Nightly `anvil-scheduled` | [Nightly CI](../ci.md) (CI-204), nightly coverage, scheduled dependency audits | Equivalent |
| Shared tools | Built from source by `cargo install --locked` at the pinned version | Prebuilt, sha256-pinned binaries ([forge decision 0006](../../../forge/docs/decisions/0006-prebuilt-ci-tools.md)), `chores` already released by `tools-chores.yml` | Ours is faster and stricter. Anvil compiles its tools on every cold runner |
| Tool versions | One generated `versions.just` | Each project's `mise.toml`, plus versions written inline in task files and scripts (for example `cargo install worker-build --version 0.9.0` in `cloudflare-worker.toml`) | Adopt: one list, audited |
| Clippy | `--all-targets --all-features --locked`, `-D warnings` | `cargo clippy -- -D warnings`, so tests, examples and benches aren't linted; plus the QUAL ratchet | Adopt `--all-targets`; our ratchet goes further than theirs |
| Lock files | `--locked` on every cargo call | Not passed | Adopt |
| Coverage | Per-package thresholds, PR-time gate, test code excluded, authoritative | COV-001 80% floor, nightly only, warning only; COV-002 ratchet still an issue; test code counted | Adopt a PR-time gate for affected projects with thresholds in each project |
| Rustdoc | Built with warnings as errors; READMEs generated from crate docs | Not built | Adopt for `library` projects |
| Dependency policy | `cargo-deny`, `cargo-audit`, `cargo-udeps` | `cargo-deny` and `npm audit` in PR CI, Dependabot, CodeQL, gitleaks, zizmor | Add an unused-dependency check |
| SemVer and external types | `cargo-semver-checks`, `cargo-check-external-types` | Nothing; we publish no crates | Not now |
| MSRV | Separate toolchain job | Rust stable everywhere | Not now: we ship apps, not libraries others build |
| Miri, Loom, cargo-careful, Bolero | PR and nightly | Nothing | Not now: two files use `unsafe`, and one is a JIT Miri can't run |
| Mutation testing | Diff on PR, full nightly | Nothing | Later, nightly only, once CI minutes allow |
| Spelling, license headers | `cargo-spellotron`, `license-headers` | `chores spelling` (typos); a license audit | Equivalent |
| Workflow logic | None in YAML; workflows only call recipes | Rule in [workflow-conventions.md](../workflow-conventions.md), not enforced; several workflows still hold long `run:` scripts | Adopt: enforce it in the audit |
| Merging | GitHub merge queue (`merge_group`) | Our own gate on two forges ([merge queues compared](../../../forge/docs/research/2026-12-merge-queues-compared.md)) | Ours, by design |
| Forges | GitHub Actions and Azure DevOps | GitHub and GitLab, with Forgejo planned | Anvil can't generate GitLab CI |
| Updating shared CI | Regenerate; per-file and per-region checksums decide update, keep or propose | Projects include the shared task files directly, so a change lands everywhere at once | Ours is simpler for one repo; theirs exists to serve many repos |
| Failure reporting | Commit status per failed recipe; one sticky issue for scheduled failures | Job summaries, repo-health badges, PR triage, issue files | Equivalent for us |

## What we already do better

- **Nothing is compiled twice.** Anvil runs `cargo install --locked` for
  each tool on each cold runner. Forge decision 0006 builds each shared CLI
  once per source change, pins its sha256 on `main`, and never runs a
  binary nobody reviewed. Finish rolling that out
  ([issue](../../../forge/issues/ci-minutes-prebuilt-clis.md)) before
  adding new tools to CI.
- **A ratchet, not just a floor.** The QUAL ratchet (QUAL-501) lets lint
  findings only go down per project. Anvil's checks are pass or fail.
- **Rust and TOML only.** Anvil's recipes are PowerShell inside `just`
  (6,400 lines). Our rule is Rust for logic and no new shell (QUAL-404).
- **Forge independence.** One gate lands on GitHub and GitLab with the
  same SHA. Anvil is tied to GitHub's merge queue or Azure DevOps.

## Should we run `cargo-anvil` itself?

No. It would break our rules:

1. It targets one Cargo workspace at the repository root. We have none, by
   decision ([mise.md](../mise.md)); each project is its own build.
2. Its recipes need `just` and PowerShell. Both are new tools, and the
   recipes are scripts in a language that isn't Rust (QUAL-404, "No Python,
   everything in Rust").
3. It writes GitHub Actions or Azure DevOps workflows only, not GitLab CI,
   so it can't keep both forges equal.
4. Its generated files would compete with `standards/tasks/` and
   `mise-projects.yml` as the source of the checks.

Its single-purpose helpers are another matter. They are ordinary Rust
cargo subcommands that run fine from a `mise run ci` task. The coverage
issue below suggests trying `cargo-coverage-gate`, which would also retire
part of `standards/scripts/coverage.sh`.

## Patterns for `chores`

- **Compute impact once, then consume it.** Anvil's impact job writes a
  file every later job reads instead of recomputing. Our PR CI already
  computes `affected` once and passes the JSON to the matrix, but the git
  hooks, Push Main and `chores main-deploy` each run it again. When
  `affected.sh` becomes `chores affected`
  ([issue](../../issues/chores-affected.md)), give it Anvil's three
  modes: compute, consume a file, and off.
- **Widen when unsure.** Anvil widens to everything when the tree is dirty
  or the base can't be resolved, and the nightly tier runs unscoped as the
  backstop. `affected.sh` lists every project for an all-zeros base; the
  port should treat any failure to resolve the base the same way, and say
  so in the run summary.
- **Exit codes that mean something.** Anvil exits 2 for a misused flag or
  mode and 1 for a failed check, so CI can tell a broken call from a red
  check. `chores` commands should do the same.
- **Install pins exactly, validate accepts newer.** A useful rule for
  `chores tools` once agents fetch prebuilt tools: CI runs the pinned
  sha256 only, while a local session may run a newer build of the same
  tool.
- **Markers with checksums for generated regions.** `chores repo-health
  --write` and similar commands already rewrite marked regions of
  hand-written files. Anvil also records each region's last checksum, so
  a hand edit inside a region is kept and reported rather than silently
  overwritten. Worth copying only if hand edits inside our regions become
  a problem; the audit (HLT-001) catches them today.

## What to adopt

Each item is one issue file. All are `backlog`; none changes a rule until
its PR does.

| Item | Issue | CI cost |
| --- | --- | --- |
| Coverage gate on pull requests for affected Rust projects, thresholds kept in each project, test code excluded | [coverage-gate-on-pull-requests](../../issues/coverage-gate-on-pull-requests.md) | One instrumented test run per affected Rust project, roughly doubling its test time |
| Clippy lints tests, examples and benches (`--all-targets`) | [clippy-all-targets](../../issues/clippy-all-targets.md) | Seconds; fixing the new findings is the real work |
| Cargo calls in CI pass `--locked` | [cargo-locked-in-ci](../../issues/cargo-locked-in-ci.md) | None |
| Rustdoc builds with warnings as errors for `library` projects | [rustdoc-warnings-for-libraries](../../issues/rustdoc-warnings-for-libraries.md) | Under a minute per library project |
| Unused-dependency check | [unused-dependencies-check](../../issues/unused-dependencies-check.md) | Seconds (`cargo-machete` doesn't compile); saves compile time later |
| One list of CI tool versions, audited | [one-tool-version-list](../../issues/one-tool-version-list.md) | None |
| Audit long `run:` scripts in workflows | [workflow-run-steps-call-tasks](../../issues/workflow-run-steps-call-tasks.md) | None |

The impact-analysis patterns above are added to the existing
[`chores affected`](../../issues/chores-affected.md) issue rather than a
new one.

## Not now

- **SemVer and external-type checks, MSRV.** They protect crates other
  people build against. We publish none. Revisit when a project with kind
  `library` is published outside the repo.
- **Miri, Loom, cargo-careful, fuzzing.** They find undefined behavior in
  `unsafe` and concurrency code. We have almost none. Revisit when a
  project adds `unsafe` or lock-free code. Fuzzing was taken up
  separately on 2026-12-09 for parsers of outside input
  ([decision 0041](../decisions/0041-fuzz-testing.md)); Bolero itself is
  blocked by its `indexmap` pin.
- **Mutation testing.** It shows which tested lines no test would notice
  breaking, which coverage can't. It is the most expensive check Anvil
  runs. Revisit once forge decision 0006 has cut CI minutes and COV-001 is
  an error, starting nightly on one library, warning only.
- **README generated from crate docs, `cargo-sort`, no-default-features,
  PR-title checks.** Small wins for crates.io libraries; our READMEs are
  user and project docs, not crate docs.

## Licenses

oxidizer and ox-tools are both MIT, Copyright (c) Microsoft Corporation.

- **Reading and describing them, as this page does, needs nothing.** No
  code or text is copied here; the short quotes are attributed and linked.
- **Running their published tools** (`cargo-coverage-gate`, `cargo-delta`)
  as CI tools is fine under MIT. They aren't shipped in any product. Add
  each to the tech radar and the license audit when an issue adopts it.
- **Copying code or recipe text** into the repo requires keeping the MIT
  copyright and permission notice with the copied part. Prefer writing our
  own in Rust (our recipes would be `chores` code anyway). A copy kept only
  for reference goes in `athenaeum` with the owner named and the original
  linked ([athenaeum/CONTRIBUTING.md](../../../athenaeum/CONTRIBUTING.md)).
- The "Microsoft" and "Oxidizer" names are trademarks: don't use them in
  anything we name.
