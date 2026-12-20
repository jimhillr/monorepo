# forge/ci: GitLab CI and the merge gate, changed by normal MRs

Forge decision 0004. Nobody copies CI files by hand any more.

| File | What it is | Who approves a change |
|---|---|---|
| [`../../.gitlab-ci.yml`](../../.gitlab-ci.yml) | The monorepo's GitLab CI (forge decision 0012, which retired `jim.hill.r/forge-ci`). Runs the checks from main as a child pipeline. | minting-reviewer (Jim only) |
| `gitlab/checks.yml` | Every check an MR runs (audit, per-project ci and evals, gitleaks, SAST, osv-scanner). | change-reviewer for the dev plane |
| `gate/` | The `jimhillr-gate` logic, in Rust: which (domain, project) cells an MR touches, and whether each has an approval from someone holding that domain's role. `jimhillr-gate --github OWNER/REPO SHA` applies the same rule to a GitHub pull request, read only. | change-reviewer for the dev plane |
| `gate.py` | The old Python gate. Nothing runs it since decision 0012 (the merger Worker runs the Rust gate); deleted by issue `forge-port-ci-python-to-rust.md` (QUAL-408). | change-reviewer for the dev plane |
| `../../standards/reviewers.toml` | Decision 0019's matrix: what each plane means (each project names its own in `docs/project.toml`), domains by path, grants, and the narrow `[auto_reviewer]` table (forge decision 0008). | change-reviewer for the dev plane, plus minting-reviewer |
| `tools.lock` | The sha256 pin of every prebuilt CI tool (forge decision 0006 point 6). Jobs read it from main and run a tool only through `chores tools fetch` or `verify`; `chores tools pin` writes it. | change-reviewer for the dev plane |

## How a CI change lands

1. Edit `gitlab/checks.yml` (or `gate/`) on a branch and push it.
2. Lint it with GitLab's CI lint API, because the MR's own pipeline can't run the new version. POST to `projects/jim.hill.r%2Fmonorepo/ci/lint` with `{"content": ..., "include_jobs": true}` twice: once with the root `.gitlab-ci.yml` after replacing `ref: main` with your branch, and once with `gitlab/checks.yml` on its own. Both must say `"valid": true`. `chores forge ci-lint` will do this (issue `forge-phase-1-chores-ci-lint.md`).
3. Run `mise run ci` in `forge/ci/gate` if you touched the gate or `standards/reviewers.toml`.
4. Open the MR as usual. Its own pipeline still runs main's checks and main's gate, which asks for the dev plane's change-reviewer because `forge` is a dev-plane project.
5. Once it merges, every later pipeline uses the new version.

## Why an MR can't weaken its own checks

The root `.gitlab-ci.yml` runs the checks from main, never from the MR, and the gate (`forge/merger`, the only writer of main) reads `standards/reviewers.toml` from main. The gate wants an approval for every (domain, project) cell the MR touches. So weakening a check or the gate needs the dev plane's change-reviewer (Jim today), the same as any change to how we build and guard software. An MR that edits `.gitlab-ci.yml` itself runs its own copy, which could fake a green `checks`, so that file is in the `minting` domain: only Jim's approval lands it (forge decision 0012).
