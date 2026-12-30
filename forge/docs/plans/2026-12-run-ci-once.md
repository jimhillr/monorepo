# Run CI once: signed results that any runner can supply

- Status: Proposed (waiting on Jim), with
  [forge decision 0016](../decisions/0016-signed-ci-results.md)
- Date: 2026-12-20
- Asked by: Jim, 2026-12-19 23:59 UTC: "Maybe we have a centralized API
  that can be called with results so that any runner can supply results
  for any commit sha and the gate will honor it. This would increase
  throughput rapidly since lefthook is going to run it most of the time
  anyway. We just need to think through guarantees. What is ci buying us
  from environmental consistency or security? Can a lefthook provided
  result be okay assuming we secure the ci results endpoint and sign the
  result somehow? How can we guarantee that the ci run by any
  runner/lefthook is the same codebase with the same git history?
  [...] having as many guarantees as possible before merge will reducing
  total amount of ci runtime is our goal."
- Related: forge decisions [0004](../decisions/0004-ci-changes-through-domain-review.md)
  (CI changes through domain review), [0006](../decisions/0006-prebuilt-ci-tools.md)
  (pinned CI image), [0009](../decisions/0009-private-github.md) (one
  trusted CI run per ready change, ready-PR cap, lefthook parity),
  [0010](../decisions/0010-generated-changes.md) (short-lived hybrid
  signing certificates); standards decision
  [0040](../../../standards/docs/decisions/0040-ci-speed-and-full-suite.md)
  (full suite on main before every deploy); risk decision
  [0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md);
  [forge-independent CI](../issues/forge-independent-ci.md).

## The short answer

1. **Which code was tested can be proved; whether the tests really ran
   can't.** A result names the commit, its tree and its merge base on
   main. The gate reads those objects from the forge itself, so no
   runner can lie about *which* code it tested. A signature then proves
   *who* says the checks passed. Nothing short of running the checks
   again proves the signer ran them honestly.
2. **So a lefthook result can count, with limits.** The gate trusts a
   result by who made it and what the change touches. A clean, complete
   lefthook run is enough for an ordinary change. A change to the code
   that defines CI, the gate, secrets, permissions or sign-in always gets
   a trusted runner, and a random share of the other changes is
   re-checked by one. One mismatch revokes the signer.
3. **The safety net for end users doesn't change.** Main still runs the
   full suite on every landing, and nothing deploys until it passes
   (standards decision 0040 points 5 and 7). Pre-merge results only
   decide how early a bad change is caught, never whether it reaches
   users.
4. **One results API in the forge domain.** Every runner (lefthook,
   GitHub Actions, GitLab CI, the Containers seat) posts a signed result
   per check. The gate reads results there instead of the forge's
   `CI result` check, and asks a trusted runner to run only the checks
   that have no result it accepts.

## What CI buys us today, and what lefthook lacks

| Property | Forge CI today | Lefthook today ([hooks.sh](../../../standards/scripts/hooks.sh)) | How we close the gap |
| --- | --- | --- | --- |
| **Same code** | Checks out the exact commit, clean. | Runs in the working tree. It records a pass only when nothing is unstaged, but untracked and ignored files, and a stale `target/`, can still change what runs. | Run in a clean `git worktree` of the commit, refuse if anything outside it leaks in, and put the commit, tree and base in the result. |
| **Same environment** | Pinned image and tools (decision 0006). | The sandbox's tools; falls back to `MISE_OFFLINE` or whatever is on `PATH`. | The result records an environment digest (mise tool versions, `rustc -vV`, OS, image digest if any). The gate accepts only results whose tools match main's pins. Run inside the `jimhillr-ci` image where the sandbox has a container runtime. |
| **Complete** | Every check, every browser, every test. | Skips Playwright tests where no Chromium works, and `@network` tests. | Results are per check (project x task), each `passed`, `failed` or `skipped`. The gate needs a pass for every required check; a trusted runner tops up only the skipped ones. |
| **Independent of the author** | The author can't change a run once it starts. | The author is the runner: it can skip hooks, and an agent under prompt injection could post a fake pass. | The one gap a signature can't close. Trust tiers, protected paths, random re-checks and revocation (below). |
| **Fresh base** | Tests the head, not the commit that lands. | Same. | Same gap for both today. The moved-main rule below, then trunk CI. |

CI also guards CI itself: a pull request can edit the tasks CI runs, on a
forge runner too. Today review catches that (decision 0004). The same
rule carries over: a change to CI's own definition never counts on its
author's result.

## Binding a result to the code and history

Each result is an [in-toto Statement](https://github.com/in-toto/attestation/blob/v1.0.2/spec/predicates)
whose subject is the git commit, with a predicate shaped like in-toto's
test-result predicate plus our fields:

- `commit`, `tree`, and `base` (the merge base with main the run used to
  pick affected projects);
- `checks`: one entry per project and task, with `passed`, `failed` or
  `skipped` and why, the command and its exit code;
- `environment`: the digest of tool versions and image, and whether the
  worktree was clean;
- `ci_definition`: the tree id of the CI definition paths (below) the run
  used;
- `runner`: tier, identity and session, start and end time, and the
  digest of the log stored in R2.

The gate checks a result against what it reads itself, never against the
runner's word: the commit is the change's head (or an earlier head with
the same patch id, as the merger already allows), the commit's tree is
`tree`, `base` is an ancestor of both the commit and current main, and
`ci_definition` matches main's (or the change's, for a trusted-tier run
of a change to CI). History is covered by the commit id itself: it hashes
the parents, so the same commit id means the same history.

Git object ids are SHA-1 with collision detection (SHA-1DC). Forging a
colliding tree needs the attacker to write both versions, and both would
pass review on the forge. We note it as a classical-only use in the
cryptography inventory and move to git's SHA-256 object format when both
forges support it.

## Who may publish results

| Tier | Runner | How it proves who it is |
| --- | --- | --- |
| **A, trusted** | GitHub Actions, GitLab CI, the Cloudflare Containers seat | Forge runners send their OIDC token, no stored key: the results API checks issuer, repository, `sha`, `workflow_ref`/`workflow_sha` from main and `runner_environment` ([GitHub OIDC claims](https://docs.github.com/en/actions/concepts/security/openid-connect)), or GitLab's ID token. The Containers seat signs with a certificate as in tier B. |
| **B, author** | `chores ci run` from lefthook in an agent sandbox | Posts over an authenticated call with the session's short-lived token from secret management (the same token the relay takes), so only known sessions can publish. No signature from the session (Jim, 2026-12-20, below). |
| **C, person** | `chores ci run` on Jim's own machine | Same as B, with a token issued only after Cloudflare Access sign-in. Later, optional. |

### Jim's refinement: the CI CLI is the runner, and auth replaces the session's signature

Jim, 2026-12-20 00:19 UTC: "if only trusted sources can publish to the
API via auth and then payload includes what version of the ci cli was
used and that the code checkout was correct and not dirty then we should
be good. Like if the cli had a way of verifying what was run and the cli
sends the payload I think we'd have a ton of confidence."

So tier B has no signing key of its own. One pinned, prebuilt binary,
`chores ci run` (decision 0006), does the whole run and is the only thing
that posts:

1. It makes its own clean `git worktree` of the commit from the object
   store, checks that the worktree's tree id equals the commit's and that
   `git status --porcelain --ignored` is empty, and records both.
2. It reads the task list from the CI definition at that tree, runs every
   check itself (not lefthook's shell), and records each command, exit
   code, duration and log digest. A check it couldn't run is `skipped`
   with the reason.
3. It puts its own version and binary digest, and the environment digest,
   in the payload, and posts with the session's token. The API refuses a
   CLI version or digest that isn't on main's pinned list.

Authenticated posting already stops anyone outside our sessions from
publishing, and the CLI doing the checkout and the runs removes the
working-tree, skipped-check and dirty-checkout gaps. What it can't
remove: the CLI runs on the author's machine, so a session that wanted to
could run a patched binary that reports the pinned digest. That is why
the protected paths and random re-checks stay. The API countersigns each
record, so the stored ledger stays verifiable without per-session keys.

Reviewed (Jim, 2026-12-20: "I really believe it is possible to ensure
a rogue agent is still beholden to a guaranteed ci run"): the
[research](../research/2026-12-guaranteed-ci-runs.md) found that no
reported checksum can close this gap, and that a run the gate starts
itself can.
[Decision 0017](../decisions/0017-the-gate-starts-the-run-it-trusts.md)
(accepted by Jim, 2026-12-20) makes author results hints and replaces
phase 3 below with gate-started runs on the landing commit.

The results API countersigns every record it accepts (Ed25519 and
ML-DSA-65), so the stored results can be checked later and moved to
another forge or our own host without trusting the database.

## When the gate accepts an author's result

All of these, or the gate asks a tier A runner for the missing checks:

1. Every required check passed, none skipped, in a clean worktree, with
   tools matching main's pins.
2. The change touches no **protected path**: CI's definition
   (`lefthook.yml`, root `mise.toml`, `standards/scripts/`,
   `standards/tasks/`, `.github/`, `forge/ci/`, `.gitlab-ci.yml`, the
   `chores` CI and attest code), the gate, merger and results service,
   `secrets/`, `iam/`, `infra/`, `auth_sdk/`, and any change with a red
   attention flag. The list lives in one file in the repo
   (`forge/ci-protected-paths.toml`), itself protected.
3. The change wasn't drawn for a **re-check**. At ready time the results
   API draws with its own secret randomness (so an author can't predict
   it) and records the draw. Start at 10%, and lower it toward 5% after two clean weeks (Jim, 2026-12-20, 5 to 10%).
4. The signer isn't revoked.

**On a mismatch** (tier A fails a check tier B passed for the same tree
and tools): run it once more to rule out a flaky test. If it fails again,
revoke that session's results, re-check every open change it signed for,
open an incident (operate decision 0001), and re-check 100% of tier B
until Jim lowers it. A flaky test found this way becomes a FIX in its
project.

## When main moved after the run

The gate lands a change on top of whatever main is then, so the landing
tree is not the tested tree. That is true today too. Rule: a result for
the head still holds, however far main moved, unless the change really
conflicts. The gate asks for no second run
([decision 0023](../decisions/0023-fix-main-fast-not-more-checks.md), Jim,
2026-12-30). For a project both sides affect (the `affected.sh` logic PR
CI uses), main is checked once after the landing, and repaired quickly if
it broke.

## Reusing results across changes (later)

Key each check by a hash of its project's inputs (its folder plus what
its `mise.toml` and `# affected-by:` lines name) instead of the whole
tree. A result then holds for every commit with the same inputs: another
PR, a rebase, or main after landing. Nightly CI ignores reuse and runs
everything, so a missing input in the hash shows up within a day.

## Trunk CI after landing

Unchanged: tier A only, never reuses results, full suite, and gates every
deploy (decision 0040). A failure on main that passed before merge stops
landings for that project and pages, as today, and is compared with the
pre-merge results to find which tier and signer were wrong.

## What it saves

A ready change uses about 5 forge minutes today (decision 0009
amendment), which caps private GitHub at about 13 ready PRs a day. If 70%
of changes avoid protected paths and pass cleanly in the sandbox, with
10% re-checked, trusted runs fall to about 37% of today (0.3 + 0.7 x
0.1): about 2.7 times more PRs for the same minutes, 3 times at 5%. UI projects whose sandbox can't run Playwright still need
a top-up run of just that check. A change with a full author result is
ready to land as soon as Jim approves, instead of waiting for CI.
These shares are estimates; phase 1 measures the real ones in shadow mode
before anything changes.

## Roadmap

Each phase is a to-do in `forge/issues/` (epic "Run CI once").

1. **Results API in shadow.** A forge Worker with D1 and R2, tier A
   results from forge runners via OIDC, the gate reads them and logs
   whether it would have agreed with `CI result`. Changes nothing.
2. **`chores ci run` posts author results.** The CLI makes the clean
   worktree, runs and records every check, and posts its version, digest
   and environment with the session's token. Lefthook calls it. No
   signing certificates needed.
3. **Gate honors results.** Protected paths, re-check draws, top-ups,
   revocation; the results API posts one `jimhillr/checks` status to both
   forges and the `CI` ruleset requires it (infra).
4. **Moved-main rule**: record the overlap at landing, and check main after it.
5. **Reuse by project inputs.**

## Cost at scale

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (~40 PRs a day, #1013 to #1759 in 21 days) | \$0: a few Worker calls, D1 rows and a ~1 MB log per run, inside Workers Paid (already on) and R2's 10 GB free with 30-day retention | R2 storage, ~2 GB | ~5 thread days for phases 1 to 3, ~2 more for 4 and 5 |
| 5x | \$0 | R2 ~9 GB with 30-day retention | same build; less forge CI time to watch |
| 100x | ~\$5 (R2 beyond 10 GB, ~60 GB kept 30 days) | D1 writes, ~50,000 a day, within Workers Paid | same |

It lowers forge minutes, the cost that actually limits us today (private
GitHub's 2,000 minutes a month).

## Risk changes

- **Worse before merge:** an author's result is weaker than a trusted
  runner's. A faked or broken pass on an ordinary change can now land on
  main. Bounded by protected paths, random re-checks, revocation, and
  trunk CI before any deploy, so end users are not exposed to it.
- **Better:** every result is tied to an exact tree and signer and kept,
  so we can show which checks ran on any landed commit.
- **New:** the results API and the protected-path list become part of
  what guards main; both are protected paths and tier A only.

## Downsides

- More moving parts in the gate's decision; mistakes there land bad code
  (caught on main, not before).
- Sandboxes without a container runtime can't match the pinned image
  exactly, so the toolchain-match rule may reject many author results at
  first. Phase 1's shadow data will show how many.
- Flaky tests become more costly: each mismatch they cause looks like
  a lie until re-run.

## Answered by Jim

1. Re-check rate for author results: 5 to 10% (Jim, 2026-12-20). Start at
   10%, lower toward 5% after two clean weeks.
