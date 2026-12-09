# 0004. CI and gate changes land through normal MRs, reviewed by domain

- Status: Accepted (Jim, 2026-11-28 23:27 UTC: "Accept, open the MR at 00:07 UTC"). Point 1 (the frozen bootstrap in forge-ci) and the `jimhillr-gate` CI job are amended by [forge decision 0012](0012-gitlab-ci-in-the-repo.md): GitLab CI is the root `.gitlab-ci.yml` on a Jim-only path, and forge-ci is retired.
- Date: 2026-11-28
- Deciders: Jim
- Asked for by: Jim, 2026-11-28: "I am pretty annoyed that I have to do manual tasks every time CI changes are required. That was not the case before with GitHub. Please find a solution to this." Then: "We have an approval design and require reviewers by domain. Can we leverage that design for this problem?"

## Context

On GitLab, the monorepo's CI config is `monorepo-gitlab-ci.yml@jim.hill.r/forge-ci`. It lives outside the monorepo so that an MR can't edit the checks that run on it, or delete the `jimhillr-gate` job (conformance case 4). GitLab Free has no code owners and doesn't enforce approvals, so this was the only way to keep the gate tamper-proof. The cost: every CI change means Jim pastes a file into forge-ci by hand, because agent tokens can't write there, on purpose.

On GitHub, workflow changes landed through normal PRs: GitHub itself enforced the approval, and `.github/**` was a protected path that needed Jim's review.

We already have the GitHub-style answer: decision 0019's matrix of review domains (change, requirements, cost, risk, quality, credential, minting, docs) by plane (dev, shared, product). It never landed as a file, and the gate Worker draft (forge patch 0006) used a generic `critical-reviewer` that the glossary had already dropped. What was missing is the matrix as a file and a gate on GitLab that reads it.

## Decision (recommended)

Split the forge-ci file in two:

1. **A frozen bootstrap stays in forge-ci** (`forge/ci/gitlab/bootstrap.yml` in the repo is the source; Jim pastes it once). It does two things only:
   - runs `forge/ci/gitlab/checks.yml` **from main** as a child pipeline (`strategy: depend`, so the MR's pipeline passes only if every check does);
   - runs the `jimhillr-gate` job, which downloads `forge/ci/gate.py` and `standards/reviewers.toml` **from one commit of main** and runs them, without checking out the MR.
2. **Everything else moves into the monorepo** and changes through normal MRs: the checks, the gate logic and the review matrix (`standards/reviewers.toml`, the file decision 0019 describes, with planes instead of tiers and risk instead of threat).
3. **The gate reviews by domain and plane (decision 0019).** `gate.py` lists every path the MR's head version touches (old and new paths, so renames and deletions count) and turns each into cells: (`change`, its project) always, plus (domain, project) for each domain whose paths match, plus `docs` when every file is docs. Each cell needs an approval after the head commit from someone holding that domain's role over a scope that contains the project (repo, plane or project). Machine accounts never count; the repo owner always does.

   | Change | Cells | Who today |
   | --- | --- | --- |
   | `cookbook/src/...` | change (product) | Jim or any collaborator |
   | `cookbook/docs/cost.toml` | change (product), cost | Jim (cost-reviewer) |
   | `forge/ci/gitlab/checks.yml` or `forge/ci/gate.py` | change (dev) | Jim (dev plane change-reviewer) |
   | `auth_sdk/...` | change (shared), risk | Jim |
   | `infra/...` | change (dev), credential | Jim |
   | `standards/reviewers.toml` | change (dev), minting | Jim |

   A grant can be as narrow as one project, so "Sam reviews forge" is one line (`role = "change-reviewer"`, `scope = "project:forge"`).

Why an MR still can't weaken the gate: the MR's own pipeline always runs main's checks and main's gate. Main only changes through an MR that passed main's gate, and that gate asks for the dev plane's change-reviewer on anything in `forge`, and for minting-reviewer on the matrix itself. So weakening a check or the gate needs the same approval as any other protected path, exactly as on GitHub.

Why a child pipeline and not a plain `include`: GitLab deep-merges an included file into the including one. We tested it with GitLab's CI lint (2026-11-28): an included file that redefines `jimhillr-gate` can't change its `script` or `rules`, but it can add `hooks`, `extends`, `variables` and `tags`, which would let it run code inside the gate job. A child pipeline has its own config, so it can only pass or fail.

This keeps decision 0001 intact: the checks stay one file that `chores forge render` will generate (point 1), the gate keeps the same rules as the gate Worker (point 2, same globs, same `reviewers.toml`), and merges stay squash-only (point 7). The bootstrap is GitLab's equivalent of GitHub's ruleset: host settings that only the owner changes.

## Options

| Option | Manual steps per CI change | Gate safe from agents | Notes |
|---|---|---|---|
| A. Today: Jim pastes into forge-ci | 1 paste per change | Yes | What Jim wants to stop |
| B. Agents get a Developer token on forge-ci, open MRs there, Jim merges | 1 extra MR and a merge tap per change | Yes | Two MRs per change, and approval isn't by domain |
| C. Plain `include` from main | None | Partly | Include can add hooks to the gate job (tested) |
| **D. Frozen bootstrap, checks as a child pipeline from main, domain-review gate from main** | **None** (one paste, once) | **Yes** | Recommended |
| E. `.gitlab-ci.yml` in the monorepo | None | No | An MR could delete its own gate |

## What changes for whom

- **Agents:** edit `forge/ci/gitlab/checks.yml` or `forge/ci/gate.py`, lint it with GitLab's CI lint API (`forge/ci/README.md`), open the MR. A CI change takes effect on the MRs after it merges, never on itself, so lint before opening (`forge/ci/README.md`).
- **Jim:** approve CI MRs like any other MR. One paste, ever: the bootstrap (human task `forge-ci-bootstrap.md`). It works before this MR merges (until main has `checks.yml` and `gate.py`, the MR that adds them runs its own checks, and the gate accepts only the repo owner's approval), so it goes in first. After that, forge-ci only changes if the bootstrap itself changes, which should be rare.
- **Fewer taps:** agents start the `jimhillr-gate` job (it checks everything itself, so who starts it doesn't matter), and an approval survives a rebase that leaves the change the same (GitLab's `patch_id_sha`). With fast-forward merges every MR is rebased after each merge, so without this Jim would approve every MR again after each one.

## Cost at scale

- Now: $0. The gate job adds `python3` (about 5 seconds) to the job that already runs once per MR. The bridge job uses no runner minutes.
- 5x projects: $0. Same jobs per MR, inside GitLab Free's 400 minutes, which is a hard cap with no billing.
- 100x projects: $0 for this change. Minutes grow with MRs, not with this design; the CI design's options (sections 9 and 10) apply when the cap bites.

## Downsides

- A CI change can't test itself in its own MR pipeline. The CI lint API catches config errors; the first MR after the merge is the real run. If that breaks, revert the MR as usual (a normal MR again, no paste).
- Child pipelines see `CI_PIPELINE_SOURCE=parent_pipeline`, so job rules in `checks.yml` test `$MR_TARGET_BRANCH`, which the bootstrap passes down.
- If main's `gate.py` has a bug that fails closed, every MR is blocked, including the fix. Break-glass: Jim merges the fix by hand (he keeps Maintainer). If it fails open, that bug needed the dev plane's change-reviewer to land.
- Child pipelines see `CI_PIPELINE_SOURCE=parent_pipeline`, so GitLab templates whose rules test for MR pipelines (SAST) need explicit rules in `checks.yml`; Semgrep has them.

## Work if accepted

1. This MR: `forge/ci/` (bootstrap, checks, gate, tests), `standards/reviewers.toml` (decision 0019's matrix, planes for tiers, `risk-reviewer` for `threat-reviewer`), this decision, the human task and issues.
2. Jim pastes the bootstrap into forge-ci (once).
3. The next MR's pipeline is the end-to-end check. Then conformance cases 13 and 14 (issue `forge-phase-1-conformance-ci-in-repo.md`) make it a weekly guarantee.
4. The gate Worker patch (forge patch 0006) rebases onto `standards/reviewers.toml` and the cell model, dropping its `forge/reviewers.toml` and `critical-reviewer`. `chores gate` (GitHub) reads the same file when GitHub is back.
